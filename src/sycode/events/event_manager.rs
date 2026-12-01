use crate::sycode::init::Editor;
use crossterm::event::{self, Event, poll};
use std::error::Error;
use std::time::Duration;

#[allow(dead_code)]
impl Editor {
  pub fn event_manager(&mut self) -> std::result::Result<bool, Box<dyn Error>> {
    if poll(Duration::from_millis(16))? {
      match event::read()? {
        Event::Key(key_event) => self.mode_flow(key_event),
        Event::Resize(col, row) => {
          self.viewport_width = col as usize;
          self.viewport_height = row as usize;
          let before = (self.cursor.col_pos, self.cursor.row_pos);
          let saved = self.cursor.cursor_grapheme_byte_idx;

          // self.update_softwrap();
          self.cursor.snap(&self.softwrap);

          eprintln!(
            "resize {col}x{row} | saved byte={saved} | before={before:?} | after=({}, {}) | softwrap: {:?}",
            self.cursor.col_pos, self.cursor.row_pos, self.softwrap.display_lines.get(&self.cursor.cline_data.rope_line_no).unwrap().slices
          );
          Ok(false)
        }
        _ => Ok(false),
      }
    } else {
      Ok(false)
    }
  }
}
