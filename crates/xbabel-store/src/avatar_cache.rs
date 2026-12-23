//! Local XDG disk cache for Person avatars and Team/Channel logos.
//!
//! Lives under `$XDG_CACHE_HOME/xbabel/avatars/` (outside `HubBackup`, zero tokens).

use crate::StoreError;
use directories::ProjectDirs;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Positive cache TTL: 7 days.
pub const POSITIVE_TTL: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Negative cache TTL (`404` / missing image): 24 hours.
pub const NEGATIVE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Format version tag for `.missing` negative-cache markers.
///
/// Bumping this version invalidates older `.missing` markers (including legacy
/// unversioned timestamp-only files written before the Teams MT `profilepicturev2`
/// fallback existed) so upgraded photo fetchers retry automatically.
const MISSING_FORMAT_VERSION: &str = "v2";

/// Result of looking up a logical avatar/logo key in [`AvatarCache`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvatarLookup {
    /// Fresh image file on disk.
    Hit(PathBuf),
    /// Known missing (`404`) within the negative cache window.
    NegativeHit,
    /// Not cached or expired; caller may fetch from provider.
    Miss,
}

/// Persistent local disk cache for downloaded avatar and channel-logo bytes.
#[derive(Debug, Clone)]
pub struct AvatarCache {
    dir: PathBuf,
}

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

impl AvatarCache {
    /// Create a cache rooted at `dir`.
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Resolve the default XDG avatar cache directory (`$XDG_CACHE_HOME/xbabel/avatars/`).
    pub fn default_dir() -> Result<PathBuf, StoreError> {
        let proj = ProjectDirs::from("dev", "xbabel", "xbabel")
            .ok_or_else(|| StoreError::new("unable to resolve XDG cache directory"))?;
        Ok(proj.cache_dir().join("avatars"))
    }

    /// The cache to use when [`Self::default_dir`] cannot be resolved: never a shared,
    /// predictable `/tmp` folder (audit B13).
    pub fn private_fallback(runtime_dir: Option<&Path>, temp_dir: &Path) -> std::io::Result<Self> {
        if let Some(runtime_dir) = runtime_dir {
            let dir = runtime_dir.join("xbabel-avatars");
            crate::private_files::private_dir_all(&dir)?;
            return Ok(Self::new(dir));
        }
        // A new folder with a name nobody could plant beforehand: creating it fails
        // rather than reusing a folder someone else made.
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.subsec_nanos())
            .unwrap_or_default();
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        let mut last = std::io::Error::from(std::io::ErrorKind::AlreadyExists);
        for attempt in 0..16u32 {
            let dir = temp_dir.join(format!(
                "xbabel-avatars-{}-{nanos:x}-{attempt}",
                std::process::id()
            ));
            match builder.create(&dir) {
                Ok(()) => {
                    crate::private_files::private_dir_all(&dir)?;
                    return Ok(Self::new(dir));
                }
                Err(err) => last = err,
            }
        }
        Err(last)
    }

    /// Create a cache rooted at [`Self::default_dir`].
    pub fn open_default() -> Result<Self, StoreError> {
        Ok(Self::new(Self::default_dir()?))
    }

    /// Directory where cached avatar files and markers are stored.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Look up `key` as of `now`.
    pub fn lookup(&self, key: &str, now: SystemTime) -> AvatarLookup {
        let stem = hash_key(key);
        let now_secs = unix_secs(now);
        let meta_path = self.meta_path(&stem);
        if let Ok(raw) = fs::read_to_string(&meta_path)
            && let Some((ext, stored_secs)) = parse_meta(&raw)
            && now_secs.saturating_sub(stored_secs) < POSITIVE_TTL.as_secs()
        {
            let img_path = self.image_path(&stem, ext);
            if img_path.is_file() {
                return AvatarLookup::Hit(img_path);
            }
        }
        let missing_path = self.missing_path(&stem);
        if let Ok(raw) = fs::read_to_string(&missing_path)
            && let Some(marked_secs) = parse_missing(&raw)
            && now_secs.saturating_sub(marked_secs) < NEGATIVE_TTL.as_secs()
        {
            return AvatarLookup::NegativeHit;
        }
        AvatarLookup::Miss
    }

    /// Record a negative (`404` / missing) marker for `key` valid for [`NEGATIVE_TTL`].
    pub fn mark_missing(&self, key: &str, now: SystemTime) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let stem = hash_key(key);
        remove_if_exists(&self.meta_path(&stem))?;
        for ext in KNOWN_EXTENSIONS {
            remove_if_exists(&self.image_path(&stem, ext))?;
        }
        let body = format!("{MISSING_FORMAT_VERSION}\n{}\n", unix_secs(now));
        atomic_write(&self.missing_path(&stem), body.as_bytes())
    }

    /// Remove any negative (`404`) marker for `key` so a refresh retries immediately.
    pub fn clear_missing(&self, key: &str) -> io::Result<()> {
        let stem = hash_key(key);
        remove_if_exists(&self.missing_path(&stem))
    }

    /// Remove all negative (`.missing`) markers in this cache while preserving cached images.
    pub fn clear_all_missing(&self) -> io::Result<()> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(err) => return Err(err),
        };
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("missing") {
                remove_if_exists(&path)?;
            }
        }
        Ok(())
    }

    /// Store image bytes atomically for `key` and return the cached path.
    pub fn store(
        &self,
        key: &str,
        bytes: &[u8],
        content_type: &str,
        now: SystemTime,
    ) -> io::Result<PathBuf> {
        fs::create_dir_all(&self.dir)?;
        let stem = hash_key(key);
        let ext = extension_for_content_type(content_type);
        let img_path = self.image_path(&stem, ext);
        atomic_write(&img_path, bytes)?;
        let meta_body = format!("{ext}\n{}\n", unix_secs(now));
        atomic_write(&self.meta_path(&stem), meta_body.as_bytes())?;
        for other_ext in KNOWN_EXTENSIONS {
            if other_ext != ext {
                remove_if_exists(&self.image_path(&stem, other_ext))?;
            }
        }
        remove_if_exists(&self.missing_path(&stem))?;
        Ok(img_path)
    }

    fn image_path(&self, stem: &str, ext: &str) -> PathBuf {
        self.dir.join(format!("{stem}.{ext}"))
    }

    fn meta_path(&self, stem: &str) -> PathBuf {
        self.dir.join(format!("{stem}.meta"))
    }

    fn missing_path(&self, stem: &str) -> PathBuf {
        self.dir.join(format!("{stem}.missing"))
    }
}

const KNOWN_EXTENSIONS: [&str; 3] = ["png", "jpg", "webp"];

fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn extension_for_content_type(content_type: &str) -> &'static str {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match mime.as_str() {
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/webp" => "webp",
        _ => "png",
    }
}

fn parse_meta(raw: &str) -> Option<(&str, u64)> {
    let mut lines = raw.lines();
    let ext = lines.next()?.trim();
    if !matches!(ext, "png" | "jpg" | "webp") {
        return None;
    }
    let secs = lines.next()?.trim().parse::<u64>().ok()?;
    Some((ext, secs))
}

fn parse_missing(raw: &str) -> Option<u64> {
    let mut lines = raw.lines();
    let version = lines.next()?.trim();
    if version != MISSING_FORMAT_VERSION {
        return None;
    }
    lines.next()?.trim().parse::<u64>().ok()
}

fn unix_secs(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs()
}

/// Deterministic 128-bit FNV-1a hex digest for safe, collision-resistant filenames.
fn hash_key(key: &str) -> String {
    const OFFSET_BASIS: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let mut hash = OFFSET_BASIS;
    for byte in key.as_bytes() {
        hash ^= u128::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    format!("{hash:032x}")
}

fn atomic_write(dest: &Path, bytes: &[u8]) -> io::Result<()> {
    let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let file_name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("avatar");
    let tmp = dest.with_file_name(format!(".{file_name}.tmp.{pid}.{seq}"));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, dest)
}
