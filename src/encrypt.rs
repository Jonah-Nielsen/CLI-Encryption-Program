use std::fs;
use aes_gcm::{Aes256Gcm, Key};
use aes_gcm::aead::{Aead, KeyInit};
use crate::args::Args;
use crate::key_der;
use thiserror::Error;


#[derive(Error, Debug)]
pub enum EncryptError {
    #[error("I/O error")]   // Handle IO error
    Io(#[from] std::io::Error),
    
    #[error("Encryption failed")] // Handle encryption error
    Aes(String),
}

pub fn encrypt_file(args: &Args) -> Result<(), EncryptError> 
{
  // read Input File
  let input = fs::read_to_string(args.input.clone());
  // generate Salt and Nonce
  let salt = key_der::generate_salt();
  let nonce = key_der::generate_nonce();
  // generate the key and transform input file text to ciphertext
  let key_bites: [u8; 32] = key_der::generate_key(args.password.as_bytes(), &salt);
  let key = Key::<Aes256Gcm>::from_slice(&key_bites);
  let cipher = Aes256Gcm::new(key);
  let ciphertext = cipher.encrypt(&nonce, input?.as_bytes()).map_err(|e| EncryptError::Aes(e.to_string()))?;

  let mut output_data = Vec::new();
  // add salt and nonce to beginning of file for use in decrypting
  output_data.extend_from_slice(&salt);
  output_data.extend_from_slice(nonce.as_slice());
  output_data.extend_from_slice(&ciphertext);
  // write to the output file
  fs::write(args.output.clone(), &output_data)?;
  Ok(())
}