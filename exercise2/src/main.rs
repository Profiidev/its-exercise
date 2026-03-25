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
