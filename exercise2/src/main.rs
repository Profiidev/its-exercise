mod decryption;
mod encryption;
mod file_utils;

fn main() {
  let key_path = "key.bin";
  let data_path = "data.enc";

  let key = encryption::generate_key();
  let data = encryption::encrypt(&key, b"Hello, World!").unwrap();
  encryption::save_key(key_path, &key).unwrap();
  file_utils::write_to_file(data_path, &data).unwrap();

  let loaded_key = decryption::read_key(key_path).unwrap();
  let loaded_data = file_utils::read_from_file(data_path).unwrap();
  let decrypted_data = decryption::decrypt(&loaded_key, &loaded_data).unwrap();
  println!(
    "Decrypted data: {}",
    String::from_utf8(decrypted_data).unwrap()
  );
}

#[cfg(test)]
mod tests {
  use super::*;
  use tempfile::NamedTempFile;

  #[test]
  fn test_encryption_decryption_flow() {
    let original_data = b"Secret Message";

    // 1. Generate Key
    let key = encryption::generate_key();

    // 2. Encrypt Data
    let encrypted_data = encryption::encrypt(&key, original_data).expect("Failed to encrypt");

    // 3. Save Key
    let key_file = NamedTempFile::new().expect("Failed to create key file");
    let key_path = key_file.path();
    encryption::save_key(key_path, &key).expect("Failed to save key");

    // 4. Save Encrypted Data
    let data_file = NamedTempFile::new().expect("Failed to create data file");
    let data_path = data_file.path();
    file_utils::write_to_file(data_path, &encrypted_data).expect("Failed to save data");

    // 5. Read Key
    let loaded_key = decryption::read_key(key_path).expect("Failed to read key");
    assert_eq!(key, loaded_key, "Loaded key does not match generated key");

    // 6. Read Data
    let loaded_data = file_utils::read_from_file(data_path).expect("Failed to read data");
    assert_eq!(
      encrypted_data, loaded_data,
      "Loaded data does not match encrypted data"
    );

    // 7. Decrypt Data
    let decrypted_data = decryption::decrypt(&loaded_key, &loaded_data).expect("Failed to decrypt");

    // 8. Verify
    assert_eq!(
      original_data.to_vec(),
      decrypted_data,
      "Decrypted data does not match original"
    );
  }
}
