use argon2::Argon2;
use hex;
use rand::rngs::OsRng;
use rand::RngCore;

pub fn generate_raw_symmetric_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    let key_hex = hex::encode(key);
    println!("Key: {}", key_hex);
    key
}

pub fn generate_symmetric_key_from_kdf(password: String, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];

    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .expect("Error generating cryptographic key from password hash.");

    key
}

pub fn generate_salt() -> [u8; 16] {
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);
    let salt_hex = hex::encode(salt);
    salt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_symmetric_key_from_kdf_determininstic() {
        let password = "test".to_string();
        let salt = generate_salt();

        let key1 = generate_symmetric_key_from_kdf(password.clone(), &salt);
        let key2 = generate_symmetric_key_from_kdf(password, &salt);

        assert_eq!(key1, key2, "Password Hashing is not deterministic.")
    }
}
