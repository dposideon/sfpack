#[allow(unused)]
use super::*;
use crate::compression;
use crate::encryption;
use crate::file_handling::file_screener::Instructions;

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;

fn build_read_pipeline(input: Vec<Instructions>, input_path: PathBuf) -> Box<dyn Read> {
    let input_file = File::open(input_path).expect("Unable to open input file");
    let mut pipeline = Box::new(BufReader::new(input_file));

    for command in input {
        match command {
            Instructions::Tar => {}
            Instructions::Bzip => {}
            Instructions::Gzip => {}
            Instructions::Xz => {}
            Instructions::Lz4 => {}
            Instructions::Aes256 => {}
        }
    }

    pipeline
}
