pub mod aes;
pub mod keygen;
pub mod rsa;

use crate::file_handling::{self, metadata_handler::FileMetadata};

pub const NONCE_SIZE: usize = 12;

pub struct EncryptedFileHandler {
    pub nonce: [u8; NONCE_SIZE],
    pub metadata: FileMetadata

}

pub fn encrypt_file() {
    todo!();
}