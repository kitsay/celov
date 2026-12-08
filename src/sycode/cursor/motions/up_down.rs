use unicode_width::UnicodeWidthStr;

use crate::sycode::{cursor::cursor_struct::Cursor, softwrap::word_wrap::Softwrap};

/// Contains information about the row at which our cursor would land. Helps to smartly prevent the cursor from landing outside the coulumn width of the target row.
#[derive(Default)]
#[allow(dead_code)]
pub struct TargetRowInfo {
  pub line_idx: usize,
  pub string: String,
}

#[allow(dead_code)]
#[allow(clippy::collapsible_if)]
impl Cursor {
  /// Moves the cursor up by the desired rows.
  /// Intentionally clamped at row 0.
  pub fn move_up_in_rows_by(&mut self, softwrap: &Softwrap, target: usize, viewport_height: usize) {
    self.row = self.row.saturating_sub(target);
    let current_data = self.get_target_data(softwrap, self.row, viewport_height);
    self.land_to_end(current_data);
  }

  /// Moves the cursor down by the desired rows.
  /// Intentionally clamped to the max height of viewport.
  pub fn move_down_in_rows_by(
    &mut self,
    softwrap: &Softwrap,
    target: usize,
    viewport_height: usize,
  ) {
    // Get the last most row number of wrapped lines.
    let max_text_row = softwrap
      .display_lines
      .last_key_value()
      .map(|(_, v)| v.row_range.end)
      .unwrap();

    // mutate row position and clamp max at max row.
    self.row = self
      .row
      .saturating_add(target)
      .min(max_text_row.saturating_sub(2));
    let current_data = self.get_target_data(softwrap, self.row, viewport_height);
    self.land_to_end(current_data);
  }

  /// Get the target row's rope line index along stribg data where the cursor has to land.
  pub fn get_target_data(
    &mut self,
    softwrap: &Softwrap,
    target: usize,
    viewport_height: usize,
  ) -> TargetRowInfo {
    // Return the last slice of the displayed lines for target greater than viewport.
    if target > viewport_height {
      if let Some((idx, value)) = softwrap.display_lines.last_key_value() {
        return TargetRowInfo {
          string: value.slices.last().unwrap().clone(),
          line_idx: *idx,
        };
      }
    }

    // Triggers only if target < viewport_height.
    for (idx, data) in softwrap.display_lines.iter() {
      // Basic checknto skip those ranges that have the end smaller than the target.
      // Let ranges be -> 0..4, 4..9, 9..19
      // Say you've to find -> 6
      // 6 > 4 - 1, skip
      // 6 < 9 - 1, pick
      //
      if target > data.row_range.end.saturating_sub(1) {
        continue;
      }
      // For the end that is equal or less than the target:

      // Given the same example as above we can say:
      // (target - start) + 1 gives the length count under which the slice is standing in the slices vector.
      //
      // (6 - 4) + 1 = 2 + 1 = 3, so => 4, 5, 6
      //
      // So for this key value pair the slices vector at length 3 where the row count becomes 6 is where our string is.
      let range_position = (target - data.row_range.start) + 1;

      // Since, vector is zero indexed then => len - 1 = range_position - 1 = index.
      let slice = data.slices.get(range_position.saturating_sub(1)).unwrap();

      // mutate
      return TargetRowInfo {
        line_idx: *idx,
        string: slice.clone(),
      };
    }

    TargetRowInfo::default()
  }
  /// Whenever your current cursor's `row` positon
  /// on the cursor `line` is greater than
  /// `width` of target line (the line cursor has to land on).
  /// 
  /// Then this function sets the
  /// cursor's `row` to the end of `targt row`
  /// to avoid landing at invalid place in
  /// document buffer.
  fn land_to_end(&mut self, target_info: TargetRowInfo) {
    // Get the cell width of the row line
    // the cursor has to land at.
    let string_width = target_info.string.width();
    // If, cursor's `col` positon is greater than 
    // the `string_width` then ...
    if self.col.ge(&string_width) {
      // set the col position of cursor
      // to the end of string
      self.col = string_width.saturating_sub(1);
    }
  }
}
