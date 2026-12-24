//! Shared, read-only tree comparison and explicit refresh for the embedded compiler.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub type Tree = BTreeMap<PathBuf, Vec<u8>>;

pub fn tree(root: &Path) -> io::Result<Tree> {
    fn visit(root: &Path, dir: &Path, files: &mut Tree) -> io::Result<()> {
        let metadata = fs::symlink_metadata(dir)?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return Err(io::Error::other(format!(
                "not a regular directory: {}",
                dir.display()
            )));
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = fs::symlink_metadata(&path)?.file_type();
            if kind.is_dir() {
                visit(root, &path, files)?;
            } else if kind.is_file() {
                files.insert(path.strip_prefix(root).unwrap().to_owned(), fs::read(path)?);
            } else {
                return Err(io::Error::other(format!(
                    "unsupported file: {}",
                    path.display()
                )));
            }
        }
        Ok(())
    }
    let mut files = Tree::new();
    visit(root, root, &mut files)?;
    Ok(files)
}
