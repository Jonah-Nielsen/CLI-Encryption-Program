
use std::fs;
use std::error::Error;
use aes_gcm::{Aes256Gcm, Key, Nonce};
use aes_gcm::aead::{Aead, KeyInit};
use argon2::{Argon2, Params};
use argon2::password_hash::{PasswordHasher, Salt};
use crate::args::Args;
use crate::key_der;
use thiserror::Error;
use aes_gcm;

pub fn decrypt_file(args: &Args) -> Result<(), Box<dyn Error>> {
  // read file, split salt/nonce/ciphertext, derive key, decrypt, write
  let data = fs::read(&args.input)?;

    if data.len() < 28 {
        return Err("File too short".into());
    }

    // Split parts
    let salt: [u8; 16] = data[0..16].try_into()?;
    let nonce = Nonce::from_slice(&data[16..28]);
    let ciphertext = &data[28..];

    // Derive key
    let key_bytes = key_der::generate_key(args.password.as_bytes(), &salt);
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);

    // Decrypt
    let plaintext = cipher.decrypt(nonce, ciphertext)
        .map_err(|e| format!("Decryption failed: {e}"))?;

    fs::write(&args.output, plaintext)?;

    Ok(())
}