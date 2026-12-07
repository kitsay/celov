use unicode_width::UnicodeWidthStr;

use crate::sycode::init::Editor;

impl Editor {

  /// Returns the width of the number line to construct the numberline itself.
  pub fn build_numline_width(&mut self) -> usize {
    // Get the last line
    // Turn to string
    // Count exactly how much space will it take
    // Add the two blank cells at the start of number line
    //
    // Basically, getting the Helix number line
    self.rope.lines().len().to_string().width() + 2
  }
}
