// The data concerned to where cursor stands.
#[allow(dead_code)]
#[derive(Default, Clone, Copy)]
pub struct CursorLineData {
  pub rope_line_no: usize,
  pub max_width: usize,
  pub slice_idx: usize,
}
