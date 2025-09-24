use bincode;
use serde::{Deserialize, Serialize};
use std::fs::{File, Metadata};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use crate::encryption::KeyType;

const HEADER_LEN: usize = 26;

#[derive(Serialize, Deserialize, Debug, Eq, PartialEq, bincode::Encode, bincode::Decode)]
#[repr(C)]
pub struct FileHeader {
    pub magic: [u8; 4],
    pub encrypted: bool,
    pub is_archive: bool,
    pub kdf: bool,
    pub compression_type: u8,
    pub salt: [u8; 16],
    pub file_name_len: u16,
}

impl FileHeader {
    pub fn to_bytes(&self) -> Result<Vec<u8>, bincode::error::EncodeError> {
        bincode::encode_to_vec(self, bincode::config::standard())
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), bincode::error::DecodeError> {
        bincode::decode_from_slice(bytes, bincode::config::standard())
    }
}

impl Default for FileHeader {
    fn default() -> Self {
        let magic: u32 = 0xDEADBEEF;

        FileHeader {
            magic: magic.to_be_bytes(),
            encrypted: false,
            is_archive: false,
            kdf: false,
            compression_type: 0,
            salt: [0u8; 16],
            file_name_len: 0,
        }
    }
}

pub fn write_header<W: Write>(
    writer: &mut W,
    header: &FileHeader,
    file_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let bytes = FileHeader::to_bytes(header)?;
    writer.write_all(&bytes)?;

    writer.write_all(file_name.as_bytes())?;

    Ok(())
}

pub fn read_header<R: Read>(
    reader: &mut R,
) -> Result<(FileHeader, String), Box<dyn std::error::Error>> {
    let mut header_buf = [0u8; HEADER_LEN];
    reader.read_exact(&mut header_buf)?;
    let (header, _len) = FileHeader::from_bytes(&header_buf)?;

    let mut file_name_buf = vec![0u8; header.file_name_len as usize];
    reader.read_exact(&mut file_name_buf)?;

    let file_name = String::from_utf8(file_name_buf)?;

    Ok((header, file_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serializers() {
        let header = FileHeader::default();
        let test_header = FileHeader::default();

        let bytes = header.to_bytes().unwrap();
        let decoded = FileHeader::from_bytes(&bytes).unwrap();

        assert_eq!(test_header, decoded.0);
    }
}
