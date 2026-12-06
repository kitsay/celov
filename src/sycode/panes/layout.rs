// This file exists to hold the functions that will split the terminal UI into multiple areas.
// The split areas will then be passed to terminal.draw
//
// Idea is :
// 1. Divide the terminal areas.
// 2. Draw things on the specific areas.
//

use ratatui::{
  Frame,
  layout::{Constraint, Layout, Rect},
};

/// Each field is a pane of the editor and contains the `height`, `width` and the [`Rect`] (drawable area).
#[derive(Default)]
pub struct Panes {
  pub number_line: Pane,
  pub viewport: Pane,
  pub status_bar: Pane,
  pub tabline: Pane,
}

/// A drawable area of the text editor.
/// Each pane serves a purpose. For example, `number_line` pane would display the line numbering.
#[derive(Default)]
pub struct Pane {
  pane: Rect,
  width: usize,
  height: usize,
}

impl Panes {
  /// Divide the whole terminal area into the following panes:
  ///
  /// Note: You can access them directly through through `editor.panes`.
  ///
  /// 1. Tabline
  /// 2. Status bar
  /// 3. Number Line
  /// 4. Viewport
  ///
  pub fn divide(&mut self, frame: &mut Frame, num_line_width: usize) {
    // In Ratatuti vertical constraint means the constraint that are stacked one above another.
    //
    // So, Layout::vertical() divides the screen using a line horizontal to the base of buffer.
    //
    // Example of how Layout::vertical() affects the terminal screen:
    // _________________________
    // |                       |
    // |                       |
    // |                       |
    // |                       |
    // |———————————————————————|
    // |                       |
    // |                       |
    // |                       |
    // _________________________
    //
    // Layout::horizontal() divides the screen using a verticle line prependicular to the base of buffer.
    //
    // Example of how Layout::horizontal() affects the terminal screen:
    //
    // __________________________
    // \           |            \
    // \           |            \
    // \           |            \
    // \           |            \
    // \           |            \
    // \           |            \
    // \           |            \
    // \           |            \
    // \           |            \
    // __________________________

    // Constraint::Length(1) means take exactly 1 row
    // Constraint::Min(0) means take up what is left
    //
    let [tabline, body, status_bar] = Layout::vertical([
      Constraint::Length(1),
      Constraint::Min(0),
      Constraint::Length(1),
    ])
    .areas(frame.area());

    let [number_line, viewport] = Layout::horizontal([
      Constraint::Length(num_line_width as u16),
      Constraint::Min(0),
    ])
    .areas(body);

    self.number_line = Pane {
      pane: number_line,
      height: number_line.height as usize,
      width: number_line.width as usize,
    };

    self.viewport = Pane {
      pane: viewport,
      height: viewport.height as usize,
      width: viewport.width as usize,
    };

    self.tabline = Pane {
      pane: tabline,
      height: tabline.height as usize,
      width: tabline.width as usize,
    };

    self.status_bar = Pane {
      pane: status_bar,
      height: status_bar.height as usize,
      width: status_bar.width as usize,
    };
  }
}
