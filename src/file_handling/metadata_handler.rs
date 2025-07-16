
use serde::{Deserialize, Serialize};
use std::fs::{File, Metadata};
use std::io::{Read, Write, BufReader, BufWriter};
use std::path::{Path, PathBuf};
use bincode;

#[derive(Serialize, Deserialize, Debug, bincode::Encode, bincode::Decode)]
pub struct FileMetadata {
    pub original_filename: String,
    pub file_size: u64,
    pub modified_time: u64,
    pub permissions: u32,
}

impl FileMetadata {
    pub fn from_file<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {

        let path = path.as_ref();
        let metadata = std::fs::metadata(path)?;

        Ok(
            FileMetadata {
                original_filename: path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                file_size: metadata.len(),
                modified_time: metadata
                    .modified()?
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs(),
                permissions: get_permissions(&metadata)
            }
        )
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, bincode::error::EncodeError> {
        bincode::encode_to_vec(self, bincode::config::standard())
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), bincode::error::DecodeError> {
        bincode::decode_from_slice(bytes, bincode::config::standard())
    }
}

#[cfg(unix)]
fn get_permissions(metadata: &Metadata) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode()
}

#[cfg(not(unix))]
fn get_permissions(metadata: &Metadata) -> u32 {
    0
}
