use xbabel_talk::{keep_spreed_room_type, map_spreed_conversation_kind};

#[test]
fn keep_spreed_room_type_accepts_one_to_one_and_group_only() {
    assert!(keep_spreed_room_type(1));
    assert!(keep_spreed_room_type(2));
    assert!(!keep_spreed_room_type(3));
    assert!(!keep_spreed_room_type(4));
    assert!(!keep_spreed_room_type(0));
}

#[test]
fn map_spreed_conversation_kind_maps_types_one_and_two() {
    use xbabel_core::ConversationKind;

    assert_eq!(
        map_spreed_conversation_kind(1),
        Some(ConversationKind::Direct)
    );
    assert_eq!(
        map_spreed_conversation_kind(2),
        Some(ConversationKind::Group)
    );
    assert_eq!(map_spreed_conversation_kind(3), None);
    assert_eq!(map_spreed_conversation_kind(4), None);
}
