pub mod bzip2;
pub mod gzip;
pub mod lz4;
pub mod tar;
pub mod xz;

use std::{
    error::Error,
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
};

const BUFFER_SIZE: usize = 64 * 1024;

#[derive(Debug)]
pub enum CompressionOperation {
    Compress,
    Decompress,
    Archive,
    Unarchive,
}

/// Transfers data between read and write buffers.
///
/// # Arguments:
///
/// * 'reader' - Any struct that implements the Read trait.
/// * 'writer' - Any struct that implements the Write trait.
///
/// # Returns:
///
/// A success or failure message to stdout.
fn copy_with_buffer<R: Read, W: Write>(reader: &mut R, writer: &mut W) {
    let mut buffer = vec![0u8; BUFFER_SIZE];
    let mut bytes_written = 0u64;

    loop {
        match reader.read(&mut buffer) {
            Ok(bytes_read) => {
                if bytes_read == 0 {
                    break;
                }

                match writer.write_all(&buffer[..bytes_read]) {
                    Ok(_) => {
                        bytes_written += bytes_read as u64;
                    }
                    Err(e) => {
                        println!("Error writing bytes from buffer.\nError in writer.write_all in copy_with_buffer.\nError: {}", e);
                    }
                }

                writer.flush();
            }
            Err(e) => {
                println!("Error copying bytes from input buffer.\nError in reader.read in copy_with_buffer.\nError: {}", e);
                return;
            }
        }
    }

    println!("Successfully wrote {} bytes.", bytes_written);
}

pub fn create_streams(
    input_file_path: &PathBuf,
    output_file_path: &PathBuf,
) -> Result<(BufReader<File>, BufWriter<File>), std::io::Error> {
    let mut reader: BufReader<File>;
    let mut writer: BufWriter<File>;

    match File::open(input_file_path) {
        Ok(input) => {
            reader = BufReader::with_capacity(BUFFER_SIZE, input);
        }
        Err(e) => {
            return Err(e);
        }
    }

    match File::create(output_file_path) {
        Ok(output) => {
            writer = BufWriter::with_capacity(BUFFER_SIZE, output);
        }
        Err(e) => return Err(e),
    }

    Ok((reader, writer))
}
