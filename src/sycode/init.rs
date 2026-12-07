use ropey::Rope;
use std::io::{self};
use std::{fs, io::BufReader};

use crate::app::App;
use crate::sycode::cursor::cursor_struct::Cursor;
use crate::sycode::events::keymaps::modal::ModeType;
use crate::sycode::panes::layout::Panes;
use crate::sycode::softwrap::word_wrap::Softwrap;
use crate::sycode::unicode::icu_engines::IcuEngines;

#[derive(Default)]
#[allow(dead_code)]
pub struct Editor {
  pub scroll_offset: usize,
  pub rope: Rope,
  pub cursor: Cursor,
  pub mode: ModeType,
  pub softwrap: Softwrap,
  pub panes: Panes,
  pub icu: IcuEngines,
  // height of viewport pane
  pub viewport_height: usize,
  // width of viewport pane
  pub viewport_width: usize,
  pub last_frame_size: (usize, usize),
}

#[allow(dead_code)]
impl Editor {
  pub fn new() -> io::Result<Editor> {
    let reader = BufReader::new(fs::File::open(App::string_to_path(
      "~/proj/celov/src/bin/txt.txt",
    )?)?);
    Ok(Self {
      scroll_offset: 0,
      rope: Rope::from_reader(reader)?,
      cursor: Cursor::default(),
      mode: ModeType::Normal,
      viewport_height: 0,
      viewport_width: 0,
      softwrap: Softwrap::default(),
      icu: IcuEngines::new(),
      last_frame_size: (0, 0),
      panes: Panes::default(),
    })
  }
}
