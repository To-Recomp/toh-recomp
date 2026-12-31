//! With the `lifted` feature: checks the ROM named in `config/local.toml` (or `NDS_ROM`) against `config/rom.sha1`, then
//! lifts it with `nds-lift` into `OUT_DIR/gen` (never committed, never distributed). Without the feature: no-op.
#[cfg(feature = "lifted")]
fn main() {
    use std::path::{Path, PathBuf};
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fail = |m: String| -> ! {
        eprintln!("\nerror: feature `lifted`: {m}\n  config/local.toml must contain rom = \"/path/to/your.nds\" (see README.md)\n");
        std::process::exit(1)
    };
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=NDS_ROM");
    for f in ["config/local.toml", "config/rom.sha1"] {
        println!("cargo:rerun-if-changed={}", root.join(f).display());
    }
    let file = nds_romcfg::load(&root).unwrap_or_else(|e| fail(e));
    println!("cargo:rerun-if-changed={}", file.path.display());
    let rom =
        nds_lift::rom::Rom::parse(&file.data).unwrap_or_else(|e| fail(format!("rom parse: {e:?}")));
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("gen");
    let report = nds_lift::gen::generate(&rom, &out, &nds_lift::gen::Options::default())
        .unwrap_or_else(|e| fail(format!("generate: {e:?}")));
    let text = report.to_string();
    println!(
        "cargo:rustc-env=LIFT_REPORT={}",
        text.lines().last().unwrap_or("")
    );
}

#[cfg(not(feature = "lifted"))]
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
}
