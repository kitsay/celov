use crate::sycode::{
  cursor::cursor_struct::Cursor,
  softwrap::{row_find::CursorLineData, word_wrap::Softwrap},
};
use std::ops::Add;

use unicode_width::UnicodeWidthStr;

impl Cursor {
  pub fn build_pre_resize_cursor_data(&mut self, softwrap: &Softwrap) {
    self.cline_data = self.get_cursor_line_data(softwrap).unwrap();
    self.cursor_grapheme_byte_idx = self.get_cursor_grapheme_global_byte_idx(softwrap);
  }

  pub fn snap(&mut self, softwrap: &Softwrap) {
    let cursor_cord = self.get_cursor_cords(softwrap);

    self.col_pos = cursor_cord.col_pos;
    self.row_pos = cursor_cord.row_pos;
  }

  // Returns the rope line number along width of the row number entered.
  // May return None if the given row number is greater than the total rows present.
  pub fn get_cursor_line_data(&self, softwrap: &Softwrap) -> Option<CursorLineData> {
    if self.row_pos
      > softwrap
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

    for (line_no, data) in softwrap.display_lines.iter() {
      if data.row_range.end.saturating_sub(1) < self.row_pos {
        continue;
      }

      if data.row_range.end.saturating_sub(1) >= self.row_pos {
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
        let idx_num = self.row_pos - data.row_range.start;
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
    softwrap: &Softwrap,
  ) -> usize {
    // This would track global byte position of each grapheme.
    let mut running_byte = 0usize;

    for (idx, slice) in softwrap
      .display_lines
      .get(&self.cline_data.rope_line_no)
      .unwrap()
      .slices
      .iter()
      .enumerate()
    {
      // Return preperation for the case where
      // the index of the slices vector of the rope line is being the iterated.
      // Basically, the row at which our cursor is before Resize Event.
      if idx == self.cline_data.slice_idx {
        let vec_grapheme_data = Softwrap::generate_grapheme_data(slice);
        for grapheme_data in vec_grapheme_data.iter() {
          // Task: Check and compare the value of subtracted and unsubtracted .
          //
          // Reason to subtract: I am really confused on what will be the cumsum and real col at a grapheme. Since a cumsum is not 0 indexed but my cursor cordinates are, so, it is quite confusing.
          if self.col_pos == grapheme_data.cumsum_width.saturating_sub(1) {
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
    softwrap: &Softwrap,
  ) -> Cursor {
    let mut running_byte = 0usize;
    let mut cursor = Cursor::default();
    let data = softwrap
      .display_lines
      .get(&self.cline_data.rope_line_no)
      .unwrap();
    for (idx, slice) in data.slices.iter().enumerate() {
      if slice.len().saturating_sub(1) < self.col_pos {
        running_byte += slice.len();
        continue;
      }
      for grapheme in Softwrap::generate_grapheme_data(slice).iter() {
        if grapheme.byte_idx_range.start.add(running_byte) == self.cursor_grapheme_byte_idx {
          cursor = Cursor {
            row_pos: data.row_range.start.add(idx),
            col_pos: grapheme.cumsum_width.saturating_sub(1),
            cursor_grapheme_byte_idx: 0,
            cline_data: CursorLineData::default(),
          }
        }
      }
    }
    cursor
  }
}
