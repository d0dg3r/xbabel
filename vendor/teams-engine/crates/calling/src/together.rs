//! Together mode: a bot of Teams joins the meeting and sends one picture with everybody in a
//! shared scene. The scene is chosen over the data channel.

use serde_json::{Value, json};

pub const TOGETHER_BOT_MRI: &str = "28:9cd07db6-fab5-438c-8e34-44117fac7650";
pub const TOGETHER_DATA_ID: u8 = 13;
pub(crate) const TOGETHER_STATE: &str = "togetherMode";

const SCENE_FILE_SUFFIX: &str = ".json";
const SCENE_CHOSEN: i64 = 200;
/// The bot already shows this scene.
const SCENE_UNCHANGED: i64 = 409;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TogetherNews {
    /// `by` is empty when the bot chose the scene itself.
    Scene {
        id: String,
        by: Option<String>,
    },
    SceneRefused,
}

pub fn parse_together_message(payload: &[u8]) -> Option<TogetherNews> {
    let message: Value = serde_json::from_slice(payload).ok()?;
    let content = &message["payload"];
    match message["eventType"].as_str()? {
        "sceneChanged" => Some(TogetherNews::Scene {
            id: content["sceneId"]
                .as_str()?
                .trim_end_matches(SCENE_FILE_SUFFIX)
                .to_owned(),
            by: content["userId"]
                .as_str()
                .filter(|user| !user.is_empty())
                .map(str::to_owned),
        }),
        "selectSceneResponse" => {
            let code = content["code"].as_i64()?;
            (code != SCENE_CHOSEN && code != SCENE_UNCHANGED).then_some(TogetherNews::SceneRefused)
        }
        _ => None,
    }
}

/// A scene choice has nowhere to go until the together bot names its data source.
pub fn scene_choice_frame(
    scene_url: &str,
    message_id: u32,
    bot_source: Option<u32>,
) -> Option<Vec<u8>> {
    let bot = bot_source?;
    let message = select_scene_message(scene_url, message_id).to_string();
    let sequence = message_id.saturating_sub(1) as u16;
    Some(crate::data_channel::packetize(
        TOGETHER_DATA_ID,
        sequence,
        bot,
        message.as_bytes(),
    ))
}

/// The scenes of Teams need no token; only a scene of an installed app does.
pub fn select_scene_message(scene_url: &str, message_id: u32) -> Value {
    json!({
        "eventType": "selectScene",
        "payload": {
            "sceneId": "",
            "messageId": message_id,
            "sceneUrl": scene_url,
            "skypeToken": "",
            "aadToken": null,
            "seating": null,
            "disableAutoFill": false,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn parse(message: Value) -> Option<TogetherNews> {
        parse_together_message(message.to_string().as_bytes())
    }

    #[test]
    fn the_bot_tells_its_scene_and_who_chose_it() {
        let scene = |user: Value| {
            json!({"eventType": "sceneChanged", "payload": {
                "id": 1982924248, "userId": user, "sceneId": "b28edfb7.json",
                "seating": "", "seqId": 1, "sceneType": "default"
            }})
        };
        assert_eq!(
            parse(scene(Value::Null)),
            Some(TogetherNews::Scene {
                id: "b28edfb7".into(),
                by: None
            })
        );
        assert_eq!(
            parse(scene(json!("8:orgid:ana"))),
            Some(TogetherNews::Scene {
                id: "b28edfb7".into(),
                by: Some("8:orgid:ana".into())
            })
        );
    }

    #[test]
    fn only_a_refused_scene_is_news() {
        let answer = |code: i64| json!({"eventType": "selectSceneResponse", "payload": {"messageId": 1, "code": code}});
        assert_eq!(parse(answer(200)), None);
        assert_eq!(parse(answer(409)), None);
        assert_eq!(parse(answer(403)), Some(TogetherNews::SceneRefused));
        assert_eq!(parse(json!({"eventType": "seatingChanged"})), None);
        assert_eq!(parse_together_message(b"no json"), None);
    }

    #[test]
    fn a_chosen_scene_goes_to_the_together_bot() {
        let url = "https://statics.teams.cdn.office.net/evergreen-assets/apps/scenes/b28edfb7.json";
        let bytes = scene_choice_frame(url, 3, Some(427)).expect("the bot can take the scene");
        let message = crate::data_channel::Depacketizer::default()
            .push(&bytes)
            .expect("one whole message");
        assert_eq!(message.data_id, TOGETHER_DATA_ID);
        let body: serde_json::Value = serde_json::from_slice(&message.payload).unwrap();
        assert_eq!(body["eventType"], "selectScene");
        assert_eq!(body["payload"]["messageId"], 3);
        assert_eq!(body["payload"]["sceneUrl"], url);
        assert_eq!(&bytes[11..15], &427u32.to_be_bytes());
    }

    #[test]
    fn a_scene_without_the_bot_cannot_be_sent() {
        assert_eq!(
            scene_choice_frame(
                "https://statics.teams.cdn.office.net/evergreen-assets/apps/scenes/b28edfb7.json",
                1,
                None,
            ),
            None
        );
    }

    #[test]
    fn choosing_a_scene_sends_the_address_without_a_token() {
        let message = select_scene_message(
            "https://statics.teams.cdn.office.net/evergreen-assets/apps/scenes/b28edfb7.json",
            3,
        );
        assert_eq!(message["eventType"], "selectScene");
        assert_eq!(message["payload"]["messageId"], 3);
        assert_eq!(
            message["payload"]["sceneUrl"],
            "https://statics.teams.cdn.office.net/evergreen-assets/apps/scenes/b28edfb7.json"
        );
        assert_eq!(message["payload"]["skypeToken"], "");
        assert_eq!(message["payload"]["aadToken"], serde_json::Value::Null);
    }
}
