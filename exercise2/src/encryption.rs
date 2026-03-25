use aes_gcm::{
  Aes256Gcm, Key, KeyInit,
  aead::{AeadMut, Result},
};
use rand::rngs::OsRng;
use std::path::Path;

use crate::file_utils;

/// Generate a symmetric key with selected algorithm and key size.
///
/// * returns: symmetric SecretKey
pub fn generate_key() -> Vec<u8> {
  Aes256Gcm::generate_key(OsRng).to_vec()
}

/// Encrypt data with given key.
///
/// * `key`: SecretKey, generated with generate_key
/// * `data`: byte Array to encrypt
/// * returns: encrypted data
pub fn encrypt(key: &[u8], data: &[u8]) -> Result<Vec<u8>> {
  let key = Key::<Aes256Gcm>::from_slice(key);
  Aes256Gcm::new(key).encrypt(&Default::default(), data)
}

/// Save key base64 encoded in a file.
///
/// * `dest_file`: destination filename
/// * `key`: SecretKey to save
pub fn save_key<P: AsRef<Path>>(dest_file: P, key: &[u8]) -> anyhow::Result<()> {
  file_utils::write_to_file_base64(dest_file, key)
}
