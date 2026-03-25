use aes_gcm::{Aes256Gcm, Key, KeyInit, aead::AeadMut};
use anyhow::Result;
use std::path::Path;

use crate::file_utils;

/// Read symmetric key from file and decode it base64.
///
/// * `input_file`: filename
/// * returns: symmetric SecretKey
pub fn read_key<P: AsRef<Path>>(input_file: P) -> Result<Vec<u8>> {
  file_utils::read_from_file_base64(input_file)
}

/// Decrypt data with given key.
///
/// * `key`: SecretKey, read with read_key
/// * `data`: byte Array to decrypt
/// * returns: decrypted data
pub fn decrypt(key: &[u8], data: &[u8]) -> aes_gcm::aead::Result<Vec<u8>> {
  let key = Key::<Aes256Gcm>::from_slice(key);
  Aes256Gcm::new(key).decrypt(&Default::default(), data)
}
