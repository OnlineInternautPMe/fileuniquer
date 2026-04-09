pub mod main {
    use std::path::{Path, PathBuf};
    use walkdir::WalkDir;
    use std::io;

    pub fn find_files_recursive(
        src_path: &Path,
        mut file_callback: impl FnMut(&Path) -> (),
    ) -> io::Result<()> {

        // Ensure the starting path is a directory and exists
        if !src_path.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Source path is not a directory or does not exist: {:?}", src_path),
            ));
        }

        // Use WalkDir to efficiently traverse the directory recursively
        // `min_depth(1)` skips the root directory itself, as we only care about its contents
        for entry in WalkDir::new(src_path).min_depth(1) {
            // Handle potential errors while reading an entry (e.g., permissions issues)
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    // You might choose to log the error instead of stopping
                    eprintln!("Error accessing path during walk: {}", e);
                    continue;
                }
            };

            // Check if the current entry is a file
            if entry.file_type().is_file() {
                // Call the argument closure with the path of the file
                file_callback(entry.path());
            }
            // Directories and symbolic links that don't point to files are ignored
        }

        Ok(())
    }

    pub fn number_files_in_dir(path: &Path) -> io::Result<usize> {
        // 1. Check if the path is a directory first
        if !path.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Path is not a directory: {:?}", path),
            ));
        }

        // 2. Read the directory contents
        let mut entries = match path.read_dir() {
            Ok(dir_reader) => dir_reader,
            Err(e) => return Err(e), // Handle I/O errors (e.g., permissions)
        };

        // 3. Return the entries count number
        Ok(entries.count())
    }

    pub fn is_directory_empty(path: &Path) -> io::Result<bool> {
        // 1. Check if the path is a directory first
        if !path.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Path is not a directory: {:?}", path),
            ));
        }

        // 2. Read the directory contents
        let mut entries = match path.read_dir() {
            Ok(dir_reader) => dir_reader,
            Err(e) => return Err(e), // Handle I/O errors (e.g., permissions)
        };

        // 3. Try to get the first entry
        // The `next()` method on the iterator will return `Some(_)` if an entry exists,
        // and `None` if the directory is empty.
        match entries.next() {
            Some(entry) => {
                // If we get an entry (even if it's an error), the directory is NOT empty.
                // We still need to handle the potential error within the entry itself,
                // but for determining 'empty', the presence of any entry means false.
                let _ = entry?; // Propagate any error that occurs while reading the first entry
                Ok(false)
            },
            None => {
                // No entries were found, the directory IS empty.
                Ok(true)
            }
        }
    }
}
