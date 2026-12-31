//! A shell in place of `pw-cat`: no microphone and no speaker is opened.

use super::playback::{Playback, Sound};
use super::*;
use std::path::Path;
use std::time::Instant;

/// Runs `script` with `dir/sound` as `$0` and the sound options as its arguments.
fn computer(dir: &Path, script: &str) -> PipeWireVoice {
    PipeWireVoice(SoundProgram {
        program: "sh".into(),
        leading_args: vec!["-c".into(), script.into(), dir.join("sound").into()],
    })
}

fn wait(what: impl Fn() -> bool) {
    let started = Instant::now();
    while !what() {
        assert!(started.elapsed() < Duration::from_secs(20), "took too long");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn file_of(take: &mut dyn VoiceTake) -> Result<VoiceClip, String> {
    take.stop();
    let started = Instant::now();
    loop {
        if let Some(clip) = take.clip() {
            return clip;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "no file");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Two seconds that count up, so a test sees which part was played.
fn counting() -> Result<Sound, String> {
    Ok(Sound {
        rate: 8000,
        samples: (0..16_000).collect(),
    })
}

/// The speaker of the tests: writes what it hears behind what `path` holds.
fn tape(path: &Path) -> impl Fn(u32) -> Command + Send + 'static {
    let path = path.to_owned();
    move |_| {
        let mut command = Command::new("sh");
        command.args(["-c", r#"exec cat >> "$0""#]).arg(&path);
        command
    }
}

fn heard(path: &Path) -> Vec<i16> {
    let bytes = std::fs::read(path).unwrap_or_default();
    let pairs = bytes.as_chunks::<2>().0.iter();
    pairs.map(|pair| i16::from_le_bytes(*pair)).collect()
}

#[test]
fn a_recording_comes_from_the_chosen_microphone_and_plays_on_the_chosen_speaker() {
    let dir = tempfile::tempdir().expect("tempdir");
    // Half a second of sound, then the microphone stays open and silent.
    let script = r#"printf '%s\n' "$@" >> "$0.args"
        if [ "$1" = --record ]; then yes abcdefg | head -c 48000; exec sleep 30; fi
        exec cat > "$0.pcm""#;
    let mut computer = computer(dir.path(), script);

    let mut take = computer.record(DeviceChoice::Device("mic-usb".into()));
    wait(|| take.elapsed() == Duration::from_millis(500));
    assert!(take.level() > 0.5 && !take.ended());
    let clip = file_of(take.as_mut()).expect("a file");
    assert_eq!((clip.seconds, &clip.bytes[4..8]), (1, &b"ftyp"[..]));

    let speaker = DeviceChoice::Device("spk-usb".into());
    let playback = computer.play(clip.bytes, Duration::ZERO, speaker);
    wait(|| playback.ended());
    assert!(!playback.failed());
    let length = playback.length().expect("a length").as_millis();
    assert!((450..650).contains(&length), "{length}");
    let args = std::fs::read_to_string(dir.path().join("sound.args")).expect("args");
    for wanted in ["--target=mic-usb", "--target=spk-usb", "--rate=48000"] {
        assert!(args.lines().any(|arg| arg == wanted), "{wanted}: {args}");
    }
    assert!(heard(&dir.path().join("sound.pcm")).len() > 20_000);
}

#[test]
fn a_discarded_recording_ends_its_program() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut computer = computer(dir.path(), r#"echo $$ > "$0.pid"; exec sleep 30"#);
    let take = computer.record(DeviceChoice::SystemDefault);
    let pid = || std::fs::read_to_string(dir.path().join("sound.pid")).unwrap_or_default();
    wait(|| pid().ends_with('\n'));
    let running = format!("/proc/{}", pid().trim());
    assert!(Path::new(&running).exists());
    drop(take);
    wait(|| !Path::new(&running).exists());
}

#[test]
fn a_microphone_that_does_not_open_gives_an_error_and_no_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = PipeWireVoice(SoundProgram {
        program: dir.path().join("missing").into(),
        leading_args: Vec::new(),
    });
    for mut computer in [missing, computer(dir.path(), "exit 1")] {
        let mut take = computer.record(DeviceChoice::SystemDefault);
        wait(|| take.ended());
        assert!(file_of(take.as_mut()).is_err());
    }
}

#[test]
fn a_recording_plays_from_where_it_was_left_to_its_end() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("tape");
    let playback = Playback::start_with(counting, Duration::from_secs(1), tape(&path));
    wait(|| playback.ended());
    assert!(!playback.failed());
    assert_eq!(playback.length(), Some(Duration::from_secs(2)));
    assert_eq!(playback.position(), Duration::from_secs(2));
    let heard = heard(&path);
    assert_eq!((heard[0], heard.len()), (8000, 8000));
}

#[test]
fn a_pause_holds_the_place_also_on_a_speaker_nobody_reads_and_a_jump_moves_it() {
    let dir = tempfile::tempdir().expect("tempdir");
    let (path, first) = (dir.path().join("tape"), dir.path().join("first"));
    let tape = tape(&path);
    let marks = first.clone();
    // The first speaker takes nothing, so the write to it waits.
    let playback = Playback::start_with(counting, Duration::ZERO, move |rate| {
        if marks.exists() {
            return tape(rate);
        }
        std::fs::write(&marks, "").expect("mark");
        let mut command = Command::new("sleep");
        command.arg("30");
        command
    });
    wait(|| first.exists() && playback.position() > Duration::ZERO);
    playback.set_paused(true);
    let place = playback.position();
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(playback.position(), place);
    assert!(place < Duration::from_secs(1) && !playback.ended());

    playback.seek(Duration::from_millis(1500));
    assert_eq!(playback.position(), Duration::from_millis(1500));
    playback.set_paused(false);
    wait(|| playback.ended());
    assert!(!playback.failed());
    assert_eq!(heard(&path)[0], 12_000);
}

#[test]
fn what_does_not_play_is_a_failure() {
    let no_recording = || Sound::decode(b"<html>sign in</html>"[..].into());
    let missing = |_| Command::new("/missing/speaker");
    let refused = Playback::start_with(no_recording, Duration::ZERO, missing);
    let silent = Playback::start_with(counting, Duration::ZERO, missing);
    for playback in [refused, silent] {
        wait(|| playback.ended());
        assert!(playback.failed());
    }
}
