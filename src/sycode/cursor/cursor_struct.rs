/// Cordinates of native cursor.
/// Note: Ratatui accepts cordinates in `(col, row)` format instead of `(row, col)`.
#[derive(Default, Clone, Copy)]
pub struct Cursor {
  /// Zero-indexed column cordinate.
  pub col: usize,
  /// Zero-indexed row cordinate.
  pub row: usize,
  /// The byte idx (at grapheme start) of the rope line.
  /// Helps snapping back to the exact character of the word after resize.
  pub cursor_byte_idx: usize,
  /// Turns true when cursor moves due to a key press/command.
  pub anchor_dirty: bool,
  /// The data about current cursor row using which the `self.cursor_byte_idx` is built.
  pub cursor_row_data: CursorRowData,
}


/// The data concerned to the row where cursor stands.
#[derive(Default, Clone, Copy)]
#[allow(dead_code)]
pub struct CursorRowData {
  /// The rope line number (equals `line_no - 1`) is the line number at which the current `cursor` is standing.
  pub rope_line_no: usize,
  /// The width of the row at which cursor is standing.
  pub cursor_row_width: usize,
  /// Same as `self.cursor.row`.
  /// Equals to the index of `slices` vector.
  /// Basically, tells at which index of the `self.softwrap.display_lines.get(rope_line_no).unwrap().slices` vector resides the `self.cursor.row`.
  pub slice_idx: usize,

  pub is_last_slice: bool,
}
