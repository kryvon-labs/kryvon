//! Build script for crate `kryvon-resource` to bundle the resources.
use includedir_codegen::Compression;
use walkdir::WalkDir;


fn main() {
    let mut bundled = includedir_codegen::start("BUNDLED");

    for f in &["kryvon.toml", "kryvon-miner.toml", "default.db-options"] {
        bundled
            .add_file(f, Compression::Gzip)
            .expect("add files to resource bundle");
    }

    for entry in WalkDir::new("specs")
        .follow_links(true)
        .sort_by_file_name()
        .into_iter()
    {
        match entry {
            Ok(ref e)
                if !e.file_name().to_string_lossy().starts_with('.')
                    && e.file_name().to_string_lossy().ends_with(".toml") =>
            {
                bundled
                    .add_file(e.path(), Compression::Gzip)
                    .expect("add files to resource bundle");
            }
            _ => (),
        }
    }

    bundled.build("bundled.rs").expect("build resource bundle");

}
