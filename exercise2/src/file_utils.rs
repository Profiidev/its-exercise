use anyhow::Result;
use base64::prelude::*;
use std::fs;
use std::path::Path;

/// Read contents of file.
///
/// * `input_file`: filename
/// * returns: contents of file as byte Array
pub fn read_from_file<P: AsRef<Path>>(input_file: P) -> Result<Vec<u8>> {
  let data = fs::read(input_file)?;
  Ok(data)
}

/// Write data into a file.
///
/// * `dest_file`: filename
/// * `data`: byte Array to save
pub fn write_to_file<P: AsRef<Path>>(dest_file: P, data: &[u8]) -> Result<()> {
  fs::write(dest_file, data)?;
  Ok(())
}

/// Read contents from file and decode it base64.
///
/// * `input_file`: filename
/// * returns: decoded contents of file
pub fn read_from_file_base64<P: AsRef<Path>>(input_file: P) -> Result<Vec<u8>> {
  let data = fs::read(input_file)?;
  BASE64_STANDARD.decode(&data).map_err(|e| e.into())
}

/// Encode data with base64 and write it into a file.
///
/// * `dest_file`: filename
/// * `data`: byte Array to encode and save
pub fn write_to_file_base64<P: AsRef<Path>>(dest_file: P, data: &[u8]) -> Result<()> {
  let encoded_data = BASE64_STANDARD.encode(data);
  fs::write(dest_file, encoded_data)?;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::Write;
  use tempfile::NamedTempFile;

  #[test]
  fn test_read_write_file() -> Result<()> {
    let mut file = NamedTempFile::new()?;
    let data = b"Hello, world!";
    file.write_all(data)?;
    let path = file.path();

    let read_data = read_from_file(path)?;
    assert_eq!(read_data, data);

    let output_file = NamedTempFile::new()?;
    let output_path = output_file.path();
    write_to_file(output_path, data)?;
    let read_back = fs::read(output_path)?;
    assert_eq!(read_back, data);

    Ok(())
  }

  #[test]
  fn test_read_write_file_base64() -> Result<()> {
    let data = b"Hello, base64!";
    let encoded = BASE64_STANDARD.encode(data);

    let mut file = NamedTempFile::new()?;
    file.write_all(encoded.as_bytes())?;
    let path = file.path();

    let read_data = read_from_file_base64(path)?;
    assert_eq!(read_data, data);

    let output_file = NamedTempFile::new()?;
    let output_path = output_file.path();
    write_to_file_base64(output_path, data)?;

    let read_back_encoded = fs::read_to_string(output_path)?;
    assert_eq!(read_back_encoded, encoded);

    Ok(())
  }
}
