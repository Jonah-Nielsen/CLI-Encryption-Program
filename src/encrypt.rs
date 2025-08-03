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

#[derive(Error, Debug)]
pub enum EncryptError {
    #[error("I/O error")]
    Io(#[from] std::io::Error),
    
    #[error("Encryption failed")]
    Aes(String),
}

pub fn encrypt_file(args: &Args) -> Result<(), EncryptError> 
{
  // read file, split salt/nonce/ciphertext, derive key, decrypt, write
  let input = fs::read_to_string(args.input.clone());
  let salt = key_der::generate_salt();
  let nonce = key_der::generate_nonce();
  let key_bites: [u8; 32] = key_der::generate_key(args.password.as_bytes(), &salt);
  let key = Key::<Aes256Gcm>::from_slice(&key_bites);
  let cipher = Aes256Gcm::new(key);
  let ciphertext = cipher.encrypt(&nonce, input?.as_bytes()).map_err(|e| EncryptError::Aes(e.to_string()))?;
  let mut output_data = Vec::new();
  output_data.extend_from_slice(&salt);
  output_data.extend_from_slice(nonce.as_slice());
  output_data.extend_from_slice(&ciphertext);

  fs::write(args.output.clone(), &output_data)?;
  Ok(())
}