fn main() {
    println!("cargo:rerun-if-changed=res/app.res");
    println!("cargo:rerun-if-changed=app.manifest");
    if cfg!(target_os = "windows") && cfg!(target_env = "msvc") {
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
            std::path::Path::new("app.manifest")
                .canonicalize()
                .unwrap_or_else(|_| std::path::PathBuf::from("app.manifest"))
                .display()
        );
        // Icon and version info. Compiled from res/app.rc, so a build needs no resource compiler.
        println!(
            "cargo:rustc-link-arg-bins={}/res/app.res",
            env!("CARGO_MANIFEST_DIR")
        );
    }
}
