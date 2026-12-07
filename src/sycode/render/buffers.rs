use crate::sycode::{init::Editor, unicode::unicode_struct::Unicode};
use ratatui::{
  Frame,
  text::{Line, Text},
  widgets::Paragraph,
};

impl Editor {
  pub fn draw(&mut self, frame: &mut Frame) -> Result<(), Box<dyn std::error::Error>> {
    let numline_width = self.build_numline_width();
    self.panes.divide(frame, numline_width);
    self.update_softwrap();

    // 1. Resized since last frame? Snap using THIS frame's layout.
    if self.is_resize() {
      if !self.cursor.anchor_dirty {
        self.cursor.snap(&self.softwrap);
      }
      self.update_prev_frame_size();
    }

    // 2. Draw text, then the cursor at the (possibly snapped) position.
    self.draw_buffer(frame);
    self.cursor.render(&self.mode, frame, false)?;

    // 3. Save the anchor ONLY when the user moved the cursor.
    if self.cursor.anchor_dirty {
      self.cursor.build_pre_resize_cursor_data(&self.softwrap);
      self.cursor.anchor_dirty = false;
    }

    Ok(())
  }

  fn update_prev_frame_size(&mut self) {
    self.last_frame_size = (self.viewport_width, self.viewport_height);
  }

  fn is_resize(&mut self) -> bool {
    let size = (self.viewport_width, self.viewport_height);
    size != self.last_frame_size
  }

  fn update_softwrap(&mut self) {
    self.softwrap.wrap_lines_for_viewport(
      &mut self.rope,
      &mut 0,
      &self.icu,
      self.viewport_width,
      self.viewport_height,
    );
  }

  fn draw_buffer(&mut self, frame: &mut Frame) {
    let mut lines: Vec<ratatui::text::Line> = Vec::new();
    for v in self.softwrap.display_lines.values() {
      for slice in v.slices.iter() {
        let debugger_slice = Self::escape_hidden_chars(slice);

        // into_bidrectional_line() can have an internal panic for empty string.
        if !debugger_slice.is_empty() {
          let bidi_line = Unicode::into_bidirectional_line(&debugger_slice).reordered_line;
          lines.push(Line::raw(bidi_line));
        } else {
          lines.push(Line::raw(debugger_slice));
        }
      }
    }
    let paragraph = Paragraph::new(Text::from(lines));
    frame.render_widget(paragraph, frame.area());
  }

  fn escape_hidden_chars(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
      match c {
        '\n' => out.push_str("\\n"),
        '\r' => out.push_str("\\r"),
        '\t' => out.push_str("\\t"),
        '\0' => out.push_str("\\0"),
        _ => out.push(c),
      }
    }
    out
  }
}
