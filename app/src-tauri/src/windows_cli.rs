//! Windows process and package layout shared by provider discovery and the installer.
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime};
use tokio::process::Command;

static PREFIX: Mutex<Option<PathBuf>> = Mutex::new(None);
static VERIFIED: Mutex<Option<(PathBuf, Option<SystemTime>)>> = Mutex::new(None);
static PROBE: LazyLock<tokio::sync::Mutex<()>> = LazyLock::new(|| tokio::sync::Mutex::new(()));

pub(crate) fn npm_install_prefix() -> PathBuf {
    crate::app_data().join("npm")
}

fn path_dirs() -> impl Iterator<Item = PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|path| path.is_absolute())
        .collect::<Vec<_>>()
        .into_iter()
}

fn node_dirs() -> Vec<PathBuf> {
    path_dirs()
        .chain(
            ["ProgramFiles", "ProgramW6432", "LOCALAPPDATA", "NVM_SYMLINK"]
                .into_iter()
                .filter_map(|key| {
                    let root = PathBuf::from(std::env::var_os(key)?);
                    Some(match key {
                        "LOCALAPPDATA" => root.join("Programs/nodejs"),
                        "NVM_SYMLINK" => root,
                        _ => root.join("nodejs"),
                    })
                }),
        )
        .collect()
}

fn child_path(first: &Path) -> Result<OsString, String> {
    std::env::join_paths(std::iter::once(first.to_owned()).chain(path_dirs()))
        .map_err(|error| format!("Cannot build Windows PATH for Node/npm: {error}"))
}

pub(crate) struct Npm {
    pub node: PathBuf,
    pub launcher: PathBuf,
}

impl Npm {
    pub fn discover() -> Result<Self, String> {
        Self::from_dirs(&node_dirs())
    }

    fn from_dirs(dirs: &[PathBuf]) -> Result<Self, String> {
        let launchers = ["npm.cmd", "npm.exe"];
        for dir in dirs {
            let node = dir.join("node.exe");
            if node.is_file() {
                if let Some(launcher) = launchers
                    .iter()
                    .map(|name| dir.join(name))
                    .find(|file| file.is_file())
                {
                    return Ok(Self { node, launcher });
                }
            }
        }
        let node = dirs.iter().map(|dir| dir.join("node.exe")).find(|file| file.is_file())
            .ok_or("Node.js 22+ was not found. Install the official Windows Node.js LTS distribution with npm, then retry.")?;
        let launcher = commands(dirs.iter().cloned(), "npm").into_iter()
            .find(|file| file.extension().is_some_and(|ext|
                ext.eq_ignore_ascii_case("cmd") || ext.eq_ignore_ascii_case("exe")))
            .ok_or("Node.js is installed, but npm.cmd was not found. Repair the Windows Node.js installation and include npm, then retry.")?;
        Ok(Self { node, launcher })
    }

    pub fn command(&self) -> Result<Command, String> {
        // Rust's Windows launcher handles an explicit .cmd path and argument escaping through cmd.exe.
        // Paths are passed as OS values, never interpolated into a shell command.
        let mut cmd = crate::new_command(&self.launcher);
        cmd.env(
            "PATH",
            child_path(self.node.parent().ok_or("Node.js path is invalid")?)?,
        )
        .current_dir(crate::home())
        .stdin(Stdio::null())
        .kill_on_drop(true);
        Ok(cmd)
    }

    pub async fn global_prefix(&self) -> Result<PathBuf, String> {
        let mut child = self
            .command()?
            .args(["--loglevel=error", "prefix", "--global"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("Cannot start npm to query its global prefix: {error}"))?;
        let _job = match crate::process_group::WindowsJob::attach(&child) {
            Ok(job) => Some(job),
            Err(_) if child.try_wait().is_ok_and(|status| status.is_some()) => None,
            Err(error) => return Err(format!("Cannot supervise the npm prefix lookup: {error}")),
        };
        let result = tokio::time::timeout(Duration::from_secs(10), child.wait_with_output())
            .await
            .map_err(|_| "npm prefix lookup timed out")?
            .map_err(|error| format!("Cannot query npm global prefix: {error}"))?;
        if !result.status.success() {
            return Err(format!("npm prefix --global exited with {}", result.status));
        }
        let output = String::from_utf8(result.stdout).map_err(|_| "npm returned a non-UTF-8 prefix")?;
        let path = PathBuf::from(output.trim_end_matches(['\r', '\n']));
        if !path.is_absolute() {
            return Err("npm returned an invalid global prefix".into());
        }
        if let Ok(mut prefix) = PREFIX.lock() {
            *prefix = Some(path.clone());
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn matches_windows_node_and_runs_npm_from_a_unicode_path() {
        let fixture = std::env::temp_dir().join(crate::project_id());
        let incomplete = fixture.join("Node only");
        let windows_node = fixture.join("Program Files 日本語").join("nodejs");
        for dir in [&incomplete, &windows_node] {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join("node.exe"), []).unwrap();
        }
        assert!(Npm::from_dirs(&[])
            .err()
            .unwrap()
            .contains("Node.js 22+ was not found"));
        assert!(Npm::from_dirs(std::slice::from_ref(&incomplete))
            .err()
            .unwrap()
            .contains("npm.cmd was not found"));
        std::fs::write(
            windows_node.join("npm.cmd"),
            b"@echo off\r\necho npm-launcher-ok\r\n",
        )
        .unwrap();
        let npm = Npm::from_dirs(&[incomplete, windows_node.clone()]).unwrap();
        assert_eq!(npm.node, windows_node.join("node.exe"));
        assert_eq!(npm.launcher, windows_node.join("npm.cmd"));
        let output = npm.command().unwrap().output().await.unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim(),
            "npm-launcher-ok"
        );
        std::fs::remove_dir_all(fixture).unwrap();
    }
}

fn prefixes() -> impl Iterator<Item = PathBuf> {
    [
        Some(npm_install_prefix()),
        Some(crate::app_data()),
        PREFIX.lock().ok().and_then(|current| current.clone()),
        std::env::var_os("NPM_CONFIG_PREFIX").map(PathBuf::from),
        std::env::var_os("APPDATA").map(|root| PathBuf::from(root).join("npm")),
    ]
    .into_iter()
    .flatten()
    .filter(|path| path.is_absolute())
}

fn commands(dirs: impl IntoIterator<Item = PathBuf>, name: &str) -> Vec<PathBuf> {
    let mut result = Vec::new();
    for dir in dirs {
        for name in crate::exe_names(name) {
            let file = dir.join(name);
            if file.is_file() && !result.contains(&file) {
                result.push(file);
            }
        }
    }
    result
}

fn codex_package_dirs(prefix: &Path) -> Vec<PathBuf> {
    let root = prefix.join("node_modules/@openai");
    let vendor = if cfg!(target_arch = "aarch64") {
        "codex-win32-arm64"
    } else {
        "codex-win32-x64"
    };
    let target = if cfg!(target_arch = "aarch64") {
        "aarch64-pc-windows-msvc"
    } else {
        "x86_64-pc-windows-msvc"
    };
    [
        root.join(vendor),
        root.join("codex/node_modules/@openai").join(vendor),
        root.join("codex"),
    ]
    .into_iter()
    .flat_map(|package| {
        let root = package.join("vendor").join(target);
        [root.join("bin"), root.join("codex")]
    })
    .collect()
}

fn installed_dirs() -> impl Iterator<Item = PathBuf> {
    std::env::var_os("LOCALAPPDATA").into_iter().flat_map(|root| {
        let root = PathBuf::from(root);
        [
            root.join("Programs/OpenAI/Codex/bin"),
            root.join("Microsoft/WindowsApps"),
        ]
    })
}

fn codex_candidates() -> Vec<PathBuf> {
    let dirs = path_dirs()
        .chain(installed_dirs())
        .chain([crate::app_bin(), crate::home().join(".local/bin")])
        .chain(prefixes().flat_map(|prefix| {
            let mut dirs = codex_package_dirs(&prefix);
            dirs.push(prefix);
            dirs
        }));
    commands(dirs, "codex")
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}

pub(crate) fn cached_codex() -> Option<PathBuf> {
    VERIFIED
        .lock()
        .ok()?
        .as_ref()
        .filter(|(path, stamp)| path.is_file() && modified(path) == *stamp)
        .map(|(path, _)| path.clone())
}

pub(crate) fn find_bin(name: &str) -> Option<PathBuf> {
    if name == "codex" {
        return cached_codex().or_else(|| codex_candidates().into_iter().next());
    }
    let mut dirs = vec![crate::app_bin(), crate::home().join(".local/bin")];
    dirs.extend(path_dirs());
    dirs.extend(prefixes());
    if name == "git" {
        dirs.extend(std::env::var_os("ProgramFiles").map(|root| PathBuf::from(root).join("Git/cmd")));
    }
    if matches!(name, "node" | "npm") {
        dirs.extend(node_dirs());
    }
    commands(dirs, name)
        .into_iter()
        .next()
        .or_else(|| commands(crate::node_bin(), name).into_iter().next())
}

pub(crate) async fn codex() -> Result<PathBuf, String> {
    let _guard = PROBE.lock().await;
    if let Some(exe) = cached_codex() {
        return Ok(exe);
    }
    let mut attempted = Vec::new();
    let mut errors = Vec::new();
    for lookup_prefix in [false, true] {
        if lookup_prefix {
            if let Ok(npm) = Npm::discover() {
                let _ = npm.global_prefix().await;
            }
        }
        for executable in codex_candidates() {
            if attempted.contains(&executable) {
                continue;
            }
            match verify(&executable).await {
                Ok(()) => return Ok(executable),
                Err(error) => errors.push(format!("{}: {error}", executable.display())),
            }
            attempted.push(executable);
        }
    }
    let details = errors.into_iter().take(3).collect::<Vec<_>>().join("\n");
    if details.is_empty() {
        return Err(
            "No Codex CLI was found in PATH, the official standalone location, or the npm global prefix."
                .into(),
        );
    }
    Err(format!(
        "No compatible Codex CLI passed the App Server and GPT-6.2 Sol High checks:\n{details}"
    ))
}

pub(crate) async fn verify(executable: &Path) -> Result<(), String> {
    crate::chat_models::probe_codex(executable).await?;
    if let Ok(mut current) = VERIFIED.lock() {
        *current = Some((executable.to_owned(), modified(executable)));
    }
    Ok(())
}

pub(crate) async fn verify_install(prefix: &Path) -> Result<PathBuf, String> {
    let mut dirs = codex_package_dirs(prefix);
    dirs.push(prefix.to_owned());
    let mut last_error = "Codex executables were not found".to_owned();
    for executable in commands(dirs, "codex") {
        match verify(&executable).await {
            Ok(()) => return Ok(executable),
            Err(error) => last_error = format!("{}: {error}", executable.display()),
        }
    }
    Err(format!(
        "npm finished, but the Codex CLI in {} could not be used: {last_error}",
        prefix.display()
    ))
}

pub(crate) fn prepare_command(command: &mut Command, program: &OsStr) {
    if Path::new(program)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd"))
    {
        if let Some(node) = node_dirs().into_iter().find(|dir| dir.join("node.exe").is_file()) {
            if let Ok(path) = child_path(&node) {
                command.env("PATH", path);
            }
        }
    }
}
