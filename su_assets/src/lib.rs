use std::fmt::Write;
use std::path::PathBuf;

pub struct StaticAssets {
    // The manifest that maps the asset and the hash generated.
    pub manifest: PathBuf,
    pub url_prefix: String,
}

impl StaticAssets {
    pub fn generate(&self) -> std::io::Result<()> {
        println!("cargo::rerun-if-changed={}", self.manifest.display());

        let manifest = std::fs::read_to_string(&self.manifest)?;
        let mut out = String::from("#[macro_export]\nmacro_rules! static_asset {\n");

        for (name, hashed) in manifest.lines().filter_map(|line| line.split_once(' ')) {
            let _ = writeln!(out, "({name:?}) => {{ \"{}{hashed}\" }};", self.url_prefix);
        }

        out.push_str("}\n");

        let out_dir = std::env::var_os("OUT_DIR")
            .map(PathBuf::from)
            .ok_or_else(|| std::io::Error::other("OUT_DIR not set; call from build.rs"))?;

        std::fs::write(out_dir.join("static_assets.rs"), out)
    }
}
