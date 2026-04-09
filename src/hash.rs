pub mod main {
    use sha2::{Sha512, Sha256, Digest};
    use std::fs::{self, File};
    use std::io::{self, copy, Read};
    use std::path::Path;
    use blake3::Hasher;

    /// Calculates the SHA-512 hash of a file.
    pub fn calculate_sha512_of_file(filepath: &Path) -> io::Result<String> {
        // 1. Open the file
        let mut file = File::open(filepath)?;

        // 2. Create a new hasher instance
        let mut hasher = Sha512::new();

        // 3. Define a buffer for reading the file in chunks (e.g., 4KB)
        let mut buffer = [0u8; 4096];

        // 4. Loop to read the file in chunks and update the hasher
        loop {
            // Read up to 4096 bytes into the buffer
            let bytes_read = file.read(&mut buffer)?;

            // Break the loop if the end of the file is reached
            if bytes_read == 0 {
                break;
            }

            // Update the hasher with the bytes read
            // Note: we only update with the portion of the buffer that was filled (buffer[..bytes_read])
            hasher.update(&buffer[..bytes_read]);
        }

        // 5. Finalize the hash and convert it to a hexadecimal string
        let result = hasher.finalize();

        // Convert the resulting 64-byte digest to a human-readable hexadecimal string
        Ok(format!("{:x}", result))
    }

    pub fn calculate_sha256_of_file(filepath: &Path) -> io::Result<String> {
        // 1. Open the file
        let mut file = File::open(filepath)?;

        // 2. Create a new Sha256 hasher instance
        let mut hasher = Sha256::new(); // <-- CHANGE HERE: Instantiate Sha256

        // 3. Define a buffer for reading the file in chunks
        let mut buffer = [0u8; 4096];

        // 4. Loop to read the file in chunks and update the hasher
        loop {
            let bytes_read = file.read(&mut buffer)?;

            if bytes_read == 0 {
                break;
            }

            // Update the hasher with the bytes read
            hasher.update(&buffer[..bytes_read]);
        }

        // 5. Finalize the hash and convert it to a hexadecimal string
        let result = hasher.finalize();

        // The result will be a 32-byte (256-bit) digest
        Ok(format!("{:x}", result))
    }

    /// Calculates the BLAKE3 hash of a file by streaming data.
    /// This is memory-efficient for files of any size.
    pub fn calculate_blake3_of_file(filepath: &Path) -> io::Result<String> {
        // 1. Open the file: use .as_ref() to get the &Path from the generic parameter P
        let mut file = File::open(filepath)?;

        // 2. Initialize the BLAKE3 Hasher
        let mut hasher = Hasher::new();

        // 3. Use io::copy to stream the file data directly into the hasher.
        copy(&mut file, &mut hasher)?;

        // 4. Finalize and convert to hexadecimal string
        let result = hasher.finalize();
        Ok(result.to_hex().to_string())
    }

    /// Calculates the BLAKE3 hash of a file by streaming data.
    /// This is memory-efficient for files of any size.
    pub fn calculate_blake3_512_of_file(filepath: &Path) -> io::Result<String> {
        // Define the desired output size in bytes (512 bits / 8 bits per byte = 64 bytes)
        const BLAKE3_512_BYTE_LENGTH: usize = 64;

        // 1. Open the file: use .as_ref() to get the &Path from the generic parameter P
        let mut file = File::open(filepath)?;

        // 2. Initialize the BLAKE3 Hasher
        let mut hasher = Hasher::new();

        // 3. Use io::copy to stream the file data directly into the hasher.
        copy(&mut file, &mut hasher)?;

        // 4. Finalize the hash, specifying the 64-byte (512-bit) length.
        // We create a buffer array of the required size.
        let mut output_bytes = [0u8; BLAKE3_512_BYTE_LENGTH];
        hasher.finalize_xof().fill(&mut output_bytes);

        // 5. Convert the byte array to a hexadecimal string
        // The resulting hash string will be 128 characters long (64 bytes * 2 hex chars).
        Ok(hex::encode(output_bytes))
    }

    /// Calculates the BLAKE3 hash of a file by streaming data.
    /// This is memory-efficient for files of any size.
    pub fn calculate_blake3_768_of_file(filepath: &Path) -> io::Result<String> {
        // Define the desired output size in bytes (512 bits / 8 bits per byte = 64 bytes)
        const BLAKE3_512_BYTE_LENGTH: usize = 96;

        // 1. Open the file: use .as_ref() to get the &Path from the generic parameter P
        let mut file = File::open(filepath)?;

        // 2. Initialize the BLAKE3 Hasher
        let mut hasher = Hasher::new();

        // 3. Use io::copy to stream the file data directly into the hasher.
        copy(&mut file, &mut hasher)?;

        // 4. Finalize the hash, specifying the 64-byte (512-bit) length.
        // We create a buffer array of the required size.
        let mut output_bytes = [0u8; BLAKE3_512_BYTE_LENGTH];
        hasher.finalize_xof().fill(&mut output_bytes);

        // 5. Convert the byte array to a hexadecimal string
        // The resulting hash string will be 128 characters long (64 bytes * 2 hex chars).
        Ok(hex::encode(output_bytes))
    }
}
