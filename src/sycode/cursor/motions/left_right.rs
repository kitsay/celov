use crate::sycode::{cursor::cursor_struct::Cursor, softwrap::word_wrap::Softwrap};

#[allow(dead_code)]
impl Cursor {
  pub fn move_left(&mut self, target: usize) {
    self.col = self.col.saturating_sub(target);
  }

  pub fn move_right(&mut self, softwrap: &Softwrap, target: usize, viewport_height: usize) {
    let cline_data = self.get_cursor_line_data(softwrap).unwrap();
    if cline_data.is_last_slice {
      self.col = self
        .col
        .saturating_add(target)
        // todo:
        // if it is last slice of line then stand less by -1
        // if not then don't
        .min(cline_data.cursor_row_width.saturating_sub(1));
      return;
    }
    self.col = self
      .col
      .saturating_add(target)
      // todo:
      // if it is last slice of line then stand less by -1
      // if not then don't
      .min(cline_data.cursor_row_width);
  }
}
