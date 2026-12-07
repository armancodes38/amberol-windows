fn main() {
    #[cfg(target_os = "windows")]
    {
        use std::env;
        use std::path::PathBuf;
        use std::process::Command;

        println!("cargo:rerun-if-changed=data/amberol.rc");
        println!("cargo:rerun-if-changed=data/icons/amberol.ico");

        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
        let res_obj = out_dir.join("amberol_res.o");

        let status = Command::new("windres")
            .args([
                "-I",
                "data",
                "data/amberol.rc",
                "-O",
                "coff",
                "-o",
                res_obj.to_str().unwrap(),
            ])
            .status()
            .expect("Failed to execute windres");

        assert!(status.success(), "windres failed to compile data/amberol.rc");
        println!("cargo:rustc-link-arg-bin=amberol={}", res_obj.display());
    }
}
