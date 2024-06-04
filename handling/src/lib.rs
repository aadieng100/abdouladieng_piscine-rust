use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub fn open_or_create(file: &str, content: &str) {
    let file_path = Path::new(file);
    
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(file_path) {
        Ok(f) => f,
        Err(e) => panic!("Failed to open or create file: {}", e),
    };

    if let Err(e) = file.write_all(content.as_bytes()) {
        panic!("Failed to write to file: {}", e);
    }
}