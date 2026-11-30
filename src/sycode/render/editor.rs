use crate::sycode::init::Editor;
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

        // Render the current buffer.
        // Note: terminal.draw() don't allows to return anything except ()
        catch_error = self.display_rope(frame);
        self.cursor.build_pre_resize_cursor_data(&self.softwrap);
      })?;
      catch_error?;

      // Open the error here.
      // Note: If Err then loop will break.

      // If break signal via keys then -> Break.
      // Executes specific task via keys.
      if self.event_manager()? {
        break Ok(());
      }
    }
  }
}
