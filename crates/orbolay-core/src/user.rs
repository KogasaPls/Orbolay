use std::time::Instant;

/// What a member's voice status looks like: deafened outranks muted, which outranks speaking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserVoiceState {
  Speaking,
  NotSpeaking,
  Muted,
  Deafened,
}

#[derive(Clone, Debug, PartialEq)]
#[expect(
  clippy::struct_excessive_bools,
  reason = "independent voice flags reported by Discord"
)]
pub struct User {
  pub name: String,
  pub id: String,
  /// Discord avatar hash; `None` uses the default avatar.
  pub avatar: Option<String>,
  pub muted: bool,
  pub deafened: bool,
  pub speech: Speech,
  /// Soundboard playback, which lingers like speech.
  pub sound: Speech,
  pub streaming: bool,
  pub camera: bool,
  pub volume: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Speech {
  #[default]
  Silent,
  Speaking,
  /// Stopped speaking but still shown as speaking until `until`.
  Grace {
    until: Instant,
  },
}

/// Something a member does that is shown while active and for a grace period after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Activity {
  Speech,
  Sound,
}

impl User {
  pub const fn activity_mut(&mut self, activity: Activity) -> &mut Speech {
    match activity {
      Activity::Speech => &mut self.speech,
      Activity::Sound => &mut self.sound,
    }
  }

  pub const fn voice_state(&self) -> UserVoiceState {
    if self.deafened {
      UserVoiceState::Deafened
    } else if self.muted {
      UserVoiceState::Muted
    } else if !matches!(self.speech, Speech::Silent) {
      UserVoiceState::Speaking
    } else {
      UserVoiceState::NotSpeaking
    }
  }
}

use crate::protocol::MemberState;

/// The CDN URL of a Discord avatar; `None` gives the default avatar for `user_id`.
pub fn avatar_url(user_id: &str, avatar: Option<&str>) -> String {
  avatar.map_or_else(
    || {
      let index = user_id.parse::<u64>().map_or(0, |id| (id >> 22) % 6);
      format!("https://cdn.discordapp.com/embed/avatars/{index}.png")
    },
    |hash| format!("https://cdn.discordapp.com/avatars/{user_id}/{hash}.png?size=160"),
  )
}

/// Discord local volume range is 0 to this, with 100 as the default.
pub const MAX_VOLUME: f32 = 200.;

fn local_volume(volume: f32) -> f32 {
  volume.clamp(0., MAX_VOLUME)
}

impl User {
  /// A member who just appeared, not yet speaking.
  pub fn joined(state: MemberState) -> Self {
    Self {
      name: state.username.unwrap_or_else(|| "Unknown".to_owned()),
      id: state.user_id,
      avatar: state.avatar,
      muted: state.mute,
      deafened: state.deaf,
      speech: Speech::Silent,
      sound: Speech::Silent,
      streaming: state.streaming,
      camera: state.camera,
      volume: state.volume.map_or(100., local_volume),
    }
  }

  pub fn set_volume(&mut self, volume: f32) {
    self.volume = local_volume(volume);
  }

  /// Applies a full state update, keeping what it does not carry: speech, and the name, avatar,
  /// and volume when they are missing.
  pub fn update(&mut self, state: MemberState) {
    if let Some(name) = state.username {
      self.name = name;
    }
    if state.avatar.is_some() {
      self.avatar = state.avatar;
    }
    if let Some(volume) = state.volume {
      self.volume = local_volume(volume);
    }
    self.muted = state.mute;
    self.deafened = state.deaf;
    self.streaming = state.streaming;
    self.camera = state.camera;
  }
}
