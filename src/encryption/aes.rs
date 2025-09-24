use aes_gcm_siv::{
    aead::{Aead, KeyInit},
    Aes256GcmSiv, Error, Key, Nonce,
};
use rand::{rngs::OsRng, RngCore};
use std::{
    io::{self, Read, Result, Write},
    usize,
};

//use std::error::Error;

pub struct EncryptWriter<W: Write> {
    inner: W,
    cipher: Aes256GcmSiv,
    salt: [u8; 8],
    counter: u32,
}

impl<W: Write> EncryptWriter<W> {
    pub fn new(mut inner: W, key_bytes: &[u8; 32]) -> io::Result<Self> {
        let mut salt = [0u8; 8];
        OsRng.fill_bytes(&mut salt);

        inner.write_all(&salt)?;

        let key = Key::<Aes256GcmSiv>::from_slice(key_bytes);
        let cipher = Aes256GcmSiv::new(key);

        Ok(Self {
            inner,
            cipher,
            salt,
            counter: 0u32,
        })
    }

    fn derive_nonce(&self) -> Nonce {
        let mut nonce_bytes = [0u8, 12];
        nonce_bytes[..8].copy_from_slice(&self.salt);
        nonce_bytes[8..].copy_from_slice(&self.counter.to_be_bytes());
        Nonce::from_slice(&nonce_bytes).clone()
    }
}

impl<W: Write> Write for EncryptWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let nonce = self.derive_nonce();

        let ciphertext = self
            .cipher
            .encrypt(&nonce, buf)
            .map_err(|_| io::Error::new(io::ErrorKind::Other, "Encryption Failed"))?;

        let len = ciphertext.len() as u32;
        self.inner.write_all(&len.to_be_bytes())?;
        self.inner.write_all(&ciphertext)?;
        self.counter += 1;

        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

pub struct DecryptReader<R: Read> {
    inner: R,
    cipher: Aes256GcmSiv,
    salt: [u8; 8],
    counter: u32,
    plaintext_buf: Vec<u8>,
    position: usize,
    eof: bool,
}

impl<R: Read> DecryptReader<R> {
    pub fn new(mut inner: R, key_bytes: &[u8; 32]) -> io::Result<Self> {
        let mut salt = [0u8; 8];
        inner.read_exact(&mut salt);

        let key = Key::<Aes256GcmSiv>::from_slice(key_bytes);
        let cipher = Aes256GcmSiv::new(key);

        Ok(Self {
            inner,
            cipher,
            salt,
            counter: 0u32,
            plaintext_buf: Vec::new(),
            position: 0,
            eof: false,
        })
    }

    fn fill_next_chunk(&mut self) -> io::Result<()> {
        let mut len_buf = [0u8; 4];
        match self.inner.read_exact(&mut len_buf) {
            Ok(()) => {
                let chunk_len = u32::from_be_bytes(len_buf) as usize;
                let mut ciphertext = vec![0u8; chunk_len];
                self.inner.read_exact(&mut ciphertext)?;

                let mut nonce_bytes = [0u8; 12];
                nonce_bytes[..8].copy_from_slice(&self.salt);
                nonce_bytes[8..].copy_from_slice(&self.counter.to_be_bytes());
                let nonce = Nonce::from_slice(&nonce_bytes);

                let plaintext = self
                    .cipher
                    .decrypt(nonce, ciphertext.as_ref())
                    .map_err(|_| io::Error::new(io::ErrorKind::Other, "Decryption Failed"))?;

                self.counter += 1;
                self.plaintext_buf = plaintext;
                self.position = 0;
                Ok(())
            }
            Err(ref e) if e.kind() == io::ErrorKind::UnexpectedEof => {
                self.eof = true;
                Ok(())
            }
            Err(e) => Err(e),
        }
    }
}

impl<R: Read> Read for DecryptReader<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<(usize)> {
        if self.position >= self.plaintext_buf.len() {
            if self.eof {
                return Ok(0);
            }
            self.fill_next_chunk()?;
            if self.eof {
                return Ok(0);
            }
        }

        let remaining = &self.plaintext_buf[self.position..];
        let n = remaining.len().min(out.len());
        out[..n].copy_from_slice(&remaining[..n]);
        self.position += n;
        Ok(n)
    }
}

pub fn encrypt<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
    key_bytes: &[u8; 32],
    buffer_size: usize,
) -> Result<()> {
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

        let ciphertext = cipher
            .encrypt(nonce, &buffer[..bytes_read])
            .expect("encryption failed!");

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

        let plaintext = cipher.decrypt(nonce, &*buffer).expect("decryption failed!");

        writer.write_all(&plaintext)?;
        counter += 1;
    }

    Ok(())
}
