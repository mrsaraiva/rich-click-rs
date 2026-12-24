fn main() {
    let crate_dir = std::path::PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"),
    );
    let generated = header_generation::generate(&crate_dir);
    let out_dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    std::fs::write(out_dir.join("rich_click.h"), &generated)
        .expect("write generated Rich Click header");

    let canonical_path = crate_dir.join("include/rich_click.h");
    if std::env::var_os("RICH_CLICK_FFI_REGENERATE_HEADER").is_some() {
        std::fs::create_dir_all(canonical_path.parent().expect("header parent"))
            .expect("create include directory");
        std::fs::write(&canonical_path, &generated).expect("refresh canonical header");
    } else {
        let canonical = std::fs::read(&canonical_path).expect("read canonical Rich Click header");
        header_generation::ensure_matches(&canonical, &generated)
            .expect("run `bash ffi/regenerate-header.sh` after intentional ABI changes");
    }

    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=cbindgen.toml");
    println!("cargo:rerun-if-changed=header_generation.rs");
    println!("cargo:rerun-if-changed=include/rich_click.h");
    println!("cargo:rerun-if-env-changed=RICH_CLICK_FFI_REGENERATE_HEADER");
}

mod header_generation;
