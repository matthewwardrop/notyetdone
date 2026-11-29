use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=TASKDB_BUILD_WEB");

    let bundle_ui = std::env::var("CARGO_FEATURE_BUNDLE_UI").is_ok();
    if !bundle_ui {
        return;
    }

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let web_dir = Path::new(&manifest_dir).join("../../web");
    let dist_index = web_dir.join("dist").join("index.html");

    let force_build = std::env::var("TASKDB_BUILD_WEB")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    println!("cargo:rerun-if-changed={}", web_dir.join("dist").display());

    if !dist_index.exists() || force_build {
        println!("cargo:warning=Building React UI bundle in src/web/...");
        let npm_status = Command::new("npm")
            .args(["run", "build"])
            .current_dir(&web_dir)
            .status();

        match npm_status {
            Ok(status) if status.success() => {
                println!("cargo:warning=React UI bundle built successfully.");
            }
            Ok(status) => {
                if !dist_index.exists() {
                    panic!(
                        "Failed to build React UI in {}: npm run build exited with {}. \
                         Please build the web UI manually (cd src/web && npm run build) before compiling with --features bundle-ui.",
                        web_dir.display(),
                        status
                    );
                }
            }
            Err(e) => {
                if !dist_index.exists() {
                    panic!(
                        "Could not run npm in {}: {}. \
                         Please install npm and build the web UI (cd src/web && npm run build) before compiling with --features bundle-ui.",
                        web_dir.display(),
                        e
                    );
                }
            }
        }
    }
}
