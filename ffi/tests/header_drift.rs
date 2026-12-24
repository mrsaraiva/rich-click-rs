#[path = "../header_generation.rs"]
mod header_generation;

#[test]
fn checked_in_header_matches_rust_abi() {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let canonical = std::fs::read(manifest.join("include/rich_click.h")).unwrap();
    let generated = header_generation::generate(&manifest);
    assert_eq!(
        header_generation::ensure_matches(&canonical, &generated),
        Ok(())
    );
}
