//! The epher extension for Zed: one job, faithfully.
//!
//! On language-server start the extension resolves the `epher-lsp`
//! binary for this platform from the GitHub release that matches the
//! crate's own version (the locked 0.5.x train, ADR-0066), downloads
//! it into the extension's work directory, and hands the path to Zed.
//! Everything the editor sees after that (diagnostics, inline
//! answers, hover signatures, completion with snippets, semantic
//! tokens) comes from the server itself.

use std::path::Path;

use zed_extension_api::{
    self as zed, current_platform, github_release_by_tag_name, make_file_executable,
    set_language_server_installation_status, Command, DownloadedFileType,
    LanguageServerId, LanguageServerInstallationStatus,
};

/// The repository carrying the `epher-lsp` release assets.
const GITHUB_REPO: &str = "upyesp/epher";

/// The binary name inside a downloaded linux/macos asset (`epher-lsp-<target>.gz`).
const UNIX_BINARY: &str = "epher-lsp";
/// The binary name inside the windows asset (`epher-lsp-windows-x86_64.zip`).
const WINDOWS_BINARY: &str = "epher-lsp.exe";

/// The extension state: which binary path we already prepared this
/// session, so repeated starts skip the download.
struct EpherExtension {
    cached_binary_path: Option<String>,
}

impl zed::Extension for EpherExtension {
    fn new() -> Self
    where
        Self: Sized,
    {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        _worktree: &zed::Worktree,
    ) -> zed::Result<Command> {
        let path = self.server_binary_path(language_server_id)?;
        Ok(Command {
            command: path,
            args: Vec::new(),
            env: Vec::new(),
        })
    }
}

impl EpherExtension {
    /// Resolve, download if needed, and return the absolute path of
    /// the epher-lsp binary for this platform.
    fn server_binary_path(&mut self, language_server_id: &LanguageServerId) -> zed::Result<String> {
        let (os, arch) = match current_platform() {
            (zed::Os::Linux, zed::Architecture::X8664) => ("linux", "x86_64"),
            (zed::Os::Linux, zed::Architecture::Aarch64) => ("linux", "aarch64"),
            // 32-bit x86 has no builds on any platform.
            (_, zed::Architecture::X86) => {
                return Err("epher does not ship a 32-bit x86 language server".to_string())
            }
            (zed::Os::Mac, zed::Architecture::X8664) => {
                return Err(
                    "epher does not ship an Intel macOS language server yet (ADR-0066 adds it later)"
                        .to_string(),
                )
            }
            (zed::Os::Mac, zed::Architecture::Aarch64) => ("macos", "aarch64"),
            (zed::Os::Windows, zed::Architecture::X8664) => ("windows", "x86_64"),
            (zed::Os::Windows, zed::Architecture::Aarch64) => {
                return Err(
                    "epher does not ship a Windows ARM64 language server yet (ADR-0066 adds it later)"
                        .to_string(),
                )
            }
        };

        let asset_name = if os == "windows" {
            format!("epher-lsp-{os}-{arch}.zip")
        } else {
            format!("epher-lsp-{os}-{arch}.gz")
        };
        let binary_name = if os == "windows" {
            WINDOWS_BINARY
        } else {
            UNIX_BINARY
        };

        // One directory per release version, so an update never mixes
        // binaries; the extension's work directory is the root.
        let version_dir = format!("epher-lsp-{}", env!("CARGO_PKG_VERSION"));
        // Zed's download_file does not create intermediate directories
        // (it only preopens the extension work dir), so the per-version
        // directory has to exist before the binary is downloaded into
        // it; otherwise the download fails with ENOENT (checked against
        // Zed 0.204.2 and 1.21.0).
        std::fs::create_dir_all(&version_dir)
            .map_err(|error| format!("failed to create {version_dir}: {error}"))?;
        let binary_path = Path::new(&version_dir).join(binary_name);
        let binary_path = binary_path
            .to_str()
            .ok_or_else(|| "binary path is not valid unicode".to_string())?
            .to_string();

        if self.cached_binary_path.as_deref() == Some(binary_path.as_str())
            && is_regular_file(Path::new(&binary_path))
        {
            return Ok(binary_path);
        }

        set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let tag = format!("v{}", env!("CARGO_PKG_VERSION"));
        let release = github_release_by_tag_name(GITHUB_REPO, &tag).map_err(|error| {
            format!(
                "could not find the epher release {tag} on GitHub: {error}; \
                 the extension version and the release must move together"
            )
        })?;
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| format!(
                "the epher release {tag} has no asset named {asset_name}; \
                 this build of the extension does not match the release"
            ))?;

        set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::Downloading,
        );

        let file_type = if os == "windows" {
            DownloadedFileType::Zip
        } else {
            DownloadedFileType::Gzip
        };
        clear_stale_binary_path(Path::new(&binary_path))?;
        let destination = download_destination(file_type, &version_dir, &binary_path);
        zed::download_file(&asset.download_url, destination, file_type)
            .map_err(|error| format!("failed to download {asset_name}: {error}"))?;
        if !is_regular_file(Path::new(&binary_path)) {
            return Err(format!(
                "downloading {asset_name} did not produce a regular file at {binary_path}"
            ));
        }

        if os != "windows" {
            make_file_executable(&binary_path)
                .map_err(|error| format!("failed to make {binary_path} executable: {error}"))?;
        }

        set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::None,
        );
        self.cached_binary_path = Some(binary_path.clone());

        Ok(binary_path)
    }
}

/// The destination path handed to Zed's `download_file`.
///
/// Zed decompresses Gzip assets directly into the destination file, but
/// treats a Zip destination as the directory to extract the archive
/// into. Passing the binary path as a Zip destination extracts the binary
/// into a directory of that name, so Zip archives must target the
/// version directory.
fn download_destination<'a>(
    file_type: DownloadedFileType,
    version_dir: &'a str,
    binary_path: &'a str,
) -> &'a str {
    match file_type {
        DownloadedFileType::Zip => version_dir,
        _ => binary_path,
    }
}

/// Only a regular file counts as an installed language server; a
/// directory at the binary path (for example the nested layout left by
/// extracting the Zip into the binary path) is not usable.
fn is_regular_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|metadata| metadata.is_file())
}

/// Remove a stale entry at the binary path that is not a regular file.
///
/// The old Zip destination made Zed create a directory at the binary
/// path and extract the archive inside it. Re-extraction cannot place the
/// binary while that directory is in the way, so clear it first.
fn clear_stale_binary_path(binary_path: &Path) -> Result<(), String> {
    let metadata = match std::fs::symlink_metadata(binary_path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "failed to inspect {}: {error}",
                binary_path.display()
            ))
        }
    };
    if metadata.is_file() {
        return Ok(());
    }
    let result = if metadata.is_dir() {
        std::fs::remove_dir_all(binary_path)
    } else {
        std::fs::remove_file(binary_path)
    };
    result.map_err(|error| format!("failed to clear stale {}: {error}", binary_path.display()))
}

zed::register_extension!(EpherExtension);

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use zed_extension_api::serde_json::Value;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "epher-zed-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn zip_asset_downloads_into_the_version_directory() {
        let destination = download_destination(
            DownloadedFileType::Zip,
            "epher-lsp-0.9.43",
            "epher-lsp-0.9.43/epher-lsp.exe",
        );

        assert_eq!(destination, "epher-lsp-0.9.43");
    }

    #[test]
    fn gzip_asset_downloads_to_the_binary_file_path() {
        let destination = download_destination(
            DownloadedFileType::Gzip,
            "epher-lsp-0.9.43",
            "epher-lsp-0.9.43/epher-lsp",
        );

        assert_eq!(destination, "epher-lsp-0.9.43/epher-lsp");
    }

    #[test]
    fn directory_at_binary_path_is_not_an_installed_binary() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp-0.9.43").join("epher-lsp.exe");
        fs::create_dir_all(binary_path.join("epher-lsp.exe")).unwrap();

        assert!(!is_regular_file(&binary_path));
    }

    #[test]
    fn regular_file_at_binary_path_is_an_installed_binary() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp");
        fs::write(&binary_path, b"binary").unwrap();

        assert!(is_regular_file(&binary_path));
    }

    #[test]
    fn missing_binary_path_is_not_an_installed_binary() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp");

        assert!(!is_regular_file(&binary_path));
    }

    #[test]
    fn stale_directory_at_binary_path_is_removed() {
        let temp = TempDir::new();
        let version_dir = temp.path().join("epher-lsp-0.9.43");
        let binary_path = version_dir.join("epher-lsp.exe");
        fs::create_dir_all(binary_path.join("epher-lsp.exe")).unwrap();
        fs::write(binary_path.join("epher-lsp.exe").join("old"), b"old").unwrap();

        clear_stale_binary_path(&binary_path).unwrap();

        assert!(!binary_path.exists());
        assert!(version_dir.is_dir());
    }

    #[test]
    fn regular_file_at_binary_path_is_left_in_place() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp");
        fs::write(&binary_path, b"existing").unwrap();

        clear_stale_binary_path(&binary_path).unwrap();

        assert_eq!(fs::read(&binary_path).unwrap(), b"existing");
    }

    #[test]
    fn missing_binary_path_needs_no_clearing() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp-0.9.43").join("epher-lsp");

        clear_stale_binary_path(&binary_path).unwrap();
    }

    fn language_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("languages")
            .join("epher")
    }

    fn read_language_file(name: &str) -> String {
        let path = language_dir().join(name);
        fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()))
    }

    fn task_tags<'a>(task: &'a Value) -> Vec<&'a str> {
        task.get("tags")
            .and_then(Value::as_array)
            .expect("task must declare tags as an array")
            .iter()
            .map(|tag| tag.as_str().expect("task tags must be strings"))
            .collect()
    }

    #[test]
    fn language_extension_ships_epher_run_task() {
        let tasks = read_language_file("tasks.json");
        let parsed: Value = zed_extension_api::serde_json::from_str(&tasks)
            .expect("languages/epher/tasks.json must be valid JSON");
        let tasks = parsed
            .as_array()
            .expect("languages/epher/tasks.json must be a JSON array of tasks");

        let task = tasks
            .iter()
            .find(|task| {
                task.get("label").and_then(Value::as_str) == Some("epher: run current file")
            })
            .expect("tasks.json must declare the `epher: run current file` task");

        assert_eq!(task.get("command").and_then(Value::as_str), Some("epher"));
        let args: Vec<&str> = task
            .get("args")
            .and_then(Value::as_array)
            .expect("task must declare args as an array")
            .iter()
            .map(|arg| arg.as_str().expect("task args must be strings"))
            .collect();
        assert_eq!(args, ["run", "$ZED_FILE"]);
        assert!(
            task_tags(task).contains(&"epher-run"),
            "the task must bind the `epher-run` runnable tag"
        );
    }

    fn query_without_comments(source: &str) -> String {
        source
            .lines()
            .filter(|line| !line.trim_start().starts_with(';'))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn collapse_whitespace(source: &str) -> String {
        source.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn language_extension_ships_runnable_bound_to_epher_run_task() {
        let query = query_without_comments(&read_language_file("runnables.scm"));
        let mut depth = 0usize;
        for ch in query.chars() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth = depth
                        .checked_sub(1)
                        .expect("runnables.scm has an unmatched closing parenthesis")
                }
                _ => {}
            }
        }
        assert_eq!(depth, 0, "runnables.scm has unclosed parentheses");

        let normalized = collapse_whitespace(&query);
        assert!(
            normalized.contains("(source) @run"),
            "runnables.scm must capture the grammar root `source` as @run, got: {normalized}"
        );
        let rest = normalized
            .split_once("(#set! tag ")
            .map(|(_, rest)| rest)
            .expect("runnables.scm must set a runnable tag with (#set! tag ...)");
        let tag = rest
            .split(|ch: char| ch.is_whitespace() || ch == ')')
            .next()
            .unwrap_or_default();
        assert_eq!(tag, "epher-run");

        let tasks = read_language_file("tasks.json");
        let parsed: Value = zed_extension_api::serde_json::from_str(&tasks)
            .expect("languages/epher/tasks.json must be valid JSON");
        let task = parsed
            .as_array()
            .and_then(|tasks| {
                tasks.iter().find(|task| {
                    task.get("label").and_then(Value::as_str) == Some("epher: run current file")
                })
            })
            .expect("tasks.json must declare the associated `epher: run current file` task");
        assert!(
            task_tags(task).contains(&tag),
            "runnables.scm tag `{tag}` must match a tag on the run task"
        );

        assert!(
            read_language_file("config.toml").contains("grammar = \"epher\""),
            "the epher language config must declare the grammar the runnable query runs against"
        );
    }
}
