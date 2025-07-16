use aes_gcm_siv::{aead::{Aead, KeyInit}, Aes256GcmSiv, Nonce, Key, Error};
use rand::{RngCore, rngs::OsRng};
use std::io::{Read, Write, Result};

//use std::error::Error;

pub fn encrypt<R: Read, W: Write>(mut reader: R, mut writer: W, key_bytes: &[u8; 32], buffer_size: usize) -> Result<()> {
    let mut salt = [0u8; 8];
    OsRng.fill_bytes(&mut salt);
    writer.write_all(&salt)?;

    let mut buffer = vec![0u8; buffer_size];
    let mut counter = 0u32;

    let key = Key::<Aes256GcmSiv>::from_slice(key_bytes);
    let cipher = Aes256GcmSiv::new(key);

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }

        let mut nonce_bytes = [0u8; 12];
        nonce_bytes[..8].copy_from_slice(&salt);
        nonce_bytes[8..].copy_from_slice(&counter.to_be_bytes());
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher.encrypt(nonce, &buffer[..bytes_read]).expect("encryption failed!");

        let chunk_len = ciphertext.len() as u32;
        writer.write_all(&chunk_len.to_be_bytes())?;
        writer.write_all(&ciphertext)?;
        counter += 1;

        writer.flush();
    }

    Ok(())
}

pub fn decrypt<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
    key_bytes: &[u8; 32],
) -> Result<()> {
    let mut salt = [0u8; 8];
    reader.read_exact(&mut salt)?;

    let key = Key::<Aes256GcmSiv>::from_slice(key_bytes);
    let cipher = Aes256GcmSiv::new(key);

    let mut counter = 0u32;

    loop {
        let mut len_buf = [0u8; 4];
        if reader.read_exact(&mut len_buf).is_err() {
            break; // EOF
        }
        let chunk_len = u32::from_be_bytes(len_buf) as usize;
        let mut buffer = vec![0u8; chunk_len];
        reader.read_exact(&mut buffer)?;

        let mut nonce_bytes = [0u8; 12];
        nonce_bytes[..8].copy_from_slice(&salt);
        nonce_bytes[8..].copy_from_slice(&counter.to_be_bytes());
        let nonce = Nonce::from_slice(&nonce_bytes);

        let plaintext = cipher
            .decrypt(nonce, &*buffer)
            .expect("decryption failed!");

        writer.write_all(&plaintext)?;
        counter += 1;
    }

    Ok(())
}