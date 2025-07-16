#![allow(unused)]

mod networking;
mod encryption;
mod compression;
mod file_handling;

use std::path::PathBuf;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::str::FromStr;

use argon2::password_hash::Output;
use compression::Operation;
use encryption::keygen::{generate_raw_symmetric_key, generate_salt};
use infer::get_from_path;

//use hex;

fn main() {
    let input = std::path::PathBuf::from_str("/Users/zachariahdjaballah/Desktop/boots.bin").expect(":(");
    //let output2 = std::path::PathBuf::from_str("/Users/zachariahdjaballah/Desktop/shrek.bin").expect(":(");
    let output = std::path::PathBuf::from_str("/Users/zachariahdjaballah/Desktop/boots2.jpg").expect("ugh");

    //let operation = compression::Operation::Decompress;

    //let output2 = std::path::PathBuf::from_str("/Users/zachariahdjaballah/Desktop/shrek.xz").expect("ugh");

    let (reader, writer) = compression::create_streams(&input, &output).expect("why I made this?");

    //let key = generate_raw_symmetric_key();

    //encryption::aes::encrypt(reader, writer, &key, 1024 * 64);
 
    let mut key_bytes: [u8; 32] = [0u8; 32];

    let data = String::from("79ece439df881fcca154571510572ba0f74f1dc65d250e5e49af2f944007665a");

    hex::decode_to_slice(data, &mut key_bytes).expect("didnt decode bytes");

    encryption::aes::decrypt(reader, writer, &key_bytes);
    //compression::xz::xz_operation(output, input, operation);



}
