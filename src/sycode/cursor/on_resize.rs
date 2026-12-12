use crate::sycode::{
  cursor::cursor_struct::{Cursor, CursorRowData}, softwrap::word_wrap::Softwrap,
};

use unicode_width::UnicodeWidthStr;

impl Cursor {
  // Call this BEFORE the resize (saves the cursor's global byte position).
  pub fn build_pre_resize_cursor_data(&mut self, softwrap: &Softwrap) {
    if let Some(data) = self.get_cursor_line_data(softwrap) {
      self.cursor_row_data = data;
      self.cursor_byte_idx = self.get_cursor_grapheme_global_byte_idx(softwrap);
    }
  }

  // Call this AFTER the resize (lands the cursor on the saved byte).
  pub fn snap(&mut self, softwrap: &Softwrap) {
    // get_cursor_cords returns (col, row)
    let (col, row) = self.get_cursor_cords(softwrap);
    self.col = col;
    self.row = row;
  }

  // Returns the rope line number and slice index of the cursor's row.
  // Returns None if the row is greater than the total rows present.
  pub fn get_cursor_line_data(&self, softwrap: &Softwrap) -> Option<CursorRowData> {

    // Todo: Find what is the meaning of...
    //
    //
    let last_row = softwrap
      .display_lines
      .last_key_value()?
      .1
      .row_range
      .end
      .saturating_sub(1);

    if self.row > last_row {
      return None;
    }
    //
    //
    // ... this block.

    for (rope_line_no, rope_slices) in softwrap.display_lines.iter() {
      // Skip lines that end before the cursor's row.
      if rope_slices.row_range.end.saturating_sub(1) < self.row {
        continue;
      }

      // Since, Range in Rust is always in acesnding order,
      // so, converting the position of one number into 
      // row range can be done by:
      // 
      // E.g, in range 8..16, say we have to convert 
      // 12 into zero idx
      //
      // If I count, 8 as 0, then 12 is 4 (using physical calculation)
      //
      // Now, if I do: 
      //
      // 12 - 8, I get 4
      //
      // Hence, 
      let zero_indexed_pos = self.row - rope_slices.row_range.start;

      // Turns true, when cursor is at the end
      // most row of the wrapped document line.
      let is_last_slice = self.row == rope_slices.row_range.end.saturating_sub(1);

      // The width of slice.
      // The cursor row width.
      let slice_width = rope_slices.slices.get(zero_indexed_pos)?.width();

      return Some(CursorRowData {
        rope_line_no: *rope_line_no,
        cursor_row_width: slice_width,
        slice_idx: zero_indexed_pos,
        is_last_slice,
      });
    }
    None
  }

  // Returns the global byte idx of the grapheme under the cursor.
  pub fn get_cursor_grapheme_global_byte_idx(&self, softwrap: &Softwrap) -> usize {
    // "Running Offset": total bytes of all slices BEFORE the current one.
    // global byte = running_byte + local byte inside the slice.
    let mut running_byte = 0usize;

    let slices = &softwrap
      .display_lines
      .get(&self.cursor_row_data.rope_line_no)
      .unwrap()
      .slices;

    for (idx, slice) in slices.iter().enumerate() {
      if idx == self.cursor_row_data.slice_idx {
        for g in Softwrap::generate_grapheme_data(slice).iter() {
          // cumsum_width is the END column (it counts from 1).
          // The grapheme covers zero-indexed columns start..end.
          let w = slice[g.byte_idx_range.clone()].width();
          let start_col = g.cumsum_width - w;

          if (start_col..g.cumsum_width).contains(&self.col) {
            return running_byte + g.byte_idx_range.start;
          }
        }
        // Cursor is after the last grapheme (end of row).
        return running_byte + slice.len();
      }

      // Only ONE of these, once per slice.
      running_byte += slice.len();
    }
    running_byte
  }

  // Returns (col, row) where the saved byte lands in the new layout.
  pub fn get_cursor_cords(&self, softwrap: &Softwrap) -> (usize, usize) {
    let Some(data) = softwrap.display_lines.get(&self.cursor_row_data.rope_line_no) else {
      return (self.col, self.row);
    };

    let last_idx = data.slices.len().saturating_sub(1);
    let mut running_byte = 0usize;

    for (idx, slice) in data.slices.iter().enumerate() {
      for g in Softwrap::generate_grapheme_data(slice).iter() {
        if running_byte + g.byte_idx_range.start == self.cursor_byte_idx {
          let w = slice[g.byte_idx_range.clone()].width();
          let col = g.cumsum_width - w; // start column, zero indexed
          let row = data.row_range.start + idx;
          return (col, row);
        }
      }

      // Cursor was at the very end of the line (or on an empty line).
      if idx == last_idx && running_byte + slice.len() == self.cursor_byte_idx {
        return (slice.width(), data.row_range.start + idx);
      }

      // Once per slice, OUTSIDE the grapheme loop.
      running_byte += slice.len();
    }

    // Fallback (a backup plan): stay put instead of jumping to 0,0.
    (self.col, self.row)
  }
}
