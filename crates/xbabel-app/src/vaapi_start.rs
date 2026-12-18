//! The VA-API probe at **Hub** start (Linux).
//!
//! The Teams Engine checks each DRM render node in a child process before it opens VA-API in the
//! **Hub**, so a broken driver that crashes the check cannot take the **Hub** down; the **Call**
//! then encodes and decodes video in software. The child is this binary, started with
//! [`calling::vaapi_probe::PROBE_FLAG`]. `main` calls [`run_probe_child_or_install_probe`] first,
//! so a probe child exits with its result before any window, tray, single-instance lock or
//! **Provider** starts.

/// With the probe flag as first argument (after the program name) this process is a probe child:
/// it runs only the probe for the render node after the flag and exits. Any other process installs
/// the engine's subprocess probe before the first **Call** builds a peer connection factory.
pub(crate) fn run_probe_child_or_install_probe(args: impl IntoIterator<Item = String>) {
    let mut args = args.into_iter().skip(1);
    if args.next().as_deref() == Some(calling::vaapi_probe::PROBE_FLAG) {
        calling::vaapi_probe::run_child(args.next().as_deref());
    }
    calling::vaapi_probe::install_subprocess_probe();
}
