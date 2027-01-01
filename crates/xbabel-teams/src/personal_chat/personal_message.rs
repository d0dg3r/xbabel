//! Teams Personal CSA chat rows mapped to **Conversation** summaries.

use serde_json::Value;
use xbabel_core::{AccountId, ContextKind, ConversationKind, ConversationSummary};

pub(super) fn summaries_from_csa_chats(
    rows: &[Value],
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Vec<ConversationSummary> {
    rows.iter()
        .filter(|row| !empty_conversation(row))
        .filter_map(|row| summary_from_csa_chat(row, account_id, signed_in_mri))
        .collect()
}

/// The Teams web client leaves an empty Conversation (a meeting chat nobody wrote in) out of its
/// chat list (ADR-0033). `hidden: true` does not: the web client lists those rows, read or not
/// (conversation-list-web-parity ticket 08).
fn empty_conversation(row: &Value) -> bool {
    row["isEmptyConversation"].as_bool() == Some(true)
}

fn summary_from_csa_chat(
    row: &Value,
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Option<ConversationSummary> {
    let id = row["id"].as_str()?.to_string();
    let kind = conversation_kind(row)?;
    if !kind.is_stored() {
        return None;
    }
    let title = row["title"]
        .as_str()
        .map(str::trim)
        .filter(|topic| !topic.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            row.pointer("/chatTitle/shortTitle")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .or_else(|| {
            let names = other_member_names(row, signed_in_mri);
            if names.is_empty() {
                None
            } else if kind == ConversationKind::Direct {
                names.into_iter().next()
            } else {
                Some(names.join(", "))
            }
        })
        .or_else(|| {
            if row["isLastMessageFromMe"].as_bool() == Some(true) {
                return None;
            }
            row.pointer("/lastMessage/imdisplayname")
                .or_else(|| row.pointer("/lastMessage/imDisplayName"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    let latest_line = crate::org_chat::latest_line_of(&row["lastMessage"]);
    let unread_count = row["unreadCount"]
        .as_u64()
        .or_else(|| row["unread"].as_bool().map(u64::from))
        .or_else(|| row["isRead"].as_bool().map(|read| u64::from(!read)))
        .unwrap_or(0) as u32;
    Some(ConversationSummary {
        id,
        account_id: account_id.clone(),
        context: ContextKind::Personal,
        kind,
        title,
        unread_count,
        latest_line,
        latest_from_self: row["isLastMessageFromMe"].as_bool() == Some(true),
        presence: None,
        direct_participant_email: direct_participant_email(row, signed_in_mri),
        direct_participant_id: direct_participant_object_id(row, signed_in_mri),
    })
}

fn other_member_names(row: &Value, signed_in_mri: &str) -> Vec<String> {
    row["members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|member| {
            member
                .get("mri")
                .and_then(Value::as_str)
                .is_none_or(|mri| !same_account_mri(mri, signed_in_mri))
        })
        .filter_map(|member| {
            member["friendlyName"]
                .as_str()
                .or_else(|| member["displayName"].as_str())
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .collect()
}

/// Email of the other Direct **Participant** from CSA `members[].email`.
/// The signed-in **Account** is `signed_in_mri` (the same identity directory search uses),
/// and also the member who sent the latest message when `isLastMessageFromMe` is set.
/// Missing email stays empty — no MRI stand-in.
fn direct_participant_email(row: &Value, signed_in_mri: &str) -> Option<String> {
    if conversation_kind(row) != Some(ConversationKind::Direct) {
        return None;
    }
    let members = row.get("members")?.as_array()?;
    let self_mri = signed_in_member_mri(row);
    members.iter().find_map(|member| {
        let mri = member.get("mri").and_then(Value::as_str);
        if self_mri.is_some() && mri == self_mri {
            return None;
        }
        if mri.is_some_and(|mri| same_account_mri(mri, signed_in_mri)) {
            return None;
        }
        member_email(member)
    })
}

fn direct_participant_object_id(row: &Value, signed_in_mri: &str) -> Option<String> {
    if conversation_kind(row) != Some(ConversationKind::Direct) {
        return None;
    }
    let members = row.get("members")?.as_array()?;
    let self_mri = signed_in_member_mri(row);
    members.iter().find_map(|member| {
        let mri = member.get("mri").and_then(Value::as_str)?;
        if self_mri.is_some() && Some(mri) == self_mri {
            return None;
        }
        if same_account_mri(mri, signed_in_mri) {
            return None;
        }
        let id = participant_id(mri);
        (!id.is_empty()).then_some(id)
    })
}

fn member_email(member: &Value) -> Option<String> {
    ["email", "mail", "userPrincipalName"]
        .into_iter()
        .find_map(|key| {
            member
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|email| !email.is_empty())
                .map(str::to_owned)
        })
}

fn same_account_mri(member_mri: &str, signed_in_mri: &str) -> bool {
    member_mri == signed_in_mri || mri_object_id(member_mri) == mri_object_id(signed_in_mri)
}

/// How a Direct row names its **Participant**: a consumer by the full mri, others by the bare id.
pub(super) fn participant_id(mri: &str) -> String {
    if mri.starts_with("8:live:") {
        mri.to_owned()
    } else {
        mri_object_id(mri).to_owned()
    }
}

fn mri_object_id(mri: &str) -> &str {
    mri.strip_prefix("8:orgid:")
        .or_else(|| mri.strip_prefix("8:live:"))
        .unwrap_or(mri)
}

/// The signed-in **Account**'s own MRI, read from the first row that names it.
/// `lastMessage.from` may be a contacts URL that ends in the MRI.
pub(super) fn own_mri_from_csa_chats(rows: &[Value]) -> Option<String> {
    rows.iter()
        .filter_map(signed_in_member_mri)
        .map(|from| from.rsplit('/').next().unwrap_or(from))
        .find(|mri| mri.starts_with("8:"))
        .map(str::to_owned)
}

fn signed_in_member_mri(row: &Value) -> Option<&str> {
    let from = row.pointer("/lastMessage/from").and_then(Value::as_str);
    match row.get("isLastMessageFromMe").and_then(Value::as_bool) {
        Some(true) => from,
        Some(false) => {
            let from = from?;
            let members = row.get("members")?.as_array()?;
            let mut others = members.iter().filter_map(|member| {
                member
                    .get("mri")
                    .and_then(Value::as_str)
                    .filter(|mri| *mri != from)
            });
            let self_mri = others.next()?;
            others.next().is_none().then_some(self_mri)
        }
        None => None,
    }
}

/// A 1:1 the New chat box of a personal account created is not flagged `isOneOnOne`.
fn untitled_pair(row: &Value) -> bool {
    let titled = row["title"].as_str().is_some_and(|t| !t.trim().is_empty());
    !titled && row["members"].as_array().is_some_and(|all| all.len() == 2)
}

/// The Direct **Conversation** with this **Participant**; the one Teams itself flags as
/// 1:1 goes first.
pub(super) fn direct_chat_id_with(rows: &[Value], peer_mri: &str) -> Option<String> {
    let with_peer = |row: &&Value| {
        conversation_kind(row) == Some(ConversationKind::Direct)
            && row["members"]
                .as_array()
                .is_some_and(|all| all.iter().any(|member| member["mri"] == peer_mri))
    };
    let mut found = rows.iter().filter(with_peer);
    let first = found.clone().next();
    found
        .find(|row| row["isOneOnOne"].as_bool() == Some(true))
        .or(first)
        .and_then(|row| row["id"].as_str())
        .map(str::to_owned)
}

fn conversation_kind(row: &Value) -> Option<ConversationKind> {
    let id = row["id"].as_str().unwrap_or("");
    if matches!(row["threadType"].as_str(), Some("topic" | "space")) {
        return Some(ConversationKind::Channel);
    }
    if row["isOneOnOne"].as_bool() == Some(true)
        || id.ends_with("@unq.gbl.spaces")
        || id == "48:notes"
    {
        return Some(ConversationKind::Direct);
    }
    match row["chatType"].as_str() {
        Some("meeting") => Some(ConversationKind::MeetingChat),
        Some("oneOnOne") => Some(ConversationKind::Direct),
        Some("chat") if untitled_pair(row) => Some(ConversationKind::Direct),
        _ => Some(ConversationKind::Group),
    }
}
