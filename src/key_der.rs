use argon2::{Argon2, Params};
use argon2::password_hash::{PasswordHasher, Salt};
use rand::rngs::OsRng;
use rand::RngCore;
use aes_gcm::Nonce;
use aes_gcm::aead::generic_array::typenum::U12;
use aes_gcm::aead::generic_array::GenericArray;

pub fn generate_key(password: &[u8], salt: &[u8; 16]) -> [u8; 32]
{
  let argon2 = Argon2::default();
  let mut key = [0u8; 32];
  argon2.hash_password_into(password, salt, &mut key).unwrap();
  key
}

pub fn generate_salt() -> [u8; 16]
{
  let mut salt_bytes = [0u8; 16];
  OsRng.fill_bytes(&mut salt_bytes);
  //Salt::from_b64(&salt_bytes)
  salt_bytes
}

pub fn generate_nonce() -> Nonce<U12>
{ 
  let mut nonce_bytes = [0u8; 12];
  OsRng.fill_bytes(&mut nonce_bytes);
  GenericArray::clone_from_slice(&nonce_bytes)
  //Nonce::from_slice(nonce_bytes)
}