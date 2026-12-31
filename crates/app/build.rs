fn main() {
    if cfg!(target_os = "windows") && cfg!(target_env = "msvc") {
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
            std::path::Path::new("app.manifest")
                .canonicalize()
                .unwrap_or_else(|_| std::path::PathBuf::from("app.manifest"))
                .display()
        );
    }
}
