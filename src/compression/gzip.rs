#![allow(unused)]

use super::{Operation, copy_with_buffer, create_streams};

use std::path::PathBuf;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use flate2::bufread::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;

pub fn gzip_operation(input_file_path: PathBuf, output_file_path: PathBuf, operation: Operation) {
    
    if let Ok((mut reader, mut writer)) = create_streams(&input_file_path, &output_file_path) {

        match operation {
            Operation::Compress => {
                let mut encoder = GzEncoder::new(writer, Compression::default());

                copy_with_buffer(&mut reader, &mut encoder);

                match encoder.finish() {
                    Ok(_) => {
                        println!("Successful Compression\nType: GZIP\nInput File: {}\nOutput File: {}\n", 
                            &input_file_path.display(), 
                            &output_file_path.display()
                        );
                    },
                    Err(e) => {
                        println!("Unable to complete compression.\nOutput File Path: {}\nError: {}", 
                            &output_file_path.display(), 
                            e
                        );
                    }
                }
            },
            Operation::Decompress => {
                let mut decoder = GzDecoder::new(reader);

                copy_with_buffer(&mut decoder, &mut writer);

                writer.flush().unwrap_or_else(|e| {
                    println!("Failed to flush output file buffer for: {}\nError: {}", 
                        &output_file_path.display(), 
                        e);
                });

                println!("Successful Decompression.\nInput File: {}\nOutput File: {}",
                    &input_file_path.display(),
                    &output_file_path.display()
                );
            },
            _ => {}
        }
    } else {
        println!("Error creating file streams.");
    }
}
