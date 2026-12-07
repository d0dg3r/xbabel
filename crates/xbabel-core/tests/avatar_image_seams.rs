use xbabel_core::{AccountId, ChannelSummary, Person, PersonId};

#[test]
fn person_image_serde_roundtrip_and_default_none() {
    let person = Person {
        id: PersonId("person:ada@example.com".into()),
        display_name: "Ada Lovelace".into(),
        emails: vec!["ada@example.com".into()],
        phones: vec!["+41791234567".into()],
        image: Some("/cache/xbabel/avatars/ada.png".into()),
    };

    let json = serde_json::to_string(&person).expect("serialize Person");
    let decoded: Person = serde_json::from_str(&json).expect("deserialize Person");
    assert_eq!(decoded, person);

    let without_image = r#"{
        "id": "person:ada@example.com",
        "display_name": "Ada Lovelace",
        "emails": ["ada@example.com"]
    }"#;
    let decoded_default: Person =
        serde_json::from_str(without_image).expect("deserialize Person without image");
    assert_eq!(decoded_default.image, None);
}

#[test]
fn channel_summary_image_serde_roundtrip_and_default_none() {
    let channel = ChannelSummary {
        id: "19:general@thread.tacv2".into(),
        account_id: AccountId("teams-org".into()),
        title: "Engineering / General".into(),
        unread_count: 2,
        latest_line: "Build is green".into(),
        team_id: Some("11111111-2222-3333-4444-555555555555".into()),
        image: Some("/cache/xbabel/avatars/eng.png".into()),
    };

    let json = serde_json::to_string(&channel).expect("serialize ChannelSummary");
    let decoded: ChannelSummary = serde_json::from_str(&json).expect("deserialize ChannelSummary");
    assert_eq!(decoded, channel);

    let without_image = r#"{
        "id": "19:general@thread.tacv2",
        "account_id": "teams-org",
        "title": "Engineering / General",
        "unread_count": 2,
        "latest_line": "Build is green"
    }"#;
    let decoded_default: ChannelSummary =
        serde_json::from_str(without_image).expect("deserialize ChannelSummary without image");
    assert_eq!(decoded_default.team_id, None);
    assert_eq!(decoded_default.image, None);
}
