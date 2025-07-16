pub mod file_screener;
pub mod metadata_handler;

use std::path::PathBuf;
use std::io::{self, Read, Write};
use std::fs::{File};

pub fn read_first_n_bytes(path: &PathBuf, n: usize) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let mut buffer = vec![0; n];
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read); // In case the file is smaller than n bytes
    Ok(buffer)
}