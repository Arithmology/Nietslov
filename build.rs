use std::{fs, path::Path, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

// Do not attribute an unpacked distribution to an enclosing checkout.
fn revision() -> Option<String> {
    if Path::new(".git").exists() {
        for path in [
            "src",
            "experiments",
            "bindings",
            "lean",
            "Cargo.toml",
            "Cargo.lock",
        ] {
            println!("cargo:rerun-if-changed={path}");
        }
        let branch = git(&["symbolic-ref", "-q", "HEAD"]);
        for name in ["HEAD", "index"].into_iter().chain(branch.as_deref()) {
            println!(
                "cargo:rerun-if-changed={}",
                git(&["rev-parse", "--git-path", name])?
            );
        }
        return git(&[
            "describe",
            "--always",
            "--abbrev=40",
            "--dirty",
            "--exclude",
            "*",
        ]);
    }
    if let Ok(revision) = fs::read_to_string("REVISION") {
        return Some(revision.trim().into());
    }
    let info: serde_json::Value =
        serde_json::from_slice(&fs::read(".cargo_vcs_info.json").ok()?).ok()?;
    let hash = info["git"]["sha1"].as_str()?;
    let dirty = if info["git"]["dirty"] == true {
        "-dirty"
    } else {
        ""
    };
    Some(format!("{hash}{dirty}"))
}

// Keep the worked examples and study inputs out of standalone binaries.
// Removing them at runtime would still embed them in the executable.
fn catalog() {
    println!("cargo:rerun-if-changed=src/operations.json");
    let mut source = fs::read("src/operations.json").unwrap();
    if std::env::var_os("CARGO_FEATURE_RESEARCH").is_none() {
        let mut operations: serde_json::Value = serde_json::from_slice(&source).unwrap();
        let map = operations.as_object_mut().unwrap();
        map.remove("list");
        map.remove("run");
        for spec in map.values_mut() {
            spec.as_object_mut()
                .unwrap()
                .retain(|k, _| !k.ends_with("example"));
        }
        source = serde_json::to_vec(&operations).unwrap();
    }
    let out = std::env::var_os("OUT_DIR").unwrap();
    fs::write(Path::new(&out).join("operations.json"), source).unwrap();
}

fn main() {
    catalog();
    let revision = revision()
        .filter(|s| {
            let hash = s.trim_end_matches("-dirty");
            hash.len() == 40 && hash.bytes().all(|c| c.is_ascii_hexdigit())
        })
        .unwrap_or_else(|| "unknown".into());
    println!("cargo:rustc-env=NIETSLOV_REVISION={revision}");
}
