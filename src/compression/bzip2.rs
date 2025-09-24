#![allow(unused)]

use super::{copy_with_buffer, create_streams, CompressionOperation};

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use bzip2::read::MultiBzDecoder;
use bzip2::write::BzEncoder;
use bzip2::Compression;

// File Extension .bz2

pub fn bzip_operation(
    input_file_path: PathBuf,
    output_file_path: PathBuf,
    operation: CompressionOperation,
) {
    if let Ok((mut reader, mut writer)) = create_streams(&input_file_path, &output_file_path) {
        match operation {
            CompressionOperation::Compress => {
                let mut encoder = BzEncoder::new(&mut writer, Compression::best());

                copy_with_buffer(&mut reader, &mut encoder);

                match encoder.finish() {
                    Ok(_) => {
                        println!(
                            "Successful Compression.\nType: BZIP2\nInput File: {}\nOutput File: {}",
                            &input_file_path.display(),
                            &output_file_path.display()
                        );
                    }
                    Err(e) => {
                        println!(
                            "Error Compressing:\nInput File: {}\nOutput File: {}\nError: {}",
                            &input_file_path.display(),
                            &output_file_path.display(),
                            e
                        );
                    }
                }
            }
            CompressionOperation::Decompress => {
                let mut decoder = MultiBzDecoder::new(&mut reader);

                copy_with_buffer(&mut decoder, &mut writer);

                writer.flush().unwrap_or_else(|e| {
                    println!(
                        "Failed to flush output file buffer for: {}\nError: {}",
                        &output_file_path.display(),
                        e
                    );
                });

                println!(
                    "Successful Decompression.\nInput File: {}\nOutput File: {}",
                    &input_file_path.display(),
                    &output_file_path.display()
                );
            }
            _ => {}
        }
    }
}
