use super::{copy_with_buffer, create_streams, CompressionOperation};

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

use liblzma::read::XzDecoder;
use liblzma::write::XzEncoder;

pub fn xz_operation(
    input_file_path: PathBuf,
    output_file_path: PathBuf,
    operation: CompressionOperation,
) {
    if let Ok((mut reader, mut writer)) = create_streams(&input_file_path, &output_file_path) {
        match operation {
            CompressionOperation::Compress => {
                let mut encoder = XzEncoder::new(writer, 6);

                copy_with_buffer(&mut reader, &mut encoder);

                match encoder.finish() {
                    Ok(_) => {
                        println!(
                            "Successful Compression\nType: XZ\nInput File: {}\nOutput File: {}\n",
                            &input_file_path.display(),
                            &output_file_path.display()
                        );
                    }
                    Err(e) => {
                        println!(
                            "Unable to complete compression.\nOutput File Path: {}\nError: {}",
                            &output_file_path.display(),
                            e
                        );
                    }
                }
            }
            CompressionOperation::Decompress => {
                let mut decoder = XzDecoder::new(reader);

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
    } else {
        println!("Error creating file streams.");
    }
}
