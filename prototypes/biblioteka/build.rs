use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/librarian.ico");
    if env::var("TARGET").unwrap().ends_with("windows-msvc") {
        let kits =
            PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join("Windows Kits/10/bin");
        let mut tools: Vec<_> = fs::read_dir(kits)
            .unwrap()
            .flatten()
            .map(|e| e.path().join("x64/rc.exe"))
            .filter(|p| p.is_file())
            .collect();
        tools.sort();
        let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let rc = out.join("librarian.rc");
        fs::write(&rc, "1 ICON \"assets/librarian.ico\"").unwrap();
        let res = out.join("librarian.res");
        assert!(
            Command::new(tools.last().expect("Windows SDK rc.exe"))
                .args(["/nologo", "/fo"])
                .arg(&res)
                .arg(rc)
                .status()
                .unwrap()
                .success()
        );
        println!("cargo:rustc-link-arg={}", res.display());
    }
}
