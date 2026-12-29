//! Exposes the version of the `whatlang` dependency to the crate as the `WHATLANG_VERSION`
//! environment variable, so the website always shows the version it was built with.

use std::fs;

const LOCKFILE: &str = "Cargo.lock";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", LOCKFILE);

    let lockfile = fs::read_to_string(LOCKFILE).expect("Cargo.lock must be readable");
    let version = locked_version(&lockfile, "whatlang").expect("whatlang must be in Cargo.lock");
    println!("cargo:rustc-env=WHATLANG_VERSION={}", version);
}

/// Cargo always writes the `version` of a package on the line right after its `name`.
fn locked_version<'a>(lockfile: &'a str, package: &str) -> Option<&'a str> {
    let name_line = format!("name = \"{}\"", package);
    let mut lines = lockfile.lines();
    lines.find(|line| *line == name_line)?;
    lines
        .next()?
        .strip_prefix("version = \"")?
        .strip_suffix('"')
}
