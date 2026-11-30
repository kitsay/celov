use std::ops::Add;

use unicode_width::UnicodeWidthStr;

use crate::sycode::{cursor::cursor_struct::Cursor, softwrap::word_wrap::Softwrap};

// The data concerned to where cursor stands.
#[allow(dead_code)]
pub struct CursorLineData {
  pub rope_line_no: usize,
  pub max_width: usize,
  pub slice_idx: usize,
}

#[allow(dead_code)]
impl Softwrap {
  // Returns the rope line number along width of the row number entered.
  // May return None if the given row number is greater than the total rows present.
  pub fn get_cursor_line_data(&self, cursor_row: usize) -> Option<CursorLineData> {
    if cursor_row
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
      if data.row_range.end.saturating_sub(1) < cursor_row {
        continue;
      }

      if data.row_range.end.saturating_sub(1) >= cursor_row {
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
        let idx_num = cursor_row - data.row_range.start;
        let max_width = data.slices.get(idx_num).unwrap().width();
        return Some(CursorLineData {
          rope_line_no: *line_no,
          max_width,
          slice_idx: idx_num,
        });
      }
    }
    None
  }

  // Returns the global byte idx of grapheme under cursor.
  pub fn get_cursor_grapheme_global_byte_idx(
    &self,
    cline_data: &CursorLineData,
    cursor_col: usize,
  ) -> usize {
    // This would track global byte position of each grapheme.
    let mut running_byte = 0usize;

    for (idx, slice) in self
      .display_lines
      .get(&cline_data.rope_line_no)
      .unwrap()
      .slices
      .iter()
      .enumerate()
    {
      // Return preperation for the case where
      // the index of the slices vector of the rope line is being the iterated.
      // Basically, the row at which our cursor is before Resize Event.
      if idx == cline_data.slice_idx {
        let vec_grapheme_data = Softwrap::generate_grapheme_data(slice);
        for grapheme_data in vec_grapheme_data.iter() {
          // Task: Check and compare the value of subtracted and unsubtracted .
          //
          // Reason to subtract: I am really confused on what will be the cumsum and real col at a grapheme. Since a cumsum is not 0 indexed but my cursor cordinates are, so, it is quite confusing.
          if cursor_col == grapheme_data.cumsum_width.saturating_sub(1) {
            // turn it global byte idx
            running_byte += grapheme_data.byte_idx_range.start;
            break;
          }
        }
      }

      // Since, a string can be written as:
      //
      // base1 = byte_length1 = string.len()
      //
      // the string2 if being joined to string1 then the global byte index of grapheme's of second string will be:
      // gbyte_idx = base1 + local_byte_idx
      //
      // Note: Base2 = Base1 + string_two.len()
      // Base1 + Base2 = Base3 for 3rd string.
      //
      // This method is called `Running Offset` so I named the variable `running_byte` for convinience.
      running_byte += slice.len();
    }
    running_byte
  }

  pub fn get_cursor_cords(
    &self,
    cursor_grapheme_global_byte_pos: usize,
    cline_data: &CursorLineData,
    cursor_col: usize,
  ) -> Cursor {
    let mut running_byte = 0usize;
    let mut cursor = Cursor::default();
    let data = self.display_lines.get(&cline_data.rope_line_no).unwrap();
    for (idx, slice) in data.slices.iter().enumerate() {
      if slice.len().saturating_sub(1) < cursor_col {
        running_byte += slice.len();
        continue;
      }
      for grapheme in Softwrap::generate_grapheme_data(slice).iter() {
        if grapheme.byte_idx_range.start.add(running_byte) == cursor_grapheme_global_byte_pos {
          cursor = Cursor {
            row_pos: data.row_range.start.add(idx),
            col_pos: grapheme.cumsum_width.saturating_sub(1),
          }
        }
      }
    }
    cursor
  }
}
