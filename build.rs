use sha2::{Digest, Sha256};
use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RUSTC");
    let rustc = env::var_os("RUSTC").expect("Cargo must supply RUSTC");
    let output = Command::new(rustc)
        .arg("-Vv")
        .output()
        .expect("query build compiler");
    assert!(output.status.success(), "compiler probe failed");
    let version = String::from_utf8(output.stdout).expect("compiler version UTF-8");
    let out = std::path::PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out.join("build-rustc.txt"), version).expect("write compiler metadata");
    let mut inventory = String::new();
    for path in [
        "Cargo.lock",
        "Cargo.toml",
        "build.rs",
        "src/axc1.rs",
        "src/axs.rs",
        "src/evidence.rs",
        "src/lib.rs",
        "src/main.rs",
        "src/wire.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
        let bytes = std::fs::read(path).expect("read build input");
        let digest = Sha256::digest(bytes);
        inventory.push_str(&format!("{digest:x}  {path}\n"));
    }
    std::fs::write(out.join("build-inputs.txt"), inventory).expect("write build inventory");
    for key in ["TARGET", "HOST", "PROFILE", "OPT_LEVEL", "DEBUG"] {
        let value = env::var(key).expect("Cargo build metadata");
        println!("cargo:rustc-env=AXIOM_BUILD_{key}={value}");
    }
}
