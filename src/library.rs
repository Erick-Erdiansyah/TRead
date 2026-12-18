use std::{
    error::Error,
    fs::{create_dir_all, read_dir},
    path::{Path, PathBuf},
};

pub fn scan_lib(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut books = Vec::new();

    if !dir.exists() {
        create_dir_all(dir)?;
        return Ok(books);
    }

    for entry in read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
        {
            books.push(path);
        }
    }
    books.sort();
    Ok(books)
}
