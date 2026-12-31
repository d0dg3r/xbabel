//! A link another application hands over: a second start with an `msteams:` link gives it to the
//! running **Hub** and ends. The socket lies in a folder only this user can open. No line of
//! this file logs a link.

use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use xbabel_core::{MAX_TEAMS_LINK_BYTES, is_msteams_link};

/// How long a second start waits for a **Hub** that is still opening.
const HUB_OPENS_WITHIN: Duration = Duration::from_secs(10);
/// A client that says nothing does not hold the line.
const READ_WITHIN: Duration = Duration::from_secs(2);
const TAKEN: &[u8] = b"ok";

/// The links of this process, for the tick of its **Hub**.
static ARRIVED: LazyLock<LinkInbox> = LazyLock::new(LinkInbox::default);

/// The newest link that arrived since the last look.
pub(crate) fn take_link() -> Option<String> {
    ARRIVED.take()
}

/// This process is the **Hub** of `data_dir`: it opens `own` and takes the links of later
/// starts. Without a socket the **Hub** runs on; only later links are lost.
pub(super) fn serve(data_dir: &Path, own: Option<String>) {
    if let Some(link) = own {
        ARRIVED.put(link);
    }
    if let Err(err) = listen(data_dir, ARRIVED.clone()) {
        eprintln!(
            "xbabel takes no links from other applications: {}",
            err.kind()
        );
    }
}

/// The links the running **Hub** has not looked at yet.
#[derive(Clone, Default)]
struct LinkInbox(Arc<Mutex<Vec<String>>>);

impl LinkInbox {
    fn put(&self, link: String) {
        self.0.lock().expect("link inbox").push(link);
    }

    /// The newest link; older ones the user has clicked past.
    fn take(&self) -> Option<String> {
        std::mem::take(&mut *self.0.lock().expect("link inbox")).pop()
    }
}

/// The `msteams:` link among the start arguments.
pub(super) fn link_argument(args: impl Iterator<Item = String>) -> Option<String> {
    args.skip(1).find(|arg| is_msteams_link(arg))
}

fn socket_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("links")
}

fn socket_path(data_dir: &Path) -> PathBuf {
    socket_dir(data_dir).join("open.sock")
}

/// Hand `link` to the **Hub** of `data_dir`. `false` when none runs: this start becomes it.
pub(super) fn hand_over(data_dir: &Path, link: &str) -> bool {
    let deadline = Instant::now() + HUB_OPENS_WITHIN;
    loop {
        if send(data_dir, link).is_ok() {
            return true;
        }
        let hub_runs = xbabel_store::HubInstanceLock::acquire(data_dir).is_err();
        if !hub_runs || Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn send(data_dir: &Path, link: &str) -> std::io::Result<()> {
    let mut stream = UnixStream::connect(socket_path(data_dir))?;
    stream.set_read_timeout(Some(READ_WITHIN))?;
    stream.write_all(link.as_bytes())?;
    stream.shutdown(std::net::Shutdown::Write)?;
    let mut answer = Vec::new();
    stream.take(TAKEN.len() as u64).read_to_end(&mut answer)?;
    if answer == TAKEN {
        Ok(())
    } else {
        Err(std::io::ErrorKind::InvalidData.into())
    }
}

/// Take links for the **Hub** that holds the instance lock of `data_dir`.
fn listen(data_dir: &Path, inbox: LinkInbox) -> std::io::Result<()> {
    let dir = socket_dir(data_dir);
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    let path = socket_path(data_dir);
    // The instance lock is ours, so a socket here is one a crashed **Hub** left.
    match std::fs::remove_file(&path) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(err),
        _ => {}
    }
    let listener = UnixListener::bind(&path)?;
    std::thread::Builder::new()
        .name("xbabel-links".into())
        .spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = receive(stream, &inbox);
            }
        })?;
    Ok(())
}

fn receive(mut stream: UnixStream, inbox: &LinkInbox) -> std::io::Result<()> {
    stream.set_read_timeout(Some(READ_WITHIN))?;
    stream.set_write_timeout(Some(READ_WITHIN))?;
    let mut link = String::new();
    (&stream)
        .take(MAX_TEAMS_LINK_BYTES as u64 + 1)
        .read_to_string(&mut link)?;
    if !is_msteams_link(&link) {
        return Ok(());
    }
    inbox.put(link);
    stream.write_all(TAKEN)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINK: &str = "msteams:/l/chat/19:a@thread.v2";

    #[test]
    fn the_link_is_found_among_the_start_arguments() {
        let args = |list: &[&str]| link_argument(list.iter().map(|arg| arg.to_string()));
        assert_eq!(args(&["xbabel", LINK]).as_deref(), Some(LINK));
        assert_eq!(args(&["xbabel"]), None);
        assert_eq!(args(&["xbabel", "https://example.org"]), None);
        assert_eq!(args(&[LINK]), None, "the program name is no link");
    }

    #[test]
    fn a_second_start_hands_the_link_to_the_running_hub() {
        let data = tempfile::tempdir().expect("data");
        let _hub = xbabel_store::HubInstanceLock::acquire(data.path()).expect("lock");
        let inbox = LinkInbox::default();
        listen(data.path(), inbox.clone()).expect("listen");
        assert!(hand_over(data.path(), LINK));
        assert_eq!(inbox.take().as_deref(), Some(LINK));
        assert_eq!(inbox.take(), None);
    }

    #[test]
    fn a_hub_that_is_still_opening_gets_the_link_too() {
        let data = tempfile::tempdir().expect("data");
        let _hub = xbabel_store::HubInstanceLock::acquire(data.path()).expect("lock");
        let inbox = LinkInbox::default();
        let (dir, late) = (data.path().to_path_buf(), inbox.clone());
        let opening = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(250));
            listen(&dir, late).expect("listen");
        });
        assert!(hand_over(data.path(), LINK));
        opening.join().expect("opened");
        assert_eq!(inbox.take().as_deref(), Some(LINK));
    }

    #[test]
    fn without_a_running_hub_this_start_becomes_it() {
        let data = tempfile::tempdir().expect("data");
        assert!(!hand_over(data.path(), LINK));
        // The probe left the lock free, and a socket of a crashed Hub is replaced.
        let _hub = xbabel_store::HubInstanceLock::acquire(data.path()).expect("lock");
        std::fs::create_dir_all(socket_dir(data.path())).expect("dir");
        drop(UnixListener::bind(socket_path(data.path())).expect("stale"));
        listen(data.path(), LinkInbox::default()).expect("listen");
        assert!(send(data.path(), LINK).is_ok());
    }

    #[test]
    fn only_this_user_reaches_the_socket() {
        let data = tempfile::tempdir().expect("data");
        // A folder that was open before is closed again.
        std::fs::create_dir_all(socket_dir(data.path())).expect("dir");
        std::fs::set_permissions(
            socket_dir(data.path()),
            std::fs::Permissions::from_mode(0o755),
        )
        .expect("open folder");
        listen(data.path(), LinkInbox::default()).expect("listen");
        let mode = std::fs::metadata(socket_dir(data.path()))
            .expect("folder")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700);
    }

    #[test]
    fn a_text_that_is_no_teams_link_is_not_taken() {
        let data = tempfile::tempdir().expect("data");
        let inbox = LinkInbox::default();
        listen(data.path(), inbox.clone()).expect("listen");
        assert!(send(data.path(), "https://example.org").is_err());
        assert_eq!(inbox.take(), None);
    }

    #[test]
    fn the_desktop_file_offers_the_scheme_and_no_package_claims_it() {
        let desktop = include_str!("../../../../packaging/arch/xbabel.desktop");
        assert!(desktop.contains("\nExec=xbabel %u\n"));
        assert!(desktop.contains("\nMimeType=x-scheme-handler/msteams;\n"));
        for package in [
            include_str!("../../../../packaging/arch/PKGBUILD"),
            include_str!("../../../../packaging/install-files.sh"),
            include_str!("../../../../packaging/deb/build.sh"),
            include_str!("../../../../packaging/rpm/xbabel.spec"),
            include_str!("../../../../packaging/flatpak/io.github.d0dg3r.xbabel.yml"),
        ] {
            assert!(!package.contains("xdg-mime default") && !package.contains("mimeapps.list"));
        }
    }
}
