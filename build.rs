use std::{env, path::PathBuf};

fn main() {
    let chip = env::var("PROBE_RS_CHIP").expect("select a chip in .cargo/config.toml");
    let dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("chips")
        .join(chip.to_ascii_lowercase());

    println!("cargo:rerun-if-env-changed=PROBE_RS_CHIP");
    println!("cargo:rerun-if-changed={}", dir.join("memory.x").display());
    println!("cargo:rustc-link-search={}", dir.display());
}