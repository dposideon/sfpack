use rand::RngCore;
use rand::rngs::OsRng;
use hex;

pub fn generate_raw_symmetric_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    let key_hex = hex::encode(key);
    println!("Key: {}", key_hex);
    key
}

pub fn generate_symmetric_key_from_kdf(password: String, salt: String) -> [u8; 32] {
    todo!()
}

pub fn generate_symmetric_key_from_sha(password: String) -> [u8; 32] {
    todo!()
}

pub fn generate_salt() -> [u8; 16] {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    let salt_hex = hex::encode(salt);
    println!("Salt: {}", salt_hex);
    salt
}