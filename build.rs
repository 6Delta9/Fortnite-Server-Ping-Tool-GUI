use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/app-icon.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let Ok(out_dir) = env::var("OUT_DIR") else {
        return;
    };
    let res_path = PathBuf::from(out_dir).join("app.res");

    let status = Command::new("rc.exe")
        .args(["/nologo", "/fo"])
        .arg(&res_path)
        .arg("assets/app.rc")
        .status();

    match status {
        Ok(s) if s.success() => {
            println!(
                "cargo:rustc-link-arg-bin=fortnite-ping-tester={}",
                res_path.display()
            );
        }
        Ok(s) => {
            println!(
                "cargo:warning=rc.exe exited with {s}; Windows .exe icon was not embedded."
            );
        }
        Err(_) => {
            println!(
                "cargo:warning=rc.exe not found on PATH; run build-portable.ps1 to embed the Windows .exe icon."
            );
        }
    }
}
