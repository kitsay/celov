use std::error::Error;

use crossterm::event::KeyEvent;

use crate::sycode::core::Editor;

#[derive(Default, PartialEq)]
#[allow(dead_code)]
pub enum ModeType {
  #[default]
  Normal,
  Visual,
  Insert,
}

// Note: The keymaps are editor(Sycode) specific, that's why I've scoped the function to Editor.
//
// Note: The Shell and Fgit will have seperate maps from Sycode.
impl Editor {
  pub fn mode_flow(&mut self, key_event: KeyEvent) -> std::result::Result<bool, Box<dyn Error>> {
    match self.mode {
      ModeType::Normal => Ok(self.normal_mode_keymaps(key_event)?),
      ModeType::Visual => Ok(self.normal_mode_keymaps(key_event)?),
      ModeType::Insert => Ok(self.insert_mode_keymaps(key_event)?),
    }
  }
}
