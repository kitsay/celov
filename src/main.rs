use crate::celov::Celov;

mod celov;
mod cmd;
mod fgit;
mod sycode;
mod misc;

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
  cmd::parser();
  let mut app = Celov::new()?;
  app.editor.run()?;
  Celov::write_to_log((app.editor.cursor.col_pos, app.editor.cursor.row_pos))?;
  Ok(())
}
