use crate::sycode::init::Editor;
use crossterm::event::{self, Event, poll};
use std::error::Error;
use std::time::Duration;

#[allow(dead_code)]
impl Editor {
  pub fn event_manager(&mut self) -> std::result::Result<bool, Box<dyn Error>> {
    if poll(Duration::from_millis(16))? {
      match event::read()? {
        Event::Key(key_event) => {
          self.cursor.anchor_dirty = true;
          self.mode_flow(key_event)
        }
        // Warning: Do add all the update/redraw related changes and things to the `terminal.draw` function inside `Editor::renderer`. 
        Event::Resize(_col, _row) => Ok(false),

        _ => Ok(false),
      }
    } else {
      Ok(false)
    }
  }
}
