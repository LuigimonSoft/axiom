use sha2::{Digest, Sha256};
use std::env;
use std::process::Command;

// Observe HEAD, including detached HEAD and linked worktrees.
fn git_head() -> String {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .map(|value| value.trim().to_owned())
    };
    for name in ["HEAD", "packed-refs", "refs"] {
        if let Some(path) = git(&["rev-parse", "--path-format=absolute", "--git-path", name]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    if let Some(reference) = git(&["symbolic-ref", "-q", "HEAD"]) {
        if let Some(path) = git(&[
            "rev-parse",
            "--path-format=absolute",
            "--git-path",
            &reference,
        ]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    git(&["rev-parse", "--verify", "HEAD"]).unwrap_or_else(|| "unknown".into())
}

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
    let head = git_head();
    println!("cargo:rustc-env=AXIOM_BUILD_GIT_HEAD={head}");
    std::fs::copy("Cargo.lock", out.join("build-dependencies.lock"))
        .expect("snapshot locked dependency inventory");
    let mut inventory = String::new();
    let mut complete = head != "unknown";
    let mut dirty = false;
    for path in [
        "Cargo.lock",
        "Cargo.toml",
        "build.rs",
        "src/axc1.rs",
        "src/axs.rs",
        "src/axir/budget.rs",
        "src/axir/diagnostic.rs",
        "src/axir/evaluate.rs",
        "src/axir/identity.rs",
        "src/axir/mod.rs",
        "src/axir/patch_v1.rs",
        "src/axir/raw.rs",
        "src/axir/request.rs",
        "src/axir/schema.rs",
        "src/axir_cli.rs",
        "src/evidence.rs",
        "src/lib.rs",
        "src/main.rs",
        "src/wire.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
        let bytes = std::fs::read(path).expect("read build input");
        if head != "unknown" {
            let output = Command::new("git")
                .args(["show", &format!("{head}:{path}")])
                .output();
            match output {
                Ok(expected) if expected.status.success() => {
                    dirty |= expected.stdout != bytes;
                }
                _ => complete = false,
            }
        }
        let digest = Sha256::digest(bytes);
        inventory.push_str(&format!("{digest:x}  {path}\n"));
    }
    std::fs::write(out.join("build-inputs.txt"), inventory).expect("write build inventory");
    let dirty_status = if dirty {
        "true"
    } else if complete {
        "false"
    } else {
        "unknown"
    };
    println!("cargo:rustc-env=AXIOM_BUILD_GIT_DIRTY={dirty_status}");
    for key in ["TARGET", "HOST", "PROFILE", "OPT_LEVEL", "DEBUG"] {
        let value = env::var(key).expect("Cargo build metadata");
        println!("cargo:rustc-env=AXIOM_BUILD_{key}={value}");
    }
}
