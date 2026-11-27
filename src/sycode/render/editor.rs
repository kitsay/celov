use crate::sycode::core::Editor;
use crossterm::{
  event::{DisableMouseCapture, EnableMouseCapture},
  execute,
};
use ratatui::DefaultTerminal;
use std::{error::Error, io::stdout, result::Result};

impl Editor {
  /// Result returning wrapper around [`ratatui::run`]. Purely cosmetic.
  pub fn run(&mut self) -> Result<(), Box<dyn Error>> {
    ratatui::run(|terminal| {
      execute!(stdout(), EnableMouseCapture)?;
      self.renderer(terminal)
    })?;

    execute!(stdout(), DisableMouseCapture)?;
    Ok(())
  }

  // Renders the Editor and its components like Fgit, Shell and other visual features using ratatui.
  pub fn renderer(
    &mut self,
    terminal: &mut DefaultTerminal,
  ) -> std::result::Result<(), Box<dyn Error>> {
    loop {
      // To catch Err in the closure
      let mut catch_error = Ok(());

      // The main rendering function for Celov.
      terminal.draw(|frame| {
        // Get frames height and width.
        let area = frame.area();

        // Save for project wide access.
        self.viewport_height = area.height as usize;
        self.viewport_width = area.width as usize;

        // Render Splits.
        self.splits.render(frame);

        // Render the current buffer.
        // Note: terminal.draw() don't allows to return anything except ()
        catch_error = self.display_rope(frame);
      })?;
      catch_error?;

      let max_text_row = self
        .softwrap
        .display_lines
        .last_key_value()
        .map(|(_, v)| v.row_range.end)
        .unwrap();

      //
      // This all shit is not going to solve the issue.
      // To solve it:
      //
      // 1. Get cursor line's  line number.
      // 2. Get cursor_col.
      // 3. cursor_col < after_zoom_viewport_width then fine, cursor stays as is (make it stay).
      // 4. else, 
      // mutate row position and clamp max at max row.
      // self.cursor.row_pos = self.cursor.row_pos.min(max_text_row.saturating_sub(2));
      // let max_width = self.softwrap.get_cursor_line_data(self.cursor.col_pos).unwrap().max_width;
      // self.cursor.col_pos = self.cursor.col_pos.min(max_width);

      // Open the error here.
      // Note: If Err then loop will break.

      // If break signal via keys then -> Break.
      // Executes specific task via keys.
      if self.enable_modal_keymaps()? {
        break Ok(());
      }
    }
  }
}
