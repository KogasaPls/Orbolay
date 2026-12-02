use freya::prelude::*;
use orbolay_core::{app_state::AppHandle, config::Corner, protocol::Notification};

use crate::{
  components::MessageRow,
  layout::{corner_gaps, to_alignment},
  util::{scale::UiScale, theme::Theme},
};

#[derive(PartialEq)]
#[expect(
  clippy::struct_excessive_bools,
  reason = "independent settings and overlay state"
)]
pub struct MessagesSection {
  pub messages: Vec<Notification>,
  pub is_open: bool,
  pub is_censor: bool,
  pub message_alignment: Corner,
  pub message_offset_x: i32,
  pub message_offset_y: i32,
  pub messages_semitransparent: bool,
  pub notification_template: Option<String>,
  pub multiline: bool,
  pub app: AppHandle,
  pub theme: Theme,
  pub ui_scale: UiScale,
}

impl Component for MessagesSection {
  fn render(&self) -> impl IntoElement {
    let scale = self.ui_scale;
    let (x, y) = self.message_alignment.axes();
    let gaps = corner_gaps(
      self.message_alignment,
      scale.int(self.message_offset_x) as f32,
      scale.int(self.message_offset_y) as f32,
    );
    let opacity = if self.messages_semitransparent && !self.is_open {
      0.5_f32
    } else {
      1.0_f32
    };

    self.messages.iter().fold(
      rect()
        .direction(Direction::Vertical)
        .cross_align(to_alignment(x))
        .main_align(to_alignment(y))
        .position(Position::new_absolute().top(0.).left(0.))
        .background(Color::TRANSPARENT)
        .height(Size::fill())
        .width(Size::fill())
        .padding(gaps)
        .opacity(opacity),
      |el, message| {
        if self.is_censor {
          el
        } else {
          el.child(MessageRow {
            app: self.app.clone(),
            message: message.clone(),
            theme: self.theme,
            notification_template: self.notification_template.clone(),
            multiline: self.multiline,
            ui_scale: scale,
          })
        }
      },
    )
  }
}
