use crate::sycode::softwrap::row_find::CursorLineData;

/// Cordinates of native cursor.
/// Note: Ratatui accepts cordinates in `(col, row)` format instead of `(row, col)`.
#[derive(Default, Clone, Copy)]
#[allow(dead_code)]
pub struct Cursor {
  /// Postition of cursor in column.
  pub col_pos: usize,
  /// Position of cursor in rows.
  pub row_pos: usize,
  pub cursor_grapheme_byte_idx: usize,
  pub cline_data: CursorLineData,
}
