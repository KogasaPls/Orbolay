// Remove some stuff that would break formatting
pub fn strip(text: impl AsRef<str>) -> String {
  text.as_ref().replace('\n', " ")
}

pub fn censor(text: impl AsRef<str>) -> String {
  format!("{}...", text.as_ref().chars().next().unwrap_or('?'))
}

/// Share of a line's width that estimated text may fill, which absorbs estimation error.
const WRAP_HEADROOM: f32 = 0.95;

/// Approximate advance width of `c` at the built-in notification template's 14px body font.
const fn char_px(c: char) -> f32 {
  match c as u32 {
    0x30..=0x39 => 8.0,
    0x41..=0x5A => 9.0,
    0x00..=0x7F => 6.5,
    0x0300..=0x036F | 0x200B..=0x200F | 0xFE00..=0xFE0F => 0.0,
    0x2600..=0x27BF | 0x1F000..=0x1FAFF => 18.0,
    0x1100..=0x115F
    | 0x2E80..=0xA4CF
    | 0xAC00..=0xD7A3
    | 0xF900..=0xFAFF
    | 0xFE30..=0xFE4F
    | 0xFF00..=0xFF60
    | 0xFFE0..=0xFFE6
    | 0x20000..=0x3FFFD => 12.5,
    _ => 7.0,
  }
}

fn text_px(text: &str) -> f32 {
  text.chars().map(char_px).sum()
}

/// How many lines of `width` pixels `text` wraps onto, from 1 to `max`.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "the line count is a small positive number"
)]
pub fn estimate_lines(text: &str, width: f32, max: u32) -> u32 {
  let lines = (text_px(&strip(text)) / (width * WRAP_HEADROOM)).ceil() as u32;
  lines.clamp(1, max.max(1))
}

/// `text` on one line, cut to fit `max_lines` lines of `width` pixels and ended with an
/// ellipsis when it does not.
#[expect(
  clippy::cast_precision_loss,
  reason = "the line count is a small number"
)]
pub fn truncate_to_lines(text: &str, width: f32, max_lines: u32) -> String {
  let text = strip(text);
  let room = width * max_lines.max(1) as f32 * WRAP_HEADROOM;
  if text_px(&text) <= room {
    return text;
  }

  let budget = room - char_px('\u{2026}');
  let mut used = 0.0;
  let kept: String = text
    .chars()
    .take_while(|c| {
      used += char_px(*c);
      used <= budget
    })
    .collect();
  format!("{}\u{2026}", kept.trim_end())
}

#[cfg(test)]
mod tests {
  use super::{estimate_lines, truncate_to_lines};

  #[test]
  fn short_text_fits_on_one_line() {
    assert_eq!(estimate_lines("hello", 324., 3), 1);
    assert_eq!(estimate_lines("", 324., 3), 1);
    assert_eq!(truncate_to_lines("hello\nthere", 324., 1), "hello there");
  }

  #[test]
  fn long_text_wraps_up_to_the_limit() {
    let long = "word ".repeat(30);
    assert_eq!(estimate_lines(&long, 324., 3), 3);
    assert_eq!(estimate_lines(&"word ".repeat(15), 324., 3), 2);
    assert_eq!(estimate_lines(&long, 324., 0), 1);
  }

  #[test]
  fn text_past_the_limit_ends_with_an_ellipsis() {
    let cut = truncate_to_lines(&"word ".repeat(30), 324., 1);
    assert_eq!(cut, format!("{}w\u{2026}", "word ".repeat(9)));
  }
}
