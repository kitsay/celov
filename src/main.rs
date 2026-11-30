use crate::app::App;

mod app;
mod fgit;
mod sycode;

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
  let mut app = App::new()?;
  app.editor.run()?;
  App::write_to_log((app.editor.cursor.col_pos, app.editor.cursor.row_pos))?;
  Ok(())
}
