//! A GPU whose video engine hangs between two encoders does not encode (ticket 12 of
//! teams-engine-upstream-calls): the driver would abort the whole process in a **Call**.

use webrtc_sys::vaapi_probe::encoder_hangs;

#[test]
fn a_phoenix_gpu_does_not_encode() {
    assert!(encoder_hangs(
        "Mesa Gallium driver 26.3.3-arch3.1 for AMD Radeon 780M Graphics (radeonsi, phoenix, ACO, DRM 3.65, 7.4.0-6-cachyos)"
    ));
}

#[test]
fn other_gpus_keep_their_encoder() {
    for vendor in [
        "Mesa Gallium driver 26.3.3 for AMD Radeon RX 7800 XT (radeonsi, navi32, ACO, DRM 3.65)",
        "Intel iHD driver for Intel(R) Gen Graphics - 25.3.1 ()",
        "",
    ] {
        assert!(!encoder_hangs(vendor), "{vendor}");
    }
}
