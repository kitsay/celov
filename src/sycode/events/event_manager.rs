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
        // WARNING: Do not do layout work in this arm (no snapping, no redrawing).
        //
        // `renderer` calls `event_manager` only AFTER a frame is drawn, so by the
        // time a Resize event arrives, that frame is already finished. Anything
        // changed here shows up one frame late.
        //
        // In an immediate-mode loop, the frame must be built from the current state.
        // Whatever outlives a frame should only change state and let the NEXT frame
        // react to it.
        //
        // That's why cursor snapping lives in `draw()`, behind the `is_resize()` check. 
        // This arm is intentionally empty. It only wakes the loop, and the next
        // frame detects the new size by itself.
        Event::Resize(_col, _row) => Ok(false),

        _ => Ok(false),
      }
    } else {
      Ok(false)
    }
  }
}
