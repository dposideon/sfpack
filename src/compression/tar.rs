#![allow(unused)]

use crate::file_handling;

use super::{copy_with_buffer, create_streams, CompressionOperation, BUFFER_SIZE};

use std::error::Error;
use std::fmt::Display;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use tar::Archive;
use tar::Builder;

use walkdir::WalkDir;

const CLEAR: &str = "\x1B[2J\x1B[1;1H";

pub fn tar_operation(
    input_file_path: PathBuf,
    output_file_path: PathBuf,
    operation: CompressionOperation,
) {
    match operation {
        CompressionOperation::Archive => {
            create_tarball(input_file_path, output_file_path);
        }
        CompressionOperation::Unarchive => {
            unpack_tarball(input_file_path, output_file_path);
        }
        _ => {}
    }
}

fn create_tarball(input_file_path: PathBuf, output_file_path: PathBuf) {
    let mut writer: BufWriter<File>;

    match File::create(output_file_path) {
        Ok(output) => {
            writer = BufWriter::with_capacity(BUFFER_SIZE, output);
        }
        Err(e) => return,
    }

    let mut tar_builder = Builder::new(&mut writer);

    let cannon: PathBuf;

    match std::fs::canonicalize(&input_file_path) {
        Ok(path) => {
            cannon = path;
            println!("Cannon: {}", &cannon.display());
        }
        Err(e) => {
            println!(
                "Error getting canonical file path for: {}\nError: {}",
                &input_file_path.display(),
                e
            );
            return;
        }
    }

    let total_entries = WalkDir::new(&cannon)
        .into_iter()
        .filter_map(|e| e.ok())
        .count();

    let mut processed_entries = 0;

    for entry in WalkDir::new(&cannon) {
        match entry {
            Ok(entry) => {
                let path = entry.path();

                match path.strip_prefix(&cannon) {
                    Ok(rel_path) => {
                        if entry.file_type().is_dir() {
                            match tar_builder.append_dir(rel_path, path) {
                                Ok(_) => {
                                    println!(
                                        "Added {} to the tarball.\nDIRECTORY",
                                        &rel_path.display()
                                    );
                                }
                                Err(e) => {
                                    println!("Failed to bundle a member into the tarball.\nMember's relative path: {},\n Error: {}",
                                    &rel_path.display(),
                                    e
                                );
                                }
                            }
                        } else if entry.file_type().is_file() {
                            match tar_builder.append_path_with_name(path, rel_path) {
                                Ok(_) => {
                                    println!("Added {} to the tarball.\nFILE", &rel_path.display());
                                }
                                Err(e) => {
                                    println!("Failed to bundle a member into the tarball.\nMember's relative path: {},\n Error: {}",
                                        &rel_path.display(),
                                        e
                                );
                                }
                            }
                        }
                    }
                    Err(e) => {
                        println!(
                            "Failed to acquire relative path for {}\nError: {}",
                            &path.display(),
                            e
                        );
                    }
                }
            }
            Err(e) => {
                println!(
                    "Error getting entry in: {}\nError: {}",
                    &cannon.display(),
                    e
                );
            }
        }

        processed_entries += 1;
        let ratio = (processed_entries as f64 / total_entries as f64) * 100.0;

        print!(
            "\rArchiving: {}/{} entries ({:.2}%)\n",
            processed_entries, total_entries, ratio
        );

        io::stdout().flush();
    }

    match tar_builder.finish() {
        Ok(_) => {
            println!("Successfully created tarball.");
        }
        Err(e) => {
            println!("Failed to create tarball.");
        }
    }
}

fn unpack_tarball(input_file_path: PathBuf, output_file_path: PathBuf) {
    let mut archive = Archive::new(std::fs::File::open(&input_file_path).expect(":("));

    match std::fs::create_dir(&output_file_path) {
        Ok(_) => {
            println!("Created output dir")
        }
        Err(e) => {
            println!("Failed to create ouytput dir\nError: {}", e);
            return;
        }
    }

    match archive.entries() {
        Ok(entries) => {
            for entry in entries {
                match entry {
                    Ok(mut item) => {
                        match item.unpack_in(&output_file_path) {
                            Ok(_) => println!("  ✓ Success"),
                            Err(e) => {
                                println!("  ✗ Failed: {}", e);
                                println!("Error kind: {:?}", e.kind());

                                // Print the error chain
                                let mut source = e.source();
                                while let Some(err) = source {
                                    println!("Caused by: {}", err);
                                    source = err.source();
                                }
                            }
                        }
                    }
                    Err(e) => {
                        println!("Error: {}", e);
                    }
                }
            }
        }
        Err(e) => {
            println!("Error: {}", e);
        }
    }
}
