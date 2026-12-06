use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let islands = frosh_build::discover_islands(&manifest_dir).expect("discover src/islands");
    for island in &islands {
        println!("cargo:rerun-if-changed={}", island.source_file.display());
    }
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir.join("src/islands").display()
    );
    let islands_manifest = frosh_build::generate_islands_manifest(&islands);
    fs::write(out_dir.join("islands_manifest.rs"), islands_manifest)
        .expect("write islands_manifest");

    let island_registry = frosh_build::generate_island_registry(&islands);
    fs::write(out_dir.join("island_registry.rs"), island_registry).expect("write island_registry");

    let assets_dir = manifest_dir.join("assets");
    let scss_entry = assets_dir.join("styles.scss");
    if scss_entry.is_file() {
        let compressed = env::var("PROFILE").as_deref() == Ok("release");
        let compiled = frosh_build::compile_scss_to_file(
            &scss_entry,
            &manifest_dir.join("static/styles.css"),
            std::slice::from_ref(&assets_dir),
            compressed,
        )
        .expect("compile assets/styles.scss");
        for directive in frosh_build::format_scss_rerun_directives(&compiled) {
            println!("{directive}");
        }
    }
}
