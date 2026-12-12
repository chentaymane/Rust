use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) {
    let mut file = match File::open(path) {
        Ok(_) => File::options().append(true).open(path).unwrap(),
        Err(_) => File::create(path).unwrap(),
    };

    file.write_all(content.as_bytes()).unwrap();
}