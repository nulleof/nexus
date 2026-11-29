use super::state::{plain_local, unix_seconds, Artifact, Bridge};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

pub const MAX_FILES: usize = 16;
const MAX_BYTES: u64 = 16 * 1024 * 1024;

pub fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn safe_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let stem = lower.split('.').next().unwrap_or_default();
    !name.is_empty()
        && !name.ends_with([' ', '.'])
        && !name.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
        && ![
            "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
            "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
        ]
        .contains(&stem)
        && ![
            ".git",
            ".codex",
            ".ssh",
            ".aws",
            ".azure",
            ".gnupg",
            ".kube",
            ".npmrc",
            ".pypirc",
            "auth.json",
            "credentials.json",
            "cookies",
            "login data",
            "id_rsa",
            "id_ed25519",
        ]
        .contains(&lower.as_str())
        && !lower.starts_with(".env")
        && ![".pem", ".key", ".pfx", ".p12", ".ppk", ".kdbx"]
            .iter()
            .any(|suffix| lower.ends_with(suffix))
}

pub(super) fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    meta.file_type().is_symlink()
}

pub fn resolve(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let mut path = root.to_path_buf();
    if relative.is_empty() || relative.starts_with(['/', '\\']) || relative.contains(':') {
        return Err("Use a repository-relative path".into());
    }
    for component in Path::new(relative).components() {
        let name = match component {
            Component::Normal(name) if name.to_str().is_some_and(safe_name) => name,
            _ => return Err("Path contains an unauthorized or sensitive component".into()),
        };
        path.push(name);
        if is_link(&fs::symlink_metadata(&path).map_err(|e| e.to_string())?) {
            return Err("Links and junctions are excluded from transfers".into());
        }
    }
    let canonical = fs::canonicalize(&path).map_err(|e| e.to_string())?;
    if canonical == root || !canonical.starts_with(root) {
        return Err("Resolved path leaves the repository".into());
    }
    Ok(canonical)
}

pub fn collect(root: &Path, path: &Path, content: bool) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut stack = vec![(path.to_path_buf(), 0)];
    let max = if content { MAX_FILES } else { 200 };
    let mut visited = 0;
    while let Some((dir, depth)) = stack.pop() {
        if depth > 12 {
            return Err("Directory exceeds the depth limit".into());
        }
        for item in fs::read_dir(&dir).map_err(|e| e.to_string())? {
            visited += 1;
            if visited > 1000 {
                return Err("Directory request exceeds the scan limit".into());
            }
            let item = item.map_err(|e| e.to_string())?;
            let Some(name) = item.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !safe_name(&name) {
                continue;
            }
            let metadata = fs::symlink_metadata(item.path()).map_err(|e| e.to_string())?;
            if is_link(&metadata) {
                continue;
            }
            let child = fs::canonicalize(item.path()).map_err(|e| e.to_string())?;
            if !child.starts_with(root) {
                return Err("Collection leaves the repository".into());
            }
            if metadata.is_dir() {
                stack.push((child, depth + 1));
            } else if metadata.is_file() {
                files.push(child);
                if files.len() > max {
                    return Err(format!("Directory exceeds the {max}-file limit"));
                }
            }
        }
    }
    files.sort();
    Ok(files)
}

fn file_bytes(path: &Path) -> Result<Vec<u8>, String> {
    let expected = fs::canonicalize(path).map_err(|e| e.to_string())?;
    let file = File::open(path).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW;
        let mut chars = vec![0_u16; 32_768];
        let count = unsafe {
            GetFinalPathNameByHandleW(file.as_raw_handle(), chars.as_mut_ptr(), chars.len() as u32, 0)
        } as usize;
        if count == 0
            || count >= chars.len()
            || PathBuf::from(std::ffi::OsString::from_wide(&chars[..count])) != expected
        {
            return Err("Opened attachment no longer matches its validated path".into());
        }
    }
    #[cfg(not(windows))]
    if fs::canonicalize(path).ok().as_ref() != Some(&expected) {
        return Err("Attachment path changed while it was opened".into());
    }
    let meta = file.metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return Err("Attachment must be a regular file at most 16 MiB".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Attachment exceeds 16 MiB".into());
    }
    Ok(bytes)
}

fn content_type(filename: &str) -> &'static str {
    match filename
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "md" => "text/markdown",
        "txt" | "log" | "diff" => "text/plain",
        "json" => "application/json",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "mp4" => "video/mp4",
        "csv" => "text/csv",
        _ => "application/octet-stream",
    }
}

fn directory(project: &str, digest: &str) -> PathBuf {
    super::storage_dir().join(project).join("artifacts").join(digest)
}

pub fn path(artifact: &Artifact) -> PathBuf {
    directory(&artifact.project_id, &artifact.hash).join(&artifact.filename)
}

pub fn stage(
    state: &mut Bridge,
    filename: &str,
    bytes: &[u8],
    goal: Option<&str>,
    task: Option<&str>,
    producer: &str,
    recipient: &str,
) -> Result<String, String> {
    if !safe_name(filename)
        || bytes.len() as u64 > MAX_BYTES
        || state.artifacts.len() >= 512
        || bytes
            .windows(b" PRIVATE KEY-----".len())
            .any(|part| part == b" PRIVATE KEY-----")
    {
        return Err("Attachment is sensitive, unsafe, too large, or exceeds the project limit".into());
    }
    let hash = sha(bytes);
    if let Some(existing) = state.artifacts.iter().find(|a| {
        a.hash == hash
            && a.filename == filename
            && a.goal_id.as_deref() == goal
            && a.task_id.as_deref() == task
            && a.producer == producer
            && a.recipient == recipient
    }) {
        return Ok(existing.id.clone());
    }
    let dir = directory(&state.project_id, &hash);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let destination = dir.join(filename);
    if !destination.exists() {
        let temp = dir.join(format!("{}.tmp", crate::project_id()));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| e.to_string())?;
        let result = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = result.and_then(|()| fs::rename(&temp, &destination)) {
            let _ = fs::remove_file(&temp);
            return Err(error.to_string());
        }
    }
    let id = crate::project_id();
    state.artifacts.push(Artifact {
        id: id.clone(),
        project_id: state.project_id.clone(),
        goal_id: goal.map(str::to_string),
        task_id: task.map(str::to_string),
        producer: producer.to_string(),
        filename: filename.to_string(),
        content_type: content_type(filename).into(),
        size: bytes.len(),
        hash: hash.clone(),
        revision: hash,
        at: unix_seconds(),
        recipient: recipient.to_string(),
    });
    Ok(id)
}

pub fn stage_file(
    state: &mut Bridge,
    path: &Path,
    goal: Option<&str>,
    task: Option<&str>,
    producer: &str,
    recipient: &str,
) -> Result<String, String> {
    if !plain_local(path) || is_link(&fs::symlink_metadata(path).map_err(|e| e.to_string())?) {
        return Err("Select a local regular file".into());
    }
    let path = fs::canonicalize(path).map_err(|e| e.to_string())?;
    if !plain_local(&path)
        || path.components().any(|part| match part {
            Component::Normal(name) => !name.to_str().is_some_and(safe_name),
            _ => false,
        })
    {
        return Err("Sensitive and remote paths cannot be attached".into());
    }
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid attachment name")?;
    stage(
        state,
        filename,
        &file_bytes(&path)?,
        goal,
        task,
        producer,
        recipient,
    )
}

pub fn checked_path(artifact: &Artifact) -> Result<PathBuf, String> {
    let path = path(artifact);
    if sha(&file_bytes(&path)?) != artifact.hash {
        return Err("Staged attachment no longer matches its recorded digest".into());
    }
    Ok(path)
}

pub fn review_files(
    project: &str,
    delivery: &super::state::Delivery,
    artifacts: &[Artifact],
) -> Result<(PathBuf, Vec<String>), String> {
    use super::protocol::valid_id;
    if !valid_id(project) || !valid_id(&delivery.id) {
        return Err("Invalid evidence collection identity".into());
    }
    let base = super::storage_dir().join(project);
    let dir = base.join("review-files").join(&delivery.id);
    if is_link(&fs::symlink_metadata(&base).map_err(|e| e.to_string())?) {
        return Err("Review evidence cannot be staged in a linked project directory".into());
    }
    for path in [base.join("review-files"), dir.clone()] {
        fs::create_dir_all(&path).map_err(|e| e.to_string())?;
        if is_link(&fs::symlink_metadata(&path).map_err(|e| e.to_string())?) {
            return Err("Review evidence cannot be staged in a link or junction".into());
        }
    }
    let canonical = fs::canonicalize(&dir).map_err(|e| e.to_string())?;
    let mut paths = Vec::new();
    for id in &delivery.artifacts {
        let artifact = artifacts
            .iter()
            .find(|item| item.id == *id && item.project_id == project)
            .ok_or("Review evidence is missing")?;
        if !valid_id(id) || !safe_name(&artifact.filename) {
            return Err("Invalid evidence filename".into());
        }
        let title: String = artifact.filename.chars().take(70).collect();
        let output = canonical.join(format!("{id}--{title}"));
        let bytes = file_bytes(&checked_path(artifact)?)?;
        let matches = fs::symlink_metadata(&output)
            .ok()
            .filter(|metadata| metadata.is_file() && !is_link(metadata))
            .is_some_and(|_| file_bytes(&output).is_ok_and(|bytes| sha(&bytes) == artifact.hash));
        if !matches {
            let temporary = canonical.join(format!("{}.tmp", crate::project_id()));
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
                .map_err(|e| e.to_string())?;
            use std::io::Write;
            let result = file.write_all(&bytes).and_then(|_| file.sync_all());
            drop(file);
            if let Err(error) = result.and_then(|_| fs::rename(&temporary, &output)) {
                let _ = fs::remove_file(&temporary);
                return Err(error.to_string());
            }
        }
        paths.push(output.to_string_lossy().into_owned());
    }
    Ok((dir, paths))
}
