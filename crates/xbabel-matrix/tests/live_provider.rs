use xbabel_core::{
    AccountId, ChatProvider, ContextKind, ConversationKind, MessagePart, SessionHealth,
};
use xbabel_matrix::{
    FakeMatrixSessionBackend, MATRIX_ELEMENT_FALLBACK, MatrixLiveChatProvider, MatrixRoomSnapshot,
};

#[test]
fn live_provider_session_health_uses_backend_ping() {
    let backend = FakeMatrixSessionBackend {
        ping_ok: true,
        ..Default::default()
    };
    let provider = MatrixLiveChatProvider::with_backend(
        AccountId("matrix-1".into()),
        ContextKind::Personal,
        Box::new(backend),
    );
    assert_eq!(provider.session_health(), SessionHealth::Connected);
}

#[test]
fn live_provider_list_keeps_dm_and_private_drops_publicish() {
    let backend = FakeMatrixSessionBackend {
        rooms: vec![
            MatrixRoomSnapshot {
                id: "!dm:example.test".into(),
                title: "Ada".into(),
                is_direct: true,
                is_publicish: false,
                unread_count: 1,
                mentioned: false,
                undecryptable: false,
            },
            MatrixRoomSnapshot {
                id: "!ops:example.test".into(),
                title: "Homelab Ops".into(),
                is_direct: false,
                is_publicish: false,
                unread_count: 0,
                mentioned: false,
                undecryptable: false,
            },
            MatrixRoomSnapshot {
                id: "!lobby:example.test".into(),
                title: "#general".into(),
                is_direct: false,
                is_publicish: true,
                unread_count: 0,
                mentioned: false,
                undecryptable: false,
            },
        ],
        ..Default::default()
    };
    let provider = MatrixLiveChatProvider::with_backend(
        AccountId("matrix-1".into()),
        ContextKind::Personal,
        Box::new(backend),
    );
    let list = provider.list_conversations().expect("list");
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].kind, ConversationKind::Direct);
    assert_eq!(list[1].kind, ConversationKind::Group);
    assert!(list.iter().all(|c| c.id != "!lobby:example.test"));
}

#[test]
fn live_provider_latest_messages_returns_element_fallback_when_undecryptable() {
    let mut backend = FakeMatrixSessionBackend {
        rooms: vec![MatrixRoomSnapshot {
            id: "!secret:example.test".into(),
            title: "Secret".into(),
            is_direct: true,
            is_publicish: false,
            unread_count: 0,
            mentioned: false,
            undecryptable: true,
        }],
        ..Default::default()
    };
    backend.messages.insert(
        "!secret:example.test".into(),
        vec![xbabel_core::ChatLine::plain("1", "cipher")],
    );
    let provider = MatrixLiveChatProvider::with_backend(
        AccountId("matrix-1".into()),
        ContextKind::Personal,
        Box::new(backend),
    );
    let err = provider
        .latest_messages("!secret:example.test")
        .expect_err("undecryptable");
    assert_eq!(err.message, MATRIX_ELEMENT_FALLBACK);
}

#[test]
fn fenced_body_on_matrix_conversation_arrives_as_code_block() {
    let mut backend = FakeMatrixSessionBackend::default();
    backend.messages.insert(
        "!dm:example.test".into(),
        vec![xbabel_core::ChatLine::plain(
            "m1",
            "Look\n```rust\nfn main() {}\n```\nnow",
        )],
    );
    let provider = MatrixLiveChatProvider::with_backend(
        AccountId("matrix-1".into()),
        ContextKind::Personal,
        Box::new(backend),
    );

    let lines = provider
        .latest_messages("!dm:example.test")
        .expect("messages");

    assert_eq!(lines[0].body, "Look\nnow");
    assert_eq!(
        lines[0].parts,
        vec![MessagePart::CodeBlock {
            source: "fn main() {}".into(),
            language: Some("rust".into()),
        }]
    );
}

#[test]
fn plain_body_on_matrix_conversation_gains_no_code_block() {
    let mut backend = FakeMatrixSessionBackend::default();
    backend.messages.insert(
        "!dm:example.test".into(),
        vec![xbabel_core::ChatLine::plain("m2", "use `let` here")],
    );
    let provider = MatrixLiveChatProvider::with_backend(
        AccountId("matrix-1".into()),
        ContextKind::Personal,
        Box::new(backend),
    );

    let lines = provider
        .latest_messages("!dm:example.test")
        .expect("messages");

    assert_eq!(lines[0].body, "use `let` here");
    assert!(lines[0].parts.is_empty());
}

#[test]
fn a_room_with_a_highlight_is_named_after_the_list() {
    let room = |id: &str, mentioned: bool| MatrixRoomSnapshot {
        id: id.into(),
        title: "Ops".into(),
        is_direct: false,
        is_publicish: false,
        unread_count: 2,
        mentioned,
        undecryptable: false,
    };
    let provider = MatrixLiveChatProvider::with_backend(
        AccountId("matrix-1".into()),
        ContextKind::Personal,
        Box::new(FakeMatrixSessionBackend {
            rooms: vec![
                room("!asked:example.test", true),
                room("!quiet:example.test", false),
            ],
            ..Default::default()
        }),
    );
    assert!(provider.mentioned_rows().is_empty(), "nothing read yet");
    provider.list_conversations().expect("list");
    assert_eq!(provider.mentioned_rows(), ["!asked:example.test"]);
}
