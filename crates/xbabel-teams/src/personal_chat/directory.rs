//! People search of the Teams Personal **Provider**, and the 1:1 **Conversation** a hit opens.

use chatsvc::messages::MessageTransport;
use chatsvc::personal::{
    PEOPLE_SEARCH_USERS, PersonalOperation, PersonalProtocol, create_one_to_one, fetch_updates,
};
use serde_json::{Value, json};
use session::{Method, Request};
use xbabel_core::{
    AccountId, ContextKind, ConversationKind, ConversationSummary, DirectoryPerson, Participant,
    ProviderError,
};

use super::personal_message::{direct_chat_id_with, own_mri_from_csa_chats, participant_id};

/// The 1:1 **Conversation** with `person` at Teams: the one that is there, otherwise a new one
/// with the id Teams gives it. Nothing is sent to the **Participant**.
pub(super) async fn open_personal_direct_chat<T: MessageTransport>(
    transport: &T,
    person: &DirectoryPerson,
) -> Result<(ConversationSummary, Participant), ProviderError> {
    // A hit without a profile carries the typed address: nobody to chat with.
    if !person.id.starts_with("8:") {
        return Err(ProviderError::new(
            "Diese Adresse hat kein Teams-Konto, mit dem ein Chat möglich ist",
        ));
    }
    let updates = fetch_updates(transport, None)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let rows = updates["chats"].as_array().map_or(&[][..], Vec::as_slice);
    if let Some(id) = direct_chat_id_with(rows, &person.id) {
        return Ok(direct_conversation(id, person));
    }
    let own_mri = own_mri_from_csa_chats(rows)
        .ok_or_else(|| ProviderError::new("Eigene Teams-Kennung ist noch nicht bekannt"))?;
    let id = create_one_to_one(transport, &own_mri, &person.id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(direct_conversation(id, person))
}

/// The 1:1 of a provider without a live page (tests): a made-up id, nothing reaches Teams.
pub fn open_personal_directory_person(
    person: &DirectoryPerson,
    my_user_id: &str,
) -> Result<(ConversationSummary, Participant), ProviderError> {
    let conversation_id = direct_conversation_id(my_user_id, &person.id);
    Ok(direct_conversation(conversation_id, person))
}

fn direct_conversation(id: String, person: &DirectoryPerson) -> (ConversationSummary, Participant) {
    let participant = Participant {
        id: person.id.clone(),
        display_name: person.display_name.clone(),
        email: person.email.clone(),
    };
    let conversation = ConversationSummary {
        id,
        account_id: person.account_id.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: person.display_name.clone(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: person.email.clone(),
        direct_participant_id: person
            .id
            .starts_with("8:")
            .then(|| participant_id(&person.id)),
    };
    (conversation, participant)
}

fn direct_conversation_id(me: &str, peer: &str) -> String {
    let mut pair = [me, peer];
    pair.sort();
    format!("19:{}_{}@unq.gbl.spaces", pair[0], pair[1])
}

/// Search Personal people on `teams.live.com` and map hits to **DirectoryPerson**.
pub async fn search_personal_directory_people<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    query: &str,
) -> Result<Vec<DirectoryPerson>, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::SearchPeople)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let body = if query.contains('@') {
        json!({ "emails": [query], "phones": [] })
    } else {
        json!({ "searchKeyword": query })
    };
    let answer = transport
        .send(Request::with_body(
            Method::Post,
            PEOPLE_SEARCH_USERS.to_owned(),
            body,
        ))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Personal people search failed (HTTP {})",
            answer.status
        )));
    }
    Ok(directory_people_from_personal_search(
        &answer.body,
        account_id,
    ))
}

fn directory_people_from_personal_search(
    body: &Value,
    account_id: &AccountId,
) -> Vec<DirectoryPerson> {
    let mut people = Vec::new();
    let Some(map) = body.as_object() else {
        return people;
    };
    for (key, entry) in map {
        let profiles = entry
            .get("userProfiles")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for profile in profiles {
            if let Some(person) = directory_person_from_personal_profile(profile, account_id) {
                people.push(person);
            }
        }
        if people.is_empty()
            && entry.get("status").and_then(Value::as_str) == Some("Success")
            && key.contains('@')
        {
            people.push(DirectoryPerson {
                id: key.to_owned(),
                account_id: account_id.clone(),
                display_name: key.to_owned(),
                email: Some(key.to_owned()),
            });
        }
    }
    people
}

fn directory_person_from_personal_profile(
    profile: &Value,
    account_id: &AccountId,
) -> Option<DirectoryPerson> {
    let mri = profile.get("mri").and_then(Value::as_str)?;
    if mri.rsplit(':').next().is_none_or(str::is_empty) {
        return None;
    }
    let display_name = profile
        .get("displayName")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .or_else(|| {
            profile
                .get("email")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|email| !email.is_empty())
        })?
        .to_owned();
    Some(DirectoryPerson {
        // The full mri: the bare id does not tell a consumer from a person of an organization.
        id: mri.to_owned(),
        account_id: account_id.clone(),
        display_name,
        email: profile
            .get("email")
            .or_else(|| profile.get("userPrincipalName"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|email| !email.is_empty())
            .map(str::to_owned),
    })
}
