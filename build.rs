use std::{env, path::Path, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=res");
    if env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    // Program simgesi. windres yoksa simgesiz derlenir.
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("res.o");
    for tool in ["x86_64-w64-mingw32-windres", "windres"] {
        if Command::new(tool).args(["res/app.rc", "-O", "coff", "-o"]).arg(&out).status().is_ok_and(|s| s.success()) {
            println!("cargo:rustc-link-arg-bins={}", out.display());
            return;
        }
    }
}
