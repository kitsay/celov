pub mod misc;

use crate::{
  fgit::{Git, watcher::WatchSignals},
  sycode::init::Editor,
};
use std::sync::Arc;

/// A combined developer environment
#[allow(dead_code)]
pub struct App {
  pub editor: Editor,
  pub fgit: Git,
  pub watcher_signal: Arc<WatchSignals>,
}

impl App {
  pub fn new() -> Result<App, Box<dyn std::error::Error>> {
    Ok(App {
      editor: Editor::new()?,
      fgit: Git::new("~/proj/celov/")?,
      watcher_signal: WatchSignals::spawn()?,
    })
  }
}
