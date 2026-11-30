use crossterm::event::{self, Event, poll};
use std::error::Error;
use std::time::Duration;
use crate::sycode::core::Editor;
pub mod keymaps;

#[allow(dead_code)]
impl Editor {
  pub fn event_manager(&mut self) -> std::result::Result<bool, Box<dyn Error>> {
    if poll(Duration::from_millis(16))? {
      match event::read()? {
        Event::Key(key_event) => self.mode_flow(key_event),
        Event::Resize(col, row) => Ok(false),
        _ => Ok(false),
      }
    } else {
      Ok(false)
    }
  }
}
