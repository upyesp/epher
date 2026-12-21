//! The epher extension for Zed: one job, faithfully.
//!
//! On language-server start an explicit `lsp.epher-lsp.binary.path`
//! setting takes precedence: the configured path (with `~`, `~/...`,
//! and `~\...` expanded from the worktree home directory) is checked
//! through the host and starts directly with empty args and env, and
//! no platform check, release lookup, download, cache update, or
//! status call; a missing or non-executable path errors instead of
//! downloading.
//! Without that setting the extension selects the newest valid
//! installed `epher-lsp` from the extension's work directory and never
//! searches `PATH` on its own. A freshness marker
//! (`.epher-lsp-last-check`, unix seconds, 24-hour TTL) decides whether
//! to reuse it with no network or status calls, or to recheck GitHub
//! periodically. On a recheck a newer
//! non-prerelease `epher-lsp` release, independent of the extension's
//! own version (ADR-0066 as amended 2026-12-21), is downloaded into a
//! cache directory keyed by the server release version, marked
//! executable on Unix, older server version directories are pruned,
//! and the freshness marker is updated; a same-or-older release reuses
//! the cache. If a release lookup or platform asset lookup fails, a
//! valid installed binary is still used. Without a cached server the
//! newest release is resolved and installed, and errors are clear: a
//! missing platform asset names the release tag and asset. Everything
//! the editor sees after that (diagnostics, inline answers, hover
//! signatures, completion with snippets, semantic tokens) comes from
//! the server itself.

use std::path::{Path, PathBuf};

use zed_extension_api::{
    self as zed, current_platform, latest_github_release, make_file_executable,
    set_language_server_installation_status, Command, DownloadedFileType, GithubReleaseOptions,
    LanguageServerId, LanguageServerInstallationStatus,
};

/// The repository carrying the `epher-lsp` release assets.
const GITHUB_REPO: &str = "upyesp/epher";

/// Work-directory marker recording the last release check as unix
/// seconds. It deliberately does not match the server version
/// directory prefix, so pruning leaves it alone.
const FRESHNESS_MARKER_FILE: &str = ".epher-lsp-last-check";

/// How long a cached server is trusted before checking GitHub for a
/// newer release again: 24 hours.
const RELEASE_RECHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;

/// Prefix shared by every server version cache directory.
const VERSION_DIR_PREFIX: &str = "epher-lsp-";

/// The language server id (the manifest table key) whose official
/// `lsp.epher-lsp.*` settings apply to this server.
const LANGUAGE_SERVER_ID: &str = "epher-lsp";

/// The official Zed setting that points at a user-configured binary.
const BINARY_PATH_SETTING: &str = "lsp.epher-lsp.binary.path";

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
        worktree: &zed::Worktree,
    ) -> zed::Result<Command> {
        let settings = zed::settings::LspSettings::for_worktree(LANGUAGE_SERVER_ID, worktree)
            .map_err(|error| {
                format!("failed to read lsp.{LANGUAGE_SERVER_ID} settings: {error}")
            })?;
        let configured = ConfiguredBinary::from_settings(settings);
        let mut host = ZedHost {
            language_server_id,
            worktree,
        };
        let resolved = resolve_language_server_command(
            &mut host,
            Path::new("."),
            configured,
            self.cached_binary_path.as_deref(),
            current_unix_secs(),
            current_platform,
        )?;
        if let Some(path) = resolved.cached_binary_path {
            self.cached_binary_path = Some(path);
        }
        Ok(resolved.command)
    }
}

/// The thin production wrapper over the Zed host calls the resolver
/// needs. Native tests substitute a fake implementation.
struct ZedHost<'a> {
    language_server_id: &'a LanguageServerId,
    worktree: &'a zed::Worktree,
}

impl Host for ZedHost<'_> {
    fn set_installation_status(&mut self, status: InstallStatus) {
        let status = match status {
            InstallStatus::None => LanguageServerInstallationStatus::None,
            InstallStatus::CheckingForUpdate => LanguageServerInstallationStatus::CheckingForUpdate,
            InstallStatus::Downloading => LanguageServerInstallationStatus::Downloading,
            InstallStatus::Failed(message) => LanguageServerInstallationStatus::Failed(message),
        };
        set_language_server_installation_status(self.language_server_id, &status);
    }

    fn latest_release(&mut self, repo: &str) -> Result<Release, String> {
        let release = latest_github_release(
            repo,
            GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        Ok(Release {
            tag: release.version,
            assets: release
                .assets
                .into_iter()
                .map(|asset| ReleaseAsset {
                    name: asset.name,
                    download_url: asset.download_url,
                })
                .collect(),
        })
    }

    fn download_file(
        &mut self,
        url: &str,
        destination: &str,
        file_type: DownloadedFileType,
    ) -> Result<(), String> {
        zed::download_file(url, destination, file_type)
    }

    fn make_file_executable(&mut self, path: &str) -> Result<(), String> {
        make_file_executable(path)
    }

    fn which(&mut self, binary_name: &str) -> Option<String> {
        self.worktree.which(binary_name)
    }

    fn home_dir(&mut self) -> Option<String> {
        let env = self.worktree.shell_env();
        for key in ["HOME", "USERPROFILE"] {
            if let Some((_, value)) = env.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)) {
                if !value.is_empty() {
                    return Some(value.clone());
                }
            }
        }
        None
    }
}

/// The explicit `lsp.epher-lsp.binary.path` setting that points Zed at
/// a user-supplied server binary instead of the downloaded one. Only
/// the path is honored; the returned command keeps empty args and env.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ConfiguredBinary {
    path: String,
}

impl ConfiguredBinary {
    /// Extract the official binary path override from Zed's LSP
    /// settings. Other binary fields are ignored and the returned
    /// command keeps empty args/env.
    fn from_settings(settings: zed::settings::LspSettings) -> Option<Self> {
        let binary = settings.binary?;
        let path = binary.path?;
        Some(Self { path })
    }
}

/// The command returned to Zed plus the binary path to remember for
/// later starts in this extension instance.
struct ResolvedLanguageServer {
    command: Command,
    cached_binary_path: Option<String>,
}

/// Whether the configured path uses the leading tilde home shorthand.
fn is_tilde_path(path: &str) -> bool {
    path == "~" || path.starts_with("~/") || path.starts_with("~\\")
}

/// Expand a leading tilde using the worktree's home directory. The
/// host's `which` does not expand a leading tilde, so expansion happens
/// before validation. Non-tilde paths pass through unchanged.
fn expand_tilde_path(path: &str, home_dir: Option<&str>) -> Result<String, String> {
    if !is_tilde_path(path) {
        return Ok(path.to_string());
    }
    let home = home_dir
        .filter(|home| !home.is_empty())
        .ok_or_else(|| "the home directory could not be resolved".to_string())?;
    if path == "~" {
        return Ok(home.to_string());
    }
    let (rest, separator) = if let Some(rest) = path.strip_prefix("~/") {
        (rest, '/')
    } else {
        (path.strip_prefix("~\\").unwrap_or_default(), '\\')
    };
    if home.ends_with('/') || home.ends_with('\\') {
        Ok(format!("{home}{rest}"))
    } else {
        Ok(format!("{home}{separator}{rest}"))
    }
}

/// Build the language server command from the explicit binary setting
/// when present, otherwise from the installed cache or newest release.
/// The configured path is honored before any platform support check and
/// never falls back to downloading.
fn resolve_language_server_command(
    host: &mut impl Host,
    work_dir: &Path,
    configured: Option<ConfiguredBinary>,
    cached_binary_path: Option<&str>,
    now_unix_secs: u64,
    platform: impl FnOnce() -> (zed::Os, zed::Architecture),
) -> Result<ResolvedLanguageServer, String> {
    if let Some(configured) = configured {
        // `worktree.which` resolves paths with separators against the
        // worktree and validates executability the way spawn does, but
        // it does not expand a leading tilde. Expand first, then let
        // the host validate the resolved path.
        let home_dir = if is_tilde_path(&configured.path) {
            host.home_dir()
        } else {
            None
        };
        let expanded_path =
            expand_tilde_path(&configured.path, home_dir.as_deref()).map_err(|reason| {
                format!(
                    "{BINARY_PATH_SETTING} is set to `{}`, but {reason}; \
                     correct the setting or remove it to download the newest epher-lsp release",
                    configured.path
                )
            })?;
        let command_path = match host.which(&expanded_path) {
            Some(path) => path,
            None => {
                return Err(format!(
                    "{BINARY_PATH_SETTING} is set to `{}`, but no executable was found there; \
                     correct the setting or remove it to download the newest epher-lsp release",
                    configured.path
                ))
            }
        };
        return Ok(ResolvedLanguageServer {
            command: Command {
                command: command_path,
                args: Vec::new(),
                env: Vec::new(),
            },
            cached_binary_path: None,
        });
    }
    let target = platform_target(platform())?;
    let path = resolve_server_binary(host, work_dir, &target, cached_binary_path, now_unix_secs)?;
    Ok(ResolvedLanguageServer {
        command: Command {
            command: path.clone(),
            args: Vec::new(),
            env: Vec::new(),
        },
        cached_binary_path: Some(path),
    })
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

#[derive(Debug, Clone, PartialEq, Eq)]
enum InstallStatus {
    None,
    CheckingForUpdate,
    Downloading,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Release {
    tag: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReleaseAsset {
    name: String,
    download_url: String,
}

/// The host operations the command resolver needs, kept behind a thin
/// wrapper so the resolution logic is testable natively.
trait Host {
    fn set_installation_status(&mut self, status: InstallStatus);
    fn latest_release(&mut self, repo: &str) -> Result<Release, String>;
    fn download_file(
        &mut self,
        url: &str,
        destination: &str,
        file_type: DownloadedFileType,
    ) -> Result<(), String>;
    fn make_file_executable(&mut self, path: &str) -> Result<(), String>;
    fn which(&mut self, binary_name: &str) -> Option<String>;
    fn home_dir(&mut self) -> Option<String>;
}

/// The platform-specific asset and binary naming for one host target.
struct PlatformTarget {
    asset_name: String,
    binary_name: &'static str,
    file_type: DownloadedFileType,
    make_executable: bool,
}

/// Map a Zed platform to the release asset and binary names.
fn platform_target(platform: (zed::Os, zed::Architecture)) -> Result<PlatformTarget, String> {
    let (os, arch) =
        match platform {
            (zed::Os::Linux, zed::Architecture::X8664) => ("linux", "x86_64"),
            (zed::Os::Linux, zed::Architecture::Aarch64) => ("linux", "aarch64"),
            // 32-bit x86 has no builds on any platform.
            (_, zed::Architecture::X86) => {
                return Err("epher does not ship a 32-bit x86 language server".to_string())
            }
            (zed::Os::Mac, zed::Architecture::X8664) => return Err(
                "epher does not ship an Intel macOS language server yet (ADR-0066 adds it later)"
                    .to_string(),
            ),
            (zed::Os::Mac, zed::Architecture::Aarch64) => ("macos", "aarch64"),
            (zed::Os::Windows, zed::Architecture::X8664) => ("windows", "x86_64"),
            (zed::Os::Windows, zed::Architecture::Aarch64) => return Err(
                "epher does not ship a Windows ARM64 language server yet (ADR-0066 adds it later)"
                    .to_string(),
            ),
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
    let file_type = if os == "windows" {
        DownloadedFileType::Zip
    } else {
        DownloadedFileType::Gzip
    };

    Ok(PlatformTarget {
        asset_name,
        binary_name,
        file_type,
        make_executable: os != "windows",
    })
}

/// Read the host clock as unix seconds for the freshness marker.
fn current_unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// A valid installed server selected from the work directory.
struct InstalledBinary {
    dir_name: String,
    path: String,
}

/// Select the newest valid installed server binary in the extension
/// work directory, falling back to the remembered path from this
/// session when it still names a regular file in a version directory.
fn select_installed_binary(
    work_dir: &Path,
    binary_name: &str,
    cached_binary_path: Option<&str>,
) -> Option<InstalledBinary> {
    if let Some(path) = find_installed_binary(work_dir, binary_name) {
        let dir_name = path
            .parent()
            .and_then(|parent| parent.file_name())
            .and_then(|name| name.to_str())
            .map(str::to_string)?;
        let path = path_to_string(&path).ok()?;
        return Some(InstalledBinary { dir_name, path });
    }
    let cached = cached_binary_path?;
    let relative = Path::new(cached);
    if !is_regular_file(&work_dir.join(relative)) {
        return None;
    }
    let dir_name = relative
        .parent()
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str())
        .filter(|name| version_from_dir_name(name).is_some())?;
    Some(InstalledBinary {
        dir_name: dir_name.to_string(),
        path: cached.to_string(),
    })
}

/// Whether the freshness marker says the last release check is younger
/// than the recheck interval. A missing or malformed marker counts as
/// stale so a release check runs.
fn freshness_marker_is_fresh(work_dir: &Path, now_unix_secs: u64) -> bool {
    let Ok(contents) = std::fs::read_to_string(work_dir.join(FRESHNESS_MARKER_FILE)) else {
        return false;
    };
    let Ok(last_check) = contents.trim().parse::<u64>() else {
        return false;
    };
    now_unix_secs.saturating_sub(last_check) < RELEASE_RECHECK_INTERVAL_SECS
}

/// Record the unix seconds of the latest release check.
fn write_freshness_marker(work_dir: &Path, now_unix_secs: u64) -> Result<(), String> {
    let marker_path = work_dir.join(FRESHNESS_MARKER_FILE);
    std::fs::write(&marker_path, format!("{now_unix_secs}\n"))
        .map_err(|error| format!("failed to write {}: {error}", marker_path.display()))
}

/// Resolve the server binary from a valid installed cache when its
/// freshness marker is fresh, or recheck GitHub and upgrade, reuse,
/// fall back, or install according to what the latest release says.
fn resolve_server_binary(
    host: &mut impl Host,
    work_dir: &Path,
    target: &PlatformTarget,
    cached_binary_path: Option<&str>,
    now_unix_secs: u64,
) -> Result<String, String> {
    let installed = select_installed_binary(work_dir, target.binary_name, cached_binary_path);

    if let Some(installed) = installed.as_ref() {
        if freshness_marker_is_fresh(work_dir, now_unix_secs) {
            prune_old_version_dirs(work_dir, &installed.dir_name)?;
            return Ok(installed.path.clone());
        }
    }

    host.set_installation_status(InstallStatus::CheckingForUpdate);
    let release = match host.latest_release(GITHUB_REPO) {
        Ok(release) => release,
        Err(error) => {
            let message = format!("could not find the latest epher release on GitHub: {error}");
            return reuse_cached_or_fail(host, message, installed, work_dir, now_unix_secs);
        }
    };

    if let Some(installed) = installed.as_ref() {
        let release_version = normalized_release_version(&release.tag);
        let cached_version = version_from_dir_name(&installed.dir_name).unwrap_or("");
        if compare_versions(release_version, cached_version) != std::cmp::Ordering::Greater {
            prune_old_version_dirs(work_dir, &installed.dir_name)?;
            write_freshness_marker(work_dir, now_unix_secs)?;
            host.set_installation_status(InstallStatus::None);
            return Ok(installed.path.clone());
        }
    }

    let asset = match release
        .assets
        .iter()
        .find(|asset| asset.name == target.asset_name)
    {
        Some(asset) => asset,
        None => {
            let message = format!(
                "the epher release {} has no asset named {}",
                release.tag, target.asset_name
            );
            return reuse_cached_or_fail(host, message, installed, work_dir, now_unix_secs);
        }
    };

    download_and_install(host, work_dir, target, asset, &release.tag, now_unix_secs)
}

/// Reuse a valid installed server when a release lookup or platform
/// asset lookup fails; otherwise mark the resolution failed and return
/// the original, more useful error.
fn reuse_cached_or_fail(
    host: &mut impl Host,
    error: String,
    installed: Option<InstalledBinary>,
    work_dir: &Path,
    now_unix_secs: u64,
) -> Result<String, String> {
    let Some(installed) = installed else {
        host.set_installation_status(InstallStatus::Failed(error.clone()));
        return Err(error);
    };
    prune_old_version_dirs(work_dir, &installed.dir_name)?;
    write_freshness_marker(work_dir, now_unix_secs)?;
    host.set_installation_status(InstallStatus::None);
    Ok(installed.path)
}

/// Download the selected release asset into its server version
/// directory, make it executable on Unix, prune older server version
/// directories, update the freshness marker, and clear the status.
fn download_and_install(
    host: &mut impl Host,
    work_dir: &Path,
    target: &PlatformTarget,
    asset: &ReleaseAsset,
    release_tag: &str,
    now_unix_secs: u64,
) -> Result<String, String> {
    let download_url = asset.download_url.clone();

    host.set_installation_status(InstallStatus::Downloading);
    let version_dir = version_dir_name(release_tag);
    let version_dir_path = work_dir.join(&version_dir);
    // Zed's download_file does not create intermediate directories
    // (it only preopens the extension work dir), so the per-version
    // directory has to exist before the binary is downloaded into
    // it; otherwise the download fails with ENOENT (checked against
    // Zed 0.204.2 and 1.21.0).
    std::fs::create_dir_all(&version_dir_path)
        .map_err(|error| format!("failed to create {version_dir}: {error}"))?;
    let binary_relative = Path::new(&version_dir).join(target.binary_name);
    let binary_path = path_to_string(&binary_relative)?;
    clear_stale_binary_path(&work_dir.join(&binary_relative))?;
    let destination =
        download_destination(target.file_type, &version_dir, &binary_path).to_string();
    host.download_file(&download_url, &destination, target.file_type)
        .map_err(|error| format!("failed to download {}: {error}", target.asset_name))?;
    if !is_regular_file(&work_dir.join(&binary_relative)) {
        return Err(format!(
            "downloading {} did not produce a regular file at {binary_path}",
            target.asset_name
        ));
    }

    if target.make_executable {
        host.make_file_executable(&binary_path)
            .map_err(|error| format!("failed to make {binary_path} executable: {error}"))?;
    }

    prune_old_version_dirs(work_dir, &version_dir)?;
    write_freshness_marker(work_dir, now_unix_secs)?;
    host.set_installation_status(InstallStatus::None);
    Ok(binary_path)
}

/// Normalize a release tag for version comparisons and directory names
/// by dropping a leading `v`.
fn normalized_release_version(version: &str) -> &str {
    version.trim_start_matches('v')
}

/// The directory name for a released server version inside the work
/// directory: `epher-lsp-<version>`.
fn version_dir_name(version: &str) -> String {
    format!(
        "{VERSION_DIR_PREFIX}{}",
        normalized_release_version(version)
    )
}

/// Look for any valid installed server binary in the extension work
/// directory, preferring the newest version directory.
fn find_installed_binary(work_dir: &Path, binary_name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(work_dir).ok()?;
    let mut candidates: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(dir_name) = file_name.to_str() else {
            continue;
        };
        let Some(version) = version_from_dir_name(dir_name) else {
            continue;
        };
        let relative = Path::new(dir_name).join(binary_name);
        if is_regular_file(&work_dir.join(&relative)) {
            candidates.push((version.to_string(), relative));
        }
    }
    candidates.sort_by(|(left_version, left_path), (right_version, right_path)| {
        compare_versions(left_version, right_version).then_with(|| left_path.cmp(right_path))
    });
    candidates.pop().map(|(_, path)| path)
}

/// Convert a path handed back to Zed into a command string.
fn path_to_string(path: &Path) -> Result<String, String> {
    path.to_str()
        .map(str::to_string)
        .ok_or_else(|| format!("binary path {} is not valid unicode", path.display()))
}

/// Remove every actual server version directory except the active
/// one, leaving unrelated files, the freshness marker, and entries
/// that do not parse as version directories alone.
fn prune_old_version_dirs(work_dir: &Path, keep_dir_name: &str) -> Result<(), String> {
    let entries = std::fs::read_dir(work_dir)
        .map_err(|error| format!("failed to list {}: {error}", work_dir.display()))?;
    for entry in entries {
        let entry =
            entry.map_err(|error| format!("failed to read a work directory entry: {error}"))?;
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        if name == keep_dir_name || version_from_dir_name(name).is_none() {
            continue;
        }
        let path = entry.path();
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|error| format!("failed to inspect {}: {error}", path.display()))?;
        if !metadata.is_dir() {
            continue;
        }
        std::fs::remove_dir_all(&path).map_err(|error| {
            format!(
                "failed to remove old server version {}: {error}",
                path.display()
            )
        })?;
    }
    Ok(())
}

/// The version portion of an `epher-lsp-<version>` directory name,
/// tolerating a leading `v` on directories created by older builds.
/// Only strict dot-separated numeric versions parse, so unrelated
/// names sharing the prefix are ignored by discovery and pruning.
fn version_from_dir_name(dir_name: &str) -> Option<&str> {
    let version = dir_name.strip_prefix(VERSION_DIR_PREFIX)?;
    let version = version.strip_prefix('v').unwrap_or(version);
    if version.is_empty()
        || !version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        None
    } else {
        Some(version)
    }
}

/// Compare two version strings component-wise when both are numeric,
/// falling back to a plain string comparison otherwise.
fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
    let left_parts: Option<Vec<u64>> = left.split('.').map(|part| part.parse().ok()).collect();
    let right_parts: Option<Vec<u64>> = right.split('.').map(|part| part.parse().ok()).collect();
    match (left_parts, right_parts) {
        (Some(left_parts), Some(right_parts)) => {
            left_parts.cmp(&right_parts).then_with(|| left.cmp(right))
        }
        _ => left.cmp(right),
    }
}

zed::register_extension!(EpherExtension);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use zed_extension_api::serde_json::Value;
    use zed_extension_api::settings::{CommandSettings, LspSettings};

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

    const TEST_NOW: u64 = 1_800_000_000;
    const TEST_TTL_SECS: u64 = 24 * 60 * 60;
    const MARKER_FILE: &str = ".epher-lsp-last-check";

    fn write_test_marker(work_dir: &Path, unix_secs: u64) {
        fs::write(work_dir.join(MARKER_FILE), format!("{unix_secs}\n")).unwrap();
    }

    fn assert_marker_equals(work_dir: &Path, unix_secs: u64) {
        assert_eq!(
            fs::read_to_string(work_dir.join(MARKER_FILE)).unwrap(),
            format!("{unix_secs}\n")
        );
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

    #[test]
    fn find_installed_binary_returns_newest_valid_version() {
        let temp = TempDir::new();
        for version in ["0.9.42", "0.9.43"] {
            let binary_path = temp
                .path()
                .join(format!("epher-lsp-{version}"))
                .join("epher-lsp");
            fs::create_dir_all(binary_path.parent().unwrap()).unwrap();
            fs::write(&binary_path, b"binary").unwrap();
        }
        let stale = temp.path().join("epher-lsp-0.9.44").join("epher-lsp");
        fs::create_dir_all(&stale).unwrap();
        let unparseable = temp.path().join("epher-lsp-notes").join("epher-lsp");
        fs::create_dir_all(unparseable.parent().unwrap()).unwrap();
        fs::write(&unparseable, b"not a version").unwrap();

        assert_eq!(
            find_installed_binary(temp.path(), "epher-lsp"),
            Some(PathBuf::from("epher-lsp-0.9.43/epher-lsp"))
        );
    }

    #[test]
    fn pruning_removes_only_old_version_directories() {
        let temp = TempDir::new();
        let active = temp.path().join("epher-lsp-0.9.43");
        fs::create_dir_all(&active).unwrap();
        fs::write(active.join("epher-lsp"), b"new").unwrap();
        let old = temp.path().join("epher-lsp-0.9.42");
        fs::create_dir_all(old.join("nested")).unwrap();
        fs::write(old.join("nested").join("epher-lsp"), b"old").unwrap();
        let old_v = temp.path().join("epher-lsp-v0.9.41");
        fs::create_dir_all(&old_v).unwrap();
        fs::write(old_v.join("epher-lsp"), b"old v").unwrap();
        fs::write(temp.path().join("unrelated.txt"), b"keep").unwrap();
        fs::write(temp.path().join(MARKER_FILE), format!("{TEST_NOW}\n")).unwrap();
        fs::write(temp.path().join("epher-lsp-0.9.40"), b"file, not dir").unwrap();
        let unparseable = temp.path().join("epher-lsp-notes");
        fs::create_dir_all(&unparseable).unwrap();
        fs::write(unparseable.join("keep"), b"keep").unwrap();
        let empty_version = temp.path().join("epher-lsp-");
        fs::create_dir_all(&empty_version).unwrap();

        prune_old_version_dirs(temp.path(), "epher-lsp-0.9.43").unwrap();

        assert!(!old.exists());
        assert!(!old_v.exists());
        assert_eq!(fs::read(active.join("epher-lsp")).unwrap(), b"new");
        assert!(temp.path().join("unrelated.txt").is_file());
        assert_eq!(
            fs::read_to_string(temp.path().join(MARKER_FILE)).unwrap(),
            format!("{TEST_NOW}\n")
        );
        assert!(temp.path().join("epher-lsp-0.9.40").is_file());
        assert!(unparseable.join("keep").is_file());
        assert!(empty_version.is_dir());
    }

    #[test]
    fn configured_binary_path_uses_resolved_executable_and_ignores_extra_fields() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-linux-x86_64.gz".to_string(),
                download_url: "https://example.test/epher-lsp-linux-x86_64.gz".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), "epher-lsp", Ok(release));
        host.which_results.insert(
            "tools/epher-lsp".to_string(),
            "/work/project/tools/epher-lsp".to_string(),
        );
        let mut env = HashMap::new();
        env.insert("EPHER_LOG".to_string(), "debug".to_string());
        env.insert("PATH".to_string(), "/tmp/bin".to_string());
        let settings = LspSettings {
            binary: Some(CommandSettings {
                path: Some("tools/epher-lsp".to_string()),
                arguments: Some(vec!["--stdio".to_string()]),
                env: Some(env),
            }),
            initialization_options: None,
            settings: None,
        };

        let resolved = resolve_language_server_command(
            &mut host,
            temp.path(),
            ConfiguredBinary::from_settings(settings),
            Some("epher-lsp-0.9.42/epher-lsp"),
            TEST_NOW,
            || -> (zed::Os, zed::Architecture) {
                panic!("platform must not be checked when a binary path is configured")
            },
        )
        .unwrap();

        assert_eq!(resolved.command.command, "/work/project/tools/epher-lsp");
        assert!(resolved.command.args.is_empty());
        assert!(resolved.command.env.is_empty());
        assert_eq!(resolved.cached_binary_path, None);
        assert_eq!(host.which_lookups, vec!["tools/epher-lsp".to_string()]);
        assert!(host.statuses.is_empty());
        assert!(host.release_lookups.is_empty());
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
    }

    #[test]
    fn configured_missing_or_non_executable_binary_errors_without_fallback() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-linux-x86_64.gz".to_string(),
                download_url: "https://example.test/epher-lsp-linux-x86_64.gz".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), "epher-lsp", Ok(release));
        let settings = LspSettings {
            binary: Some(CommandSettings {
                path: Some("/missing/epher-lsp".to_string()),
                arguments: Some(vec!["--stdio".to_string()]),
                env: None,
            }),
            initialization_options: None,
            settings: None,
        };

        let error = resolve_language_server_command(
            &mut host,
            temp.path(),
            ConfiguredBinary::from_settings(settings),
            Some("epher-lsp-0.9.42/epher-lsp"),
            TEST_NOW,
            || (zed::Os::Linux, zed::Architecture::X8664),
        )
        .err()
        .expect("a missing configured binary must fail rather than fall back");

        assert!(error.contains("lsp.epher-lsp.binary.path"));
        assert!(error.contains("/missing/epher-lsp"));
        assert_eq!(host.which_lookups, vec!["/missing/epher-lsp".to_string()]);
        assert!(host.statuses.is_empty());
        assert!(host.release_lookups.is_empty());
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
    }

    #[test]
    fn expand_tilde_path_expands_home_forms() {
        assert_eq!(
            expand_tilde_path("~", Some("/home/pete")),
            Ok("/home/pete".to_string())
        );
        assert_eq!(
            expand_tilde_path("~/bin/epher-lsp", Some("/home/pete")),
            Ok("/home/pete/bin/epher-lsp".to_string())
        );
        assert_eq!(
            expand_tilde_path("~\\bin\\epher-lsp", Some("C:\\Users\\pete")),
            Ok("C:\\Users\\pete\\bin\\epher-lsp".to_string())
        );
        assert_eq!(
            expand_tilde_path("/absolute/epher-lsp", None),
            Ok("/absolute/epher-lsp".to_string())
        );
        assert_eq!(
            expand_tilde_path("tools/epher-lsp", Some("/home/pete")),
            Ok("tools/epher-lsp".to_string())
        );
        assert!(expand_tilde_path("~/bin/epher-lsp", None).is_err());
        assert!(expand_tilde_path("~", Some("")).is_err());
    }

    #[test]
    fn configured_tilde_path_is_expanded_and_validated() {
        for (path, home, expanded) in [
            ("~/bin/epher-lsp", "/home/pete", "/home/pete/bin/epher-lsp"),
            (
                "~\\bin\\epher-lsp",
                "C:\\Users\\pete",
                "C:\\Users\\pete\\bin\\epher-lsp",
            ),
            ("~", "/home/pete", "/home/pete"),
        ] {
            let temp = TempDir::new();
            let mut host = FakeHost::new(temp.path(), "epher-lsp", Err("offline".to_string()));
            host.home_dir = Some(home.to_string());
            host.which_results
                .insert(expanded.to_string(), expanded.to_string());
            let settings = LspSettings {
                binary: Some(CommandSettings {
                    path: Some(path.to_string()),
                    arguments: None,
                    env: None,
                }),
                initialization_options: None,
                settings: None,
            };

            let resolved = resolve_language_server_command(
                &mut host,
                temp.path(),
                ConfiguredBinary::from_settings(settings),
                None,
                TEST_NOW,
                || -> (zed::Os, zed::Architecture) {
                    panic!("platform must not be checked when a binary path is configured")
                },
            )
            .unwrap();

            assert_eq!(resolved.command.command, expanded);
            assert!(resolved.command.args.is_empty());
            assert!(resolved.command.env.is_empty());
            assert_eq!(host.which_lookups, vec![expanded.to_string()]);
            assert!(host.statuses.is_empty());
            assert!(host.release_lookups.is_empty());
            assert!(host.downloads.is_empty());
        }
    }

    #[test]
    fn configured_missing_tilde_path_errors_without_fallback() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        let mut host = FakeHost::new(temp.path(), "epher-lsp", Err("offline".to_string()));
        host.home_dir = Some("/home/pete".to_string());
        let settings = LspSettings {
            binary: Some(CommandSettings {
                path: Some("~/missing/epher-lsp".to_string()),
                arguments: None,
                env: None,
            }),
            initialization_options: None,
            settings: None,
        };

        let error = resolve_language_server_command(
            &mut host,
            temp.path(),
            ConfiguredBinary::from_settings(settings),
            Some("epher-lsp-0.9.42/epher-lsp"),
            TEST_NOW,
            || -> (zed::Os, zed::Architecture) {
                panic!("platform must not be checked when a binary path is configured")
            },
        )
        .err()
        .expect("a missing tilde path must fail rather than fall back");

        assert!(error.contains("lsp.epher-lsp.binary.path"));
        assert!(error.contains("~/missing/epher-lsp"));
        assert_eq!(host.which_lookups, vec!["/home/pete/missing/epher-lsp"]);
        assert!(host.statuses.is_empty());
        assert!(host.release_lookups.is_empty());
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
    }

    #[test]
    fn configured_tilde_path_without_home_errors_without_fallback() {
        let temp = TempDir::new();
        let mut host = FakeHost::new(temp.path(), "epher-lsp", Err("offline".to_string()));
        let settings = LspSettings {
            binary: Some(CommandSettings {
                path: Some("~/bin/epher-lsp".to_string()),
                arguments: None,
                env: None,
            }),
            initialization_options: None,
            settings: None,
        };

        let error = resolve_language_server_command(
            &mut host,
            temp.path(),
            ConfiguredBinary::from_settings(settings),
            None,
            TEST_NOW,
            || -> (zed::Os, zed::Architecture) {
                panic!("platform must not be checked when a binary path is configured")
            },
        )
        .err()
        .expect("an unresolvable home must fail rather than fall back");

        assert!(error.contains("lsp.epher-lsp.binary.path"));
        assert!(error.contains("~/bin/epher-lsp"));
        assert!(host.which_lookups.is_empty());
        assert!(host.statuses.is_empty());
        assert!(host.release_lookups.is_empty());
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
    }

    #[test]
    fn unset_binary_path_preserves_download_and_empty_command_args_and_env() {
        let temp = TempDir::new();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-linux-x86_64.gz".to_string(),
                download_url: "https://example.test/epher-lsp-linux-x86_64.gz".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), "epher-lsp", Ok(release));
        let settings = LspSettings::default();

        let resolved = resolve_language_server_command(
            &mut host,
            temp.path(),
            ConfiguredBinary::from_settings(settings),
            None,
            TEST_NOW,
            || (zed::Os::Linux, zed::Architecture::X8664),
        )
        .unwrap();

        assert_eq!(resolved.command.command, "epher-lsp-0.9.43/epher-lsp");
        assert!(resolved.command.args.is_empty());
        assert!(resolved.command.env.is_empty());
        assert_eq!(
            resolved.cached_binary_path,
            Some("epher-lsp-0.9.43/epher-lsp".to_string())
        );
        assert!(host.which_lookups.is_empty());
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert_eq!(host.downloads.len(), 1);
        assert_eq!(
            host.statuses,
            vec![
                InstallStatus::CheckingForUpdate,
                InstallStatus::Downloading,
                InstallStatus::None,
            ]
        );
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn binary_arguments_and_env_without_a_path_do_not_override_the_installed_binary() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        write_test_marker(temp.path(), TEST_NOW - 60);
        let mut host = FakeHost::new(temp.path(), "epher-lsp", Err("offline".to_string()));
        let mut env = HashMap::new();
        env.insert("EPHER_LOG".to_string(), "debug".to_string());
        let settings = LspSettings {
            binary: Some(CommandSettings {
                path: None,
                arguments: Some(vec!["--stdio".to_string()]),
                env: Some(env),
            }),
            initialization_options: None,
            settings: None,
        };

        let resolved = resolve_language_server_command(
            &mut host,
            temp.path(),
            ConfiguredBinary::from_settings(settings),
            None,
            TEST_NOW,
            || (zed::Os::Linux, zed::Architecture::X8664),
        )
        .unwrap();

        assert_eq!(resolved.command.command, "epher-lsp-0.9.42/epher-lsp");
        assert!(resolved.command.args.is_empty());
        assert!(resolved.command.env.is_empty());
        assert_eq!(
            resolved.cached_binary_path,
            Some("epher-lsp-0.9.42/epher-lsp".to_string())
        );
        assert!(host.which_lookups.is_empty());
        assert!(host.statuses.is_empty());
        assert!(host.release_lookups.is_empty());
        assert!(host.downloads.is_empty());
    }

    struct FakeHost {
        work_dir: PathBuf,
        binary_name: String,
        release: Result<Release, String>,
        statuses: Vec<InstallStatus>,
        release_lookups: Vec<String>,
        downloads: Vec<(String, String, DownloadedFileType)>,
        executable_paths: Vec<String>,
        which_results: HashMap<String, String>,
        which_lookups: Vec<String>,
        home_dir: Option<String>,
    }

    impl FakeHost {
        fn new(work_dir: &Path, binary_name: &str, release: Result<Release, String>) -> Self {
            Self {
                work_dir: work_dir.to_path_buf(),
                binary_name: binary_name.to_string(),
                release,
                statuses: Vec::new(),
                release_lookups: Vec::new(),
                downloads: Vec::new(),
                executable_paths: Vec::new(),
                which_results: HashMap::new(),
                which_lookups: Vec::new(),
                home_dir: None,
            }
        }
    }

    impl Host for FakeHost {
        fn set_installation_status(&mut self, status: InstallStatus) {
            self.statuses.push(status);
        }

        fn latest_release(&mut self, repo: &str) -> Result<Release, String> {
            self.release_lookups.push(repo.to_string());
            self.release.clone()
        }

        fn download_file(
            &mut self,
            url: &str,
            destination: &str,
            file_type: DownloadedFileType,
        ) -> Result<(), String> {
            self.downloads
                .push((url.to_string(), destination.to_string(), file_type));
            let path = match file_type {
                DownloadedFileType::Zip => self.work_dir.join(destination).join(&self.binary_name),
                _ => self.work_dir.join(destination),
            };
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"downloaded").unwrap();
            Ok(())
        }

        fn make_file_executable(&mut self, path: &str) -> Result<(), String> {
            self.executable_paths.push(path.to_string());
            Ok(())
        }

        fn which(&mut self, binary_name: &str) -> Option<String> {
            self.which_lookups.push(binary_name.to_string());
            self.which_results.get(binary_name).cloned()
        }

        fn home_dir(&mut self) -> Option<String> {
            self.home_dir.clone()
        }
    }

    #[test]
    fn installed_binary_with_fresh_marker_reuses_without_any_host_calls() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp-0.9.43").join("epher-lsp");
        fs::create_dir_all(binary_path.parent().unwrap()).unwrap();
        fs::write(&binary_path, b"installed").unwrap();
        write_test_marker(temp.path(), TEST_NOW - 60);
        let old = temp.path().join("epher-lsp-0.9.42");
        fs::create_dir_all(old.join("epher-lsp")).unwrap();
        fs::write(old.join("epher-lsp").join("partial"), b"old").unwrap();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Err("offline".to_string()));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.43/epher-lsp");
        assert!(host.statuses.is_empty());
        assert!(host.release_lookups.is_empty());
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
        assert!(!old.exists());
        assert_marker_equals(temp.path(), TEST_NOW - 60);
    }

    #[test]
    fn missing_marker_checks_latest_and_reuses_the_same_version() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp-0.9.43").join("epher-lsp");
        fs::create_dir_all(binary_path.parent().unwrap()).unwrap();
        fs::write(&binary_path, b"installed").unwrap();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-linux-x86_64.gz".to_string(),
                download_url: "https://example.test/epher-lsp-linux-x86_64.gz".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.43/epher-lsp");
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
        assert_eq!(
            host.statuses,
            vec![InstallStatus::CheckingForUpdate, InstallStatus::None]
        );
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn stale_marker_rechecks_latest_and_reuses_the_same_version() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp-0.9.43").join("epher-lsp");
        fs::create_dir_all(binary_path.parent().unwrap()).unwrap();
        fs::write(&binary_path, b"installed").unwrap();
        write_test_marker(temp.path(), TEST_NOW - TEST_TTL_SECS - 1);
        let old = temp.path().join("epher-lsp-0.9.42");
        fs::create_dir_all(old.join("epher-lsp")).unwrap();
        fs::write(old.join("epher-lsp").join("partial"), b"old").unwrap();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-linux-x86_64.gz".to_string(),
                download_url: "https://example.test/epher-lsp-linux-x86_64.gz".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.43/epher-lsp");
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
        assert_eq!(
            host.statuses,
            vec![InstallStatus::CheckingForUpdate, InstallStatus::None]
        );
        assert!(!old.exists());
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn stale_marker_downloads_a_newer_release_and_prunes_the_old_version() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        write_test_marker(temp.path(), TEST_NOW - TEST_TTL_SECS - 1);
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-linux-x86_64.gz".to_string(),
                download_url: "https://example.test/epher-lsp-linux-x86_64.gz".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.43/epher-lsp");
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert_eq!(host.downloads.len(), 1);
        assert_eq!(host.downloads[0].1, "epher-lsp-0.9.43/epher-lsp");
        assert_eq!(
            host.executable_paths,
            vec!["epher-lsp-0.9.43/epher-lsp".to_string()]
        );
        assert_eq!(
            host.statuses,
            vec![
                InstallStatus::CheckingForUpdate,
                InstallStatus::Downloading,
                InstallStatus::None,
            ]
        );
        assert!(!installed.exists());
        assert!(temp
            .path()
            .join("epher-lsp-0.9.43")
            .join("epher-lsp")
            .is_file());
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn stale_marker_lookup_failure_falls_back_to_the_cached_binary() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        write_test_marker(temp.path(), TEST_NOW - TEST_TTL_SECS - 1);
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Err("offline".to_string()));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.42/epher-lsp");
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
        assert_eq!(
            host.statuses,
            vec![InstallStatus::CheckingForUpdate, InstallStatus::None]
        );
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn stale_marker_missing_asset_falls_back_to_the_cached_binary() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        write_test_marker(temp.path(), TEST_NOW - TEST_TTL_SECS - 1);
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-windows-x86_64.zip".to_string(),
                download_url: "https://example.test/epher-lsp-windows-x86_64.zip".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.42/epher-lsp");
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
        assert_eq!(
            host.statuses,
            vec![InstallStatus::CheckingForUpdate, InstallStatus::None]
        );
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn fresh_install_uses_latest_release_independent_of_extension_version() {
        let temp = TempDir::new();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v9.9.9".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-linux-x86_64.gz".to_string(),
                download_url: "https://example.test/epher-lsp-linux-x86_64.gz".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_ne!(path, "epher-lsp-0.9.43/epher-lsp");
        assert_eq!(path, "epher-lsp-9.9.9/epher-lsp");
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert_eq!(host.downloads[0].1, "epher-lsp-9.9.9/epher-lsp");
        assert_eq!(
            host.executable_paths,
            vec!["epher-lsp-9.9.9/epher-lsp".to_string()]
        );
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn fresh_install_resolves_downloads_makes_executable_prunes_and_reports_status() {
        let temp = TempDir::new();
        let old = temp.path().join("epher-lsp-0.9.42");
        fs::create_dir_all(old.join("epher-lsp")).unwrap();
        fs::write(old.join("epher-lsp").join("partial"), b"old").unwrap();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-linux-x86_64.gz".to_string(),
                download_url: "https://example.test/epher-lsp-linux-x86_64.gz".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.43/epher-lsp");
        assert_eq!(
            host.statuses,
            vec![
                InstallStatus::CheckingForUpdate,
                InstallStatus::Downloading,
                InstallStatus::None,
            ]
        );
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert_eq!(host.downloads.len(), 1);
        assert_eq!(
            host.downloads[0].0,
            "https://example.test/epher-lsp-linux-x86_64.gz"
        );
        assert_eq!(host.downloads[0].1, "epher-lsp-0.9.43/epher-lsp");
        assert!(matches!(&host.downloads[0].2, DownloadedFileType::Gzip));
        assert_eq!(
            host.executable_paths,
            vec!["epher-lsp-0.9.43/epher-lsp".to_string()]
        );
        assert!(temp
            .path()
            .join("epher-lsp-0.9.43")
            .join("epher-lsp")
            .is_file());
        assert!(!old.exists());
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn release_lookup_failure_reuses_an_installed_binary_after_stale_check() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        let old = temp.path().join("epher-lsp-0.9.41");
        fs::create_dir_all(&old).unwrap();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Err("offline".to_string()));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.42/epher-lsp");
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert_eq!(
            host.statuses,
            vec![InstallStatus::CheckingForUpdate, InstallStatus::None]
        );
        assert!(host.downloads.is_empty());
        assert!(host.executable_paths.is_empty());
        assert!(!temp.path().join("epher-lsp-0.9.43").exists());
        assert!(!old.exists());
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn release_lookup_failure_without_an_installed_binary_returns_a_clear_error() {
        let temp = TempDir::new();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Err("offline".to_string()));

        let error =
            resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap_err();

        assert!(error.contains("latest epher release"));
        assert!(error.contains("offline"));
        assert_eq!(
            host.statuses,
            vec![
                InstallStatus::CheckingForUpdate,
                InstallStatus::Failed(error),
            ]
        );
        assert!(host.downloads.is_empty());
    }

    #[test]
    fn fresh_windows_install_extracts_zip_without_making_it_executable() {
        let temp = TempDir::new();
        let old = temp.path().join("epher-lsp-0.9.42");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("epher-lsp"), b"old").unwrap();
        let target = platform_target((zed::Os::Windows, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-windows-x86_64.zip".to_string(),
                download_url: "https://example.test/epher-lsp-windows-x86_64.zip".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.43/epher-lsp.exe");
        assert_eq!(host.downloads[0].1, "epher-lsp-0.9.43");
        assert!(matches!(&host.downloads[0].2, DownloadedFileType::Zip));
        assert!(host.executable_paths.is_empty());
        assert!(temp
            .path()
            .join("epher-lsp-0.9.43")
            .join("epher-lsp.exe")
            .is_file());
        assert!(!old.exists());
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn fresh_install_clears_a_stale_directory_at_the_binary_path() {
        let temp = TempDir::new();
        let binary_path = temp.path().join("epher-lsp-0.9.43").join("epher-lsp.exe");
        fs::create_dir_all(binary_path.join("epher-lsp.exe")).unwrap();
        fs::write(binary_path.join("epher-lsp.exe").join("old"), b"old").unwrap();
        let target = platform_target((zed::Os::Windows, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-windows-x86_64.zip".to_string(),
                download_url: "https://example.test/epher-lsp-windows-x86_64.zip".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.43/epher-lsp.exe");
        assert!(binary_path.is_file());
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn missing_release_asset_falls_back_to_an_installed_binary() {
        let temp = TempDir::new();
        let installed = temp.path().join("epher-lsp-0.9.42").join("epher-lsp");
        fs::create_dir_all(installed.parent().unwrap()).unwrap();
        fs::write(&installed, b"installed").unwrap();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v0.9.43".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-windows-x86_64.zip".to_string(),
                download_url: "https://example.test/epher-lsp-windows-x86_64.zip".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let path = resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap();

        assert_eq!(path, "epher-lsp-0.9.42/epher-lsp");
        assert_eq!(host.release_lookups, vec!["upyesp/epher".to_string()]);
        assert!(host.downloads.is_empty());
        assert_eq!(
            host.statuses,
            vec![InstallStatus::CheckingForUpdate, InstallStatus::None]
        );
        assert_marker_equals(temp.path(), TEST_NOW);
    }

    #[test]
    fn missing_release_asset_without_cache_error_names_release_and_asset() {
        let temp = TempDir::new();
        let target = platform_target((zed::Os::Linux, zed::Architecture::X8664)).unwrap();
        let release = Release {
            tag: "v9.9.9".to_string(),
            assets: vec![ReleaseAsset {
                name: "epher-lsp-windows-x86_64.zip".to_string(),
                download_url: "https://example.test/epher-lsp-windows-x86_64.zip".to_string(),
            }],
        };
        let mut host = FakeHost::new(temp.path(), &target.binary_name, Ok(release));

        let error =
            resolve_server_binary(&mut host, temp.path(), &target, None, TEST_NOW).unwrap_err();

        assert!(error.contains("v9.9.9"));
        assert!(error.contains("epher-lsp-linux-x86_64.gz"));
        assert!(!error.contains("this build of the extension"));
        assert_eq!(
            host.statuses,
            vec![
                InstallStatus::CheckingForUpdate,
                InstallStatus::Failed(error.clone()),
            ]
        );
        assert!(host.downloads.is_empty());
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
        assert_eq!(args, ["$ZED_FILE"]);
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
            normalized.contains("(source . (_) @run)"),
            "runnables.scm must capture the first node under `source` as @run (a bare `(source) @run` capture produced no gutter indicator in Zed 1.33), got: {normalized}"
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
