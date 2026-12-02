use orbolay_core::{config::NOTIFICATION_TEMPLATES, protocol::Notification};

use crate::util::{
  html_template::{Template, TemplateSpec, TemplateStore, escape_html, fill},
  text::{estimate_lines, strip, truncate_to_lines},
  theme::Theme,
};

const TITLE_TOKEN: &str = "{{title}}";
const BODY_TOKEN: &str = "{{body}}";
const ICON_TOKEN: &str = "{{icon}}";
const ACTIONS_TOKEN: &str = "{{actions}}";

/// Width and height a notification template is laid out at, before UI scaling.
const SIZE: (u32, u32) = (400, 66);
/// The most lines a body wraps onto in the built-in template.
const MULTILINE_LINES: u32 = 3;
/// Width of the built-in template's body text: the row less its padding, icon, and gap.
const BODY_WIDTH_PX: f32 = 324.;
/// Line height of the built-in template's body text.
const BODY_LINE_PX: u32 = 18;

static STORE: TemplateStore = TemplateStore::new(TemplateSpec {
  kind: "notification",
  dir: NOTIFICATION_TEMPLATES,
  root_id: "notification",
  image_token: ICON_TOKEN,
  required_tokens: &[TITLE_TOKEN, BODY_TOKEN],
  builtin: include_str!("../../../../templates/notification/index.html"),
});

pub fn list_notification_templates() -> Vec<String> {
  STORE.list()
}

pub fn load_notification_template(name: Option<&str>) -> Template {
  STORE.load(name)
}

/// A notification filled into a template, and the size it is laid out at before UI scaling.
pub struct RenderedNotification {
  pub html: String,
  pub size: (u32, u32),
}

/// Fills `template` with `notification`. The built-in template cuts the body to fit with an
/// ellipsis, since the HTML renderer does not draw `text-overflow`, and with `multiline` wraps it
/// onto up to [`MULTILINE_LINES`] lines and grows to fit. Custom templates get the whole body on
/// one line at the standard size.
pub fn render_notification(
  template: &Template,
  notification: &Notification,
  theme: &Theme,
  multiline: bool,
) -> RenderedNotification {
  let icon = icon_url(&notification.icon);
  let mut classes = Vec::new();
  if icon.is_none() {
    classes.push("no-icon");
  }

  let (body, size) = if template.is_builtin() {
    let lines = if multiline {
      classes.push("multiline");
      estimate_lines(&notification.body, BODY_WIDTH_PX, MULTILINE_LINES)
    } else {
      1
    };
    (
      truncate_to_lines(&notification.body, BODY_WIDTH_PX, lines),
      (SIZE.0, SIZE.1 + (lines - 1) * BODY_LINE_PX),
    )
  } else {
    (strip(&notification.body), SIZE)
  };

  let html = fill(
    &template.render_root(&classes, Vec::new(), theme),
    &[
      (TITLE_TOKEN, &escape_html(&notification.title)),
      (BODY_TOKEN, &escape_html(&body)),
      (
        ICON_TOKEN,
        &escape_html(icon.as_deref().unwrap_or_default()),
      ),
      (ACTIONS_TOKEN, ""),
    ],
  );
  RenderedNotification { html, size }
}

/// Discord gives us both full URLs and relative URLs, this handles those
fn icon_url(icon: &str) -> Option<String> {
  if icon.trim().is_empty() {
    return None;
  }

  url::Url::parse("https://discord.com")
    .and_then(|base| base.join(icon))
    .ok()
    .filter(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
    .map(String::from)
}

#[cfg(test)]
mod tests {
  use freya::prelude::Color;
  use orbolay_core::protocol::Notification;

  use super::{RenderedNotification, load_notification_template, render_notification};
  use crate::util::theme::Theme;

  fn render_with(notification: &Notification, multiline: bool) -> RenderedNotification {
    let theme = Theme::from_values(Color::BLACK, Color::WHITE, 10.);
    render_notification(
      &load_notification_template(None),
      notification,
      &theme,
      multiline,
    )
  }

  fn render(notification: &Notification) -> String {
    render_with(notification, false).html
  }

  fn long_body() -> Notification {
    Notification {
      title: "Title".into(),
      body: "word ".repeat(100),
      ..Default::default()
    }
  }

  #[test]
  fn long_bodies_are_cut_to_one_line_with_an_ellipsis() {
    let rendered = render_with(&long_body(), false);
    assert_eq!(rendered.size, (400, 66));
    assert!(rendered.html.contains("word w\u{2026}</div>"));
    assert!(
      rendered
        .html
        .contains(r#"<div id="notification" class="no-icon">"#)
    );
  }

  #[test]
  fn multiline_bodies_grow_the_row_up_to_three_lines() {
    let rendered = render_with(&long_body(), true);
    assert_eq!(rendered.size, (400, 66 + 2 * 18));
    assert!(
      rendered
        .html
        .contains(r#"<div id="notification" class="no-icon multiline">"#)
    );

    let short = Notification {
      body: "hi".into(),
      ..long_body()
    };
    assert_eq!(render_with(&short, true).size, (400, 66));
  }

  #[test]
  fn relative_icons_resolve_against_discord() {
    let html = render(&Notification {
      title: "Title".into(),
      body: "line\nbreak".into(),
      icon: "/assets/icon.png".into(),
      ..Default::default()
    });
    assert!(html.contains("https://discord.com/assets/icon.png"));
    assert!(html.contains("line break"));
    assert!(html.contains(r#"<div id="notification">"#));
  }

  #[test]
  fn the_legacy_actions_token_renders_nothing() {
    let html = render(&Notification {
      title: "Call".into(),
      ..Default::default()
    });
    assert!(html.contains(r#"<div id="notification" class="no-icon">"#));
    assert!(!html.contains("{{actions}}"));
  }
}
