#[allow(unused)]
use super::*;
use crate::compression::*;
use crate::encryption::*;
use crate::file_handling::file_screener::Instructions;

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;

use ::bzip2::read::MultiBzDecoder;
use flate2::read::GzDecoder;
use liblzma::read::XzDecoder;
use lz4_flex::frame::FrameDecoder;

fn build_read_pipeline(input: Vec<Instructions>, input_path: PathBuf) -> Box<dyn Read> {
    let input_file = File::open(input_path).expect("Unable to open input file");
    let mut pipeline: Box<dyn Read> = Box::new(BufReader::new(input_file));

    for (counter, command) in input.into_iter().enumerate() {
        pipeline = match command {
            Instructions::Tar => {
                todo!()
            }
            Instructions::Bzip => Box::new(MultiBzDecoder::new(pipeline)),
            Instructions::Gzip => Box::new(GzDecoder::new(pipeline)),
            Instructions::Xz => Box::new(XzDecoder::new(pipeline)),
            Instructions::Lz4 => Box::new(FrameDecoder::new(pipeline)),
            Instructions::Aes256 => {
                if counter != 0 {
                    panic!("AutoUnroll is not avaliable when encryption is compressed");
                }
            }
        };
    }

    pipeline
}
