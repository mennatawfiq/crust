use std::fs::{File, OpenOptions};
use std::path;
use std::path::PathBuf;

pub fn get_file(file_path: &PathBuf) -> File {
    let absolute = path::absolute(file_path.as_path()).expect("Failed to read absolute path");
    let writable_file: File = OpenOptions::new()
        .create(true)
        .write(true)
        .open(absolute)
        .expect("Error finding or creating the file");
    writable_file
}
