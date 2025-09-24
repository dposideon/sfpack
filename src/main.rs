#![allow(unused)]

mod compression;
mod encryption;
mod file_handling;

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;
use std::str::FromStr;

use argon2::password_hash::Output;
use compression::gzip::gzip_autodetect_original_filename;
use compression::CompressionOperation;
use encryption::keygen::{generate_raw_symmetric_key, generate_salt};
use file_handling::file_screener::{CompressionType, COMPRESSED_FILE_TYPE};
use infer::get_from_path;

use clap::{command, Parser, Subcommand, ValueEnum};
use phf::phf_map;
use rpassword;

#[derive(Parser)]
#[command(name = "archive-tool")]
#[command(about = "CLI tool for encryption, compression, and tarballs.")]
#[command(version = "0.1")]
struct Cli {
    /// Input File or Directory.
    #[arg(required = true)]
    input: PathBuf,

    /// Output file path.
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Operations to perform.
    /// Operations will performed in the order they are input.
    #[arg(short = 'O', long = "operation", required = true)]
    operations: Vec<Operation>,

    /// Compression Algorithm.
    #[arg(short = 'c', long, default_value = "gzip")]
    compression: CompressionType,
}

#[derive(Clone, ValueEnum)]
enum Operation {
    /// Create a Tarball from an input directory.
    Archive,
    /// Extract a Tarball.
    Extract,
    /// Compress a file.
    Compress,
    /// Decompress a file.
    Decompress,
    /// Encrypt a file, currently only supports AES-256-GCM-SIV.
    /// You will be prompted for a password.
    Encrypt,
    /// Decrypt a file.
    /// You will be prompted for a password
    Decrypt,
    /// Automatically perform operations based on input.
    Auto,
}

fn main() {
    let cli = Cli::parse();
    //let password = rpassword::prompt_password("Enter Password: ").unwrap();
    //let re_enter_password = rpassword::prompt_password("Confirm Password: ").unwrap();
    //if password == re_enter_password {
    //    println!("Password accepted");
    //} else {
    //    println!("Password denied");
    //}
    //
}
