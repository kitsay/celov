use unicode_width::UnicodeWidthStr;

use crate::sycode::softwrap::word_wrap::Softwrap;

// The data concerned to where cursor stands.
#[allow(dead_code)]
pub struct CursorLineData {
  pub rope_line_no: usize,
  pub max_width: usize,
}

#[allow(dead_code)]
impl Softwrap {
  // Returns the rope line number along width of the row number entered.
  // May return None if the given row number is greater than the total rows present.
  pub fn get_cursor_line_data(&self, row: usize) -> Option<CursorLineData> {
    if row
      > self
        .display_lines
        .last_key_value()
        .unwrap()
        .1
        .row_range
        .end
        .saturating_sub(1)
    {
      return None;
    }

    for (line_no, data) in self.display_lines.iter() {
      if data.row_range.end.saturating_sub(1) < row {
        continue;
      }

      if data.row_range.end.saturating_sub(1) >= row {
        // Rows and row_range are zero indexed.
        // row_range.start is the row offset

        // Here is an example:
        //
        // Range: 8..16
        // Diff: 16 - 8 = 8
        // If, I replace start with 0 then end will be 2 for range type Range Exclusive.
        //
        // 0 = 8
        // 1 = 9
        // 2 = 10
        // 3 = 11
        // 4 = 12
        // ...
        //
        // So, 12 - 8 = 4 == zero_index_num at 12.
        // Hence:
        let idx_num = row - data.row_range.start;
        let max_width = data.slices.get(idx_num).unwrap().width();
        return Some(CursorLineData {
          rope_line_no: *line_no,
          max_width,
        });
      }
    }
    None
  }
}
