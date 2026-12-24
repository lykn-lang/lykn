//! Explicit refresh, invoked by make refresh-embedded-compiler.
mod build_support;

use std::{fs, io, path::Path};

fn main() -> io::Result<()> {
    let source = Path::new("packages/lang");
    let destination = Path::new("crates/lykn-lang/embedded/packages/lang");
    for parent in destination
        .ancestors()
        .filter(|p| !p.as_os_str().is_empty())
    {
        if fs::symlink_metadata(parent)?.file_type().is_symlink() {
            return Err(io::Error::other(format!("symlink: {}", parent.display())));
        }
    }
    let canonical = build_support::tree(source)?;
    if canonical.is_empty() {
        return Err(io::Error::other(
            "refusing to refresh from an empty compiler tree",
        ));
    }
    let existing = build_support::tree(destination)?;
    for path in existing
        .keys()
        .filter(|path| !canonical.contains_key(*path))
    {
        fs::remove_file(destination.join(path))?;
    }
    for (path, bytes) in canonical {
        if existing.get(&path) != Some(&bytes) {
            let target = destination.join(path);
            fs::create_dir_all(target.parent().unwrap())?;
            fs::write(target, bytes)?;
        }
    }
    Ok(())
}
