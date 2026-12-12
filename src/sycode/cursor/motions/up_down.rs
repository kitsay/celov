use unicode_width::UnicodeWidthStr;

use crate::sycode::{cursor::cursor_struct::Cursor, softwrap::word_wrap::Softwrap};
/// The information about the `row` of the 
/// `viewport` pane. 
/// Containing the informations such as:
/// 1. The `rope_line_idx` number of the row.
/// 2. The `data` of the row in string format.
/// 3. Boolean check to know if that row is the last
///    wrapped slice of the `rope` line or not.
///    **Note:** Is by default set to `true`.
/// 
#[allow(dead_code)]
pub struct TargetRowInfo {
  /// Tells the row belongs to exactly which line
  /// of the rope buffer.
  pub rope_line_idx: usize,
  /// The whole text of that line.
  pub string: String,
  /// By default bool is set to `false` by rust.
  /// But, the default of this field is intentionally `true`.
  ///
  /// **Reason**: I am assuming most users never use softwrap so:
  /// by default on Softwrap being off, every document line
  /// takes exactly 1 terminal row ,and hence, it is the
  /// last and first slice of the unwrapped document line.
  pub is_last_slice: bool,
}

impl Default for TargetRowInfo {
  fn default() -> Self {
      TargetRowInfo {
      rope_line_idx: 0,
      string: String::new(),
      is_last_slice: true,
    }
  }
}

#[allow(dead_code)]
#[allow(clippy::collapsible_if)]
impl Cursor {
  /// Moves the cursor up by the desired rows.
  /// Intentionally clamped at row 0.
  pub fn move_up_in_rows_by(&mut self, softwrap: &Softwrap, target: usize, viewport_height: usize) {
    // For row < target
    //
    // Let, target = 100, row = 2
    // so, 2 - 100 = -98, but saturating sub 
    // would make it 0.
    //
    // For row > target, this works just fine.
    self.row = self.row.saturating_sub(target);

    let land_site = self.get_land_site_data(softwrap, self.row, viewport_height);
    self.land_to_end(land_site);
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
    let current_data = self.get_land_site_data(softwrap, self.row, viewport_height);
    self.land_to_end(current_data);
  }

  /// Returns the [`TargetRowInfo`] containing the `row` as [`String`] and the `rope_line_idx` the row belongs to. 
  pub fn get_land_site_data(
    &mut self,
    softwrap: &Softwrap,
    target_row: usize,
    viewport_height: usize,
  ) -> TargetRowInfo {
    // Return the last slice of the displayed lines for target greater than viewport.
    //
    // If target is greater than the rows present in viewport...
    if target_row > viewport_height {
      // get the last most displayed line
      if let Some((rope_line_idx, rope_slices)) = softwrap.display_lines.last_key_value() {
        // return the string and rope line idx
        return TargetRowInfo {
          string: rope_slices.slices.last().unwrap().clone(),
          rope_line_idx: *rope_line_idx,

          // Cuz, I am currently clamping to the end of viewport.
          is_last_slice: true,
        };
      }
    }

    // Triggers only if target <= viewport_height.
    // Basically, target row is inside or equals viewoprt's height.
    for (rope_line_idx, rope_slices) in softwrap.display_lines.iter() {
      // A basic logic to get the exact row
      // positon of target in display_lines
      //
      // Example:
      //
      // Let ranges be -> 0..4, 4..9, 9..19
      //
      // Say you've to find -> 6
      // 6 > (4 - 1) in range 0..4, skip
      // 6 < (9 - 1) in range 4..9, pick
      //
      if target_row > rope_slices.row_range.end.saturating_sub(1) {
        continue;
      } else {
        // Now, this handles the case where:
        //
        // 1. The row's width == cursor's column positon
        // 2. The row's width > cursor's column position
        //
        // Given the same example as above we can say:
        //
        // Positon in slices vector = (The target row - the start of row range)
        //
        // E.g: Target = 6, Start = 4,
        // => (6 - 4) =  2
        //
        // And, cross-checking through counting
        // the row range manually (4, 5, 6)
        // we get 6 at 2nd positon (zero indexed counting 0, 1, 2)
        //
        //
        let range_position = target_row - rope_slices.row_range.start;
      
        let is_last_slice = range_position == rope_slices.row_range.len().saturating_sub(1);

        // access the exact index
        let slice = rope_slices.slices.get(range_position).unwrap();

        // return
        return TargetRowInfo {
          rope_line_idx: *rope_line_idx,
          string: slice.clone(),
          is_last_slice, 
        };
      }
    }

    // Returns default when nothing matches above.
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
  fn land_to_end(&mut self, target_row_info: TargetRowInfo) {
    // Get the cell width of the row line
    // the cursor has to land at.
    let string_width = target_row_info.string.width();
    // If, cursor's `col` positon is greater than
    // the `string_width` then ...
    if self.col.ge(&string_width) {
      // set the col position of cursor
      // to the end of string
      //
      // if the target row is the end row of wrapped document line,
      // then land just before line terminating character.
      if target_row_info.is_last_slice {
        self.col = string_width.saturating_sub(1);
        return;
      }

      // The rest of the wrapped line except
      // the last wrapped slice of that line 
      // is almost always line terminating character free.
      self.col = string_width;
    }
  }
}
