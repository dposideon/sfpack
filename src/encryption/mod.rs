pub mod aes;
pub mod keygen;

use bincode::{Decode, Encode};
use serde::{Deserialize, Serialize};

pub const NONCE_SIZE: usize = 12;

#[derive(Debug, Serialize, Deserialize, Encode, Decode)]
pub enum KeyType {
    Raw,
    Sha,
    Kdf,
}

pub fn encrypt_file() {
    todo!();
}
