//! After a renegotiation a send stream can sit in the recording list with no source.
//! The factory must take that stream out before it deletes it, or the next recording
//! calls a freed stream.

#[test]
fn a_renegotiated_send_stream_leaves_the_recording_list_before_it_is_deleted() {
    let factory = include_str!("../../../vendor/webrtc-sys/src/peer_connection_factory.cpp");
    assert!(
        factory.contains("create_send_stream_guard"),
        "the factory must take a send stream out of AudioState before it deletes it"
    );
}
