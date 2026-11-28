use ropey::Rope;
use std::io::{self, Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::{fs, io::BufReader};

use crate::celov::Celov;
use crate::sycode::cursor::cursor_struct::Cursor;
use crate::sycode::keymaps::modal::ModeType;
use crate::sycode::softwrap::word_wrap::Softwrap;
use crate::sycode::splits::Splits;
use crate::sycode::unicode::icu_engines::IcuEngines;

#[derive(Default)]
#[allow(dead_code)]
pub struct Editor {
  pub scroll_offset: usize,
  pub rope: Rope,
  pub cursor: Cursor,
  pub mode: ModeType,
  pub splits: Splits,
  pub softwrap: Softwrap,
  pub icu: IcuEngines,
  pub viewport_height: usize,
  pub viewport_width: usize,
}

#[allow(dead_code)]
impl Editor {

  pub fn new() -> io::Result<Editor> {
    let reader = BufReader::new(fs::File::open(Celov::string_to_path(
      "~/proj/celov/src/bin/txt.txt",
    )?)?);
    Ok(Self {
      scroll_offset: 0,
      rope: Rope::from_reader(reader)?,
      cursor: Cursor::default(),
      mode: ModeType::Normal,
      splits: Splits::default(),
      viewport_height: 0,
      viewport_width: 0,
      softwrap: Softwrap::default(),
      icu: IcuEngines::new(),
    })
  }
}
