//! Copies the translation files next to the compiled `belc` executable,
//! where the compiler looks for them at run time.

use std::{env, fs, io, path::Path};

fn main() -> io::Result<()> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets CARGO_MANIFEST_DIR");
    let out_dir = env::var("OUT_DIR").expect("Cargo sets OUT_DIR");
    let source = Path::new(&manifest_dir).join("../belc-diag/locales");
    // `OUT_DIR` is inside `<profile directory>/build`, and the executable is
    // written to the profile directory.
    let profile_dir = Path::new(&out_dir)
        .ancestors()
        .find(|dir| dir.file_name().is_some_and(|name| name == "build"))
        .and_then(Path::parent)
        .expect("OUT_DIR is inside the `build` directory of the profile directory");

    println!("cargo::rerun-if-changed={}", source.display());
    copy_dir(&source, &profile_dir.join("locales"))
}

fn copy_dir(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
