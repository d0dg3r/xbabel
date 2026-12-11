//! Sounds of the windowless Personal page. The page plays its own end sound
//! (`Teams_Call_Ended.mp3`) whenever a **Call** ends, a decline included (live probe
//! 2026-12-10). The **Hub** plays its own busy and end tone for Personal **Call**s
//! (call-tones spec), so the page's end sound is silenced. Its ringing stays.

/// Document script of the Personal page: `play()` of a media element whose source ends in
/// `Teams_Call_Ended.mp3` does nothing and resolves. Every other sound, and every element
/// fed by `srcObject` (the **Call**'s own media), plays as before. Runs again on each new
/// connection, so a marker keeps it from wrapping `play()` twice. DOM only: no cookies,
/// no web storage, no credentials.
pub(crate) const SILENCE_PAGE_END_SOUND_JS: &str = r#"(() => {
  const proto = HTMLMediaElement.prototype;
  const marker = Symbol.for("xbabel.silencePageEndSound");
  if (proto[marker]) return;
  const play = proto.play;
  const isEndSound = function (element) {
    const source = String(element.currentSrc || element.src || "");
    if (!source) return false;
    try {
      return new URL(source, location.href).pathname.endsWith("Teams_Call_Ended.mp3");
    } catch (_) {
      return false;
    }
  };
  Object.defineProperty(proto, marker, { value: true });
  proto.play = function () {
    if (isEndSound(this)) return Promise.resolve();
    return play.apply(this, arguments);
  };
})();"#;
