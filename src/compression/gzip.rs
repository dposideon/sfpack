#![allow(unused)]

use super::{copy_with_buffer, create_streams, CompressionOperation};

use flate2::bufread::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

pub fn gzip_operation(
    input_file_path: PathBuf,
    output_file_path: PathBuf,
    operation: CompressionOperation,
) {
    if let Ok((mut reader, mut writer)) = create_streams(&input_file_path, &output_file_path) {
        match operation {
            CompressionOperation::Compress => {
                let mut encoder = GzEncoder::new(writer, Compression::default());

                copy_with_buffer(&mut reader, &mut encoder);

                match encoder.finish() {
                    Ok(_) => {
                        println!(
                            "Successful Compression\nType: GZIP\nInput File: {}\nOutput File: {}\n",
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
                let mut decoder = GzDecoder::new(reader);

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

pub fn gzip_autodetect_original_filename(file_path: PathBuf) -> io::Result<Option<String>> {
    let file = File::open(file_path)?;
    let mut reader = BufReader::new(file);

    let mut header = [0u8; 10];
    reader.read_exact(&mut header)?;

    if header[0] != 0x1F || header[1] != 0x8B {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Malformed GZIP authentication",
        ));
    }

    let compression_method = header[2];
    if compression_method != 8 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Unsupported Compression for auto-detect",
        ));
    }

    let flags = header[3];

    let mut fname: Option<String> = None;

    if flags & 0x08 != 0 {
        let mut name_bytes: Vec<u8> = Vec::new();
        let mut buf = [0u8; 1];

        loop {
            if reader.read_exact(&mut buf).is_err() {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "Unexpected file name truncation.",
                ));
            }
            if buf[0] == 0 {
                break;
            }
            name_bytes.push(buf[0]);
        }

        fname = Some(String::from_utf8_lossy(&name_bytes).to_string());
    }

    Ok(fname)
}
