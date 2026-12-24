use std::path::Path;

pub fn generate(crate_dir: &Path) -> Vec<u8> {
    let config =
        cbindgen::Config::from_file(crate_dir.join("cbindgen.toml")).expect("read cbindgen.toml");
    let bindings = cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_config(config)
        .generate()
        .expect("generate Rich Click C header");
    let mut generated = Vec::new();
    bindings.write(&mut generated);
    generated
}

pub fn ensure_matches(canonical: &[u8], generated: &[u8]) -> Result<(), &'static str> {
    let normalize =
        |bytes: &[u8]| -> Vec<u8> { bytes.iter().copied().filter(|&b| b != b'\r').collect() };
    if normalize(canonical) == normalize(generated) {
        Ok(())
    } else {
        Err("ffi/include/rich_click.h has drifted from the Rust ABI")
    }
}
