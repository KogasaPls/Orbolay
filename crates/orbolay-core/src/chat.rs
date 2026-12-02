//! Rows for messages posted in the text chat of the user's voice channel.

use std::collections::HashMap;

use crate::{
  app_state::AppState,
  protocol::{ChatMessage, Notification},
  user::avatar_url,
};

/// The row for a voice channel chat message, or `None` when the setting is off, the message is
/// from another channel or from the user, or it has no text.
pub fn chat_row(state: &AppState, message: ChatMessage) -> Option<Notification> {
  let in_call = state
    .call
    .as_ref()
    .is_some_and(|call| call.channel_id == message.channel_id);
  let from_me = state.user_id.as_ref() == Some(&message.author_id);
  if !state.config.show_voice_chat || !in_call || from_me {
    return None;
  }

  let body = format_content(&message.content, &message.mentions);
  if body.trim().is_empty() {
    return None;
  }

  let named = |name: Option<String>| name.filter(|name| !name.is_empty());
  let title = match (named(message.channel_name), named(message.guild_name)) {
    (Some(channel), Some(guild)) => format!("{} ({channel}, {guild})", message.author),
    (Some(channel), None) => format!("{} ({channel})", message.author),
    (None, _) => message.author,
  };

  Some(Notification {
    title,
    body,
    icon: avatar_url(&message.author_id, message.avatar.as_deref()),
    guild_id: Some(message.guild_id),
    channel_id: Some(message.channel_id),
    message_id: Some(message.message_id),
  })
}

/// Replaces Discord's mention, emoji, and spoiler markup in `content` with readable text.
fn format_content(content: &str, mentions: &HashMap<String, String>) -> String {
  let mut out = String::with_capacity(content.len());
  let mut rest = content;

  while let Some(ch) = rest.chars().next() {
    if let Some(after) = rest.strip_prefix("||")
      && let Some(end) = after.find("||")
    {
      out.push_str("[spoiler]");
      rest = &after[end + 2..];
      continue;
    }

    if ch == '<'
      && let Some(end) = rest.find('>')
      && let Some(text) = replace_token(&rest[1..end], mentions)
    {
      out.push_str(&text);
      rest = &rest[end + 1..];
      continue;
    }

    out.push(ch);
    rest = &rest[ch.len_utf8()..];
  }

  out
}

/// Readable text for the inside of a `<...>` token, or `None` when it is not Discord markup.
fn replace_token(inner: &str, mentions: &HashMap<String, String>) -> Option<String> {
  let is_id = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());

  if let Some(id) = inner.strip_prefix("@&") {
    return is_id(id).then(|| "@role".to_owned());
  }
  if let Some(id) = inner.strip_prefix("@!").or_else(|| inner.strip_prefix('@')) {
    return is_id(id).then(|| format!("@{}", mentions.get(id).map_or("user", String::as_str)));
  }
  if let Some(id) = inner.strip_prefix('#') {
    return is_id(id).then(|| "#channel".to_owned());
  }

  let emoji = inner
    .strip_prefix("a:")
    .or_else(|| inner.strip_prefix(':'))?;
  let (name, id) = emoji.split_once(':')?;
  (!name.is_empty() && is_id(id)).then(|| format!(":{name}:"))
}

#[cfg(test)]
mod tests {
  use std::collections::HashMap;

  use super::{chat_row, format_content};
  use crate::{
    app_state::{AppState, Call},
    config::Config,
    protocol::ChatMessage,
  };

  fn message(content: &str) -> ChatMessage {
    ChatMessage {
      message_id: "m".into(),
      channel_id: "voice".into(),
      guild_id: "guild".into(),
      author_id: "1".into(),
      author: "Peer".into(),
      avatar: Some("hash".into()),
      content: content.into(),
      mentions: HashMap::new(),
      channel_name: Some("Lounge".into()),
      guild_name: Some("Server".into()),
    }
  }

  fn in_call() -> AppState {
    AppState {
      user_id: Some("me".into()),
      call: Some(Call {
        channel_id: "voice".into(),
        guild_id: Some("guild".into()),
        members: Vec::new(),
      }),
      ..AppState::new(Config {
        show_voice_chat: true,
        ..Config::default()
      })
    }
  }

  #[test]
  fn rows_are_titled_with_the_author_channel_and_server() {
    let row = chat_row(&in_call(), message("hi")).unwrap();
    assert_eq!(row.title, "Peer (Lounge, Server)");
    assert_eq!(row.body, "hi");
    assert_eq!(
      row.icon,
      "https://cdn.discordapp.com/avatars/1/hash.png?size=160"
    );
    assert_eq!(row.message_id.as_deref(), Some("m"));

    let unnamed = ChatMessage {
      channel_name: Some(String::new()),
      ..message("hi")
    };
    assert_eq!(chat_row(&in_call(), unnamed).unwrap().title, "Peer");
  }

  #[test]
  fn only_others_messages_in_the_current_channel_are_shown_when_enabled() {
    let mut state = in_call();
    let elsewhere = ChatMessage {
      channel_id: "other".into(),
      ..message("hi")
    };
    let mine = ChatMessage {
      author_id: "me".into(),
      ..message("hi")
    };
    assert_eq!(chat_row(&state, elsewhere), None);
    assert_eq!(chat_row(&state, mine), None);
    assert_eq!(chat_row(&state, message("  ")), None);

    state.config.show_voice_chat = false;
    assert_eq!(chat_row(&state, message("hi")), None);
    state.config.show_voice_chat = true;
    state.call = None;
    assert_eq!(chat_row(&state, message("hi")), None);
  }

  #[test]
  fn markup_is_replaced_with_readable_text() {
    let mentions = HashMap::from([("42".to_owned(), "Friend".to_owned())]);
    assert_eq!(
      format_content(
        "<@42> <@!7> <@&9> <#5> <:wave:123> <a:spin:456> ||secret|| <b> <@x>",
        &mentions
      ),
      "@Friend @user @role #channel :wave: :spin: [spoiler] <b> <@x>"
    );
    assert_eq!(format_content("a || b", &mentions), "a || b");
    assert_eq!(format_content("héllo <3", &mentions), "héllo <3");
  }
}
