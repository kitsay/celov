use std::fmt::Debug;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{
  error::Error,
  fs::{File, OpenOptions},
};

use crate::celov::Celov;

impl Celov {
  fn create_log_file() -> std::result::Result<File, Box<dyn Error>> {
    let file = OpenOptions::new()
      .create(true)
      .append(true)
      .open(Celov::expand_path("~/proj/celov/src/logs/l1.txt")?)?;
    Ok(file)
  }

  // This was AI generated to skip Chrono.
  fn timestamp() -> String {
    const IST_OFFSET: u64 = 5 * 3600 + 30 * 60; // 19800 seconds

    let secs = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .unwrap()
      .as_secs()
      + IST_OFFSET;

    format!(
      "{:02}:{:02}:{:02}",
      (secs / 3600) % 24,
      (secs / 60) % 60,
      secs % 60
    )
  }

  pub fn write_to_log(v: impl Debug) -> std::result::Result<(), Box<dyn Error>> {
    let mut f = Self::create_log_file()?;
    let _ = writeln!(f, "time({}) {:?}", Self::timestamp(), v);
    Ok(())
  }
}
