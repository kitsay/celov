use crossterm::event::{KeyCode, KeyEvent};
use std::error::Error;
use crate::sycode::{core::Editor, events::keymaps::modal::ModeType};

impl Editor {
  pub fn insert_mode_keymaps(
    &mut self,
    key_event: KeyEvent,
  ) -> std::result::Result<bool, Box<dyn Error>> {
    match key_event.code {
      // Movement Controls
      KeyCode::Up => {
        // self.decrement_cursor_row(1);
        return Ok(false);
      }

      KeyCode::Down => {
        // self.increment_cursor_row(1);
        return Ok(false);
      }

      KeyCode::Left => {
        // self.decrement_cursor_col(1);
        return Ok(false);
      }

      KeyCode::Right => {
        // self.increment_cursor_col(1);
        return Ok(false);
      }

      KeyCode::Char(_char) => {
        // self.insert_char(char);
        return Ok(false);
      }

      KeyCode::Esc => self.mode = ModeType::Normal,

      KeyCode::Backspace => {
        // self.remove_char();
        return Ok(false);
      }

      KeyCode::Enter => {
        // self.new_line();
        return Ok(false);
      }
      _ => {}
    }
    Ok(false)
  }
}
