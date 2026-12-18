use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace_root = manifest_dir.parent().unwrap().parent().unwrap();
    let ld_script = workspace_root.join("linker/aarch64.ld");

    println!("cargo:rerun-if-changed={}", ld_script.display());
    println!("cargo:rustc-link-arg-bin=c350-os=-nostdlib");
    println!("cargo:rustc-link-arg-bin=c350-os=-static");
    println!("cargo:rustc-link-arg-bin=c350-os=-no-pie");
    println!(
        "cargo:rustc-link-arg-bin=c350-os=-T{}",
        ld_script.display()
    );
    println!("cargo:rustc-link-arg-bin=c350-os=-Wl,--gc-sections");
    println!("cargo:rustc-link-arg-bin=c350-os=-Wl,--build-id=none");
}
