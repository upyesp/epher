//! Write the committed native catalogs from the Fluent sources.
//!
//! `cargo run -p epher-native-catalogs` writes `apps/ios` and `apps/android`.
//! `--out DIR` writes the same tree under DIR, which is how
//! `scripts/check-native-catalogs` regenerates into a temporary directory
//! and diffs it against the tree.

use epher_native_catalogs::{workspace_root, write_from};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut out = None;
    let mut args = env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--out" => {
                let Some(path) = args.next() else {
                    eprintln!("--out needs a directory");
                    return ExitCode::from(2);
                };
                out = Some(PathBuf::from(path));
            }
            // Writing is the default; the flag is accepted so a command
            // line reads as an action and a bare `--out` stays a modifier.
            "--write" => {}
            "-h" | "--help" => {
                usage();
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("unknown argument: {other}");
                usage();
                return ExitCode::from(2);
            }
        }
    }

    let source_root = workspace_root();
    let out_root = out.unwrap_or_else(|| source_root.clone());
    match write_from(&source_root, &out_root) {
        Ok(summary) => {
            println!(
                "wrote {} locales, {} keys, {} files under {}",
                summary.locales,
                summary.keys,
                summary.files,
                out_root.display()
            );
            for (locale, missing) in &summary.missing {
                eprintln!(
                    "warning: {locale}.ftl is missing {} keys (the parity test will fail): {}",
                    missing.len(),
                    missing.join(", ")
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn usage() {
    println!(
        "Generate the iOS and Android string catalogs from crates/i18n/locales.\n\n\
         Usage: cargo run -p epher-native-catalogs -- [--write] [--out DIR]\n\n\
         Without --out the catalogs are written under apps/ios and apps/android."
    );
}
