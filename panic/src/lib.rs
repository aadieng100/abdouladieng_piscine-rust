use std::path::Path;
use std::fs::File;

pub fn open_file(s: &str) -> File {
    let path = Path::new(s);
    File::open(path).unwrap_or_else(|_| {
        panic!("File not found: {}", s)
    })
}