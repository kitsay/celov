use crate::sycode::{core::Editor, events::keymaps::modal::ModeType};
use crossterm::event::{KeyCode, KeyModifiers};
use std::error::Error;

use crossterm::event::{ KeyEvent};
// True means break
// False means continue the loop
#[allow(dead_code)]
#[allow(clippy::collapsible_if)]
impl Editor {
  pub fn normal_mode_keymaps(
    &mut self,
    key_event: KeyEvent,
  ) -> std::result::Result<bool, Box<dyn Error>> {
    match key_event.code {
      KeyCode::Char('q') if key_event.modifiers == KeyModifiers::CONTROL => {
        return Ok(true);
      }

      KeyCode::Char('i') => {
        self.mode = ModeType::Insert;
        return Ok(false);
      }

      // Movement Controls
      KeyCode::Char('k') | KeyCode::Up => {
        self
          .cursor
          .move_up_in_rows_by(&self.softwrap, 1, self.viewport_height);
        return Ok(false);
      }

      KeyCode::Char('j') | KeyCode::Down => {
        self
          .cursor
          .move_down_in_rows_by(&self.softwrap, 1, self.viewport_height);
        return Ok(false);
      }

      KeyCode::Char('h') | KeyCode::Left => {
        self.cursor.move_left(1);
        return Ok(false);
      }

      KeyCode::Char('l') | KeyCode::Right => {
        self
          .cursor
          .move_right(&self.softwrap, 1, self.viewport_height);
        return Ok(false);
      }

      _ => {}
    }
    Ok(false)
  }
}
