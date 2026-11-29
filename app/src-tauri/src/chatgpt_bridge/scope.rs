use crate::chat_worktree::git;
use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

fn check_file_path(root: &Path, relative: &str) -> Result<(), String> {
    let mut path = root.to_path_buf();
    let mut parts = relative.split('/').peekable();
    while let Some(part) = parts.next() {
        if !super::files::safe_name(part) {
            return Err(format!("Invalid write path: {relative:?}"));
        }
        path.push(part);
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(error) if error.kind() == ErrorKind::NotFound => break,
            Err(error) => return Err(error.to_string()),
        };
        if super::files::is_link(&meta) || parts.peek().map_or(!meta.is_file(), |_| !meta.is_dir()) {
            return Err(format!(
                "Write path must refer to an ordinary file under the worker root: {relative:?}"
            ));
        }
    }
    Ok(())
}

pub(super) fn baseline(root: &Path, pinned: Option<&str>, approved: &[String]) -> Result<String, String> {
    for path in approved {
        check_file_path(root, path)?;
    }
    if let Some(pinned) = pinned {
        audit(root, pinned, approved)?;
        return Ok(pinned.to_owned());
    }
    let head = git(root, &["rev-parse", "--verify", "HEAD^{commit}"])?;
    if !git(
        root,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ],
    )?
    .is_empty()
    {
        return Err(
            "Start the approved goal from a clean Git checkout so changes can be attributed to this goal"
                .into(),
        );
    }
    Ok(head.trim().to_owned())
}

pub(super) fn audit(root: &Path, base: &str, approved: &[String]) -> Result<Vec<String>, String> {
    if !matches!(base.len(), 40 | 64) || !base.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Invalid approved Git baseline".into());
    }
    if super::state::validate_workspace(root)? != root {
        return Err("Worker repository changed after dispatch".into());
    }
    git(root, &["merge-base", "--is-ancestor", base, "HEAD"])
        .map_err(|_| "Worker HEAD is no longer descended from the approved Git baseline")?;

    let history = format!("{base}..HEAD");
    let snapshots = [
        git(
            root,
            &[
                "diff",
                "--name-only",
                "-z",
                "--no-renames",
                "--no-ext-diff",
                "--ignore-submodules=none",
                base,
                "--",
            ],
        )?,
        git(
            root,
            &[
                "diff",
                "--cached",
                "--name-only",
                "-z",
                "--no-renames",
                "--no-ext-diff",
                "--ignore-submodules=none",
                base,
                "--",
            ],
        )?,
        git(
            root,
            &[
                "log",
                "--format=",
                "-m",
                "--name-only",
                "-z",
                "--no-renames",
                "--no-ext-diff",
                "--ignore-submodules=none",
                &history,
                "--",
            ],
        )?,
        git(root, &["ls-files", "--others", "--exclude-standard", "-z", "--"])?,
    ];
    let changes: BTreeSet<_> = snapshots
        .iter()
        .flat_map(|snapshot| snapshot.split('\0'))
        .filter(|path| !path.is_empty())
        .collect();
    let allowed: BTreeSet<_> = approved.iter().map(String::as_str).collect();
    let outside: Vec<_> = changes.difference(&allowed).take(8).collect();
    if !outside.is_empty() {
        return Err(format!("Changes outside the approved write paths: {outside:?}"));
    }
    for path in &changes {
        check_file_path(root, path)?;
    }
    Ok(changes.into_iter().map(str::to_owned).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(root: &Path) {
        git(
            root,
            &[
                "-c",
                "user.name=Nexus Test",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "Scope fixture",
            ],
        )
        .unwrap();
    }

    #[test]
    fn audits_untracked_staged_and_committed_changes_against_the_original_scope() {
        let root = std::env::temp_dir().join(format!("nexus-scope-{}", crate::project_id()));
        fs::create_dir(&root).unwrap();
        let root = fs::canonicalize(root).unwrap();
        git(&root, &["init", "-q"]).unwrap();
        fs::write(root.join("protected.md"), "baseline").unwrap();
        git(&root, &["add", "--", "protected.md"]).unwrap();
        commit(&root);

        let approved = vec!["allowed.md".into()];
        fs::write(root.join("preexisting.md"), "uncommitted user work").unwrap();
        assert!(baseline(&root, None, &approved)
            .unwrap_err()
            .contains("clean Git checkout"));
        fs::remove_file(root.join("preexisting.md")).unwrap();
        let base = baseline(&root, None, &approved).unwrap();

        fs::write(root.join("allowed.md"), "first iteration").unwrap();
        assert_eq!(audit(&root, &base, &approved).unwrap(), approved);
        assert_eq!(baseline(&root, Some(&base), &approved).unwrap(), base);
        fs::write(root.join("outside.md"), "untracked").unwrap();
        assert!(audit(&root, &base, &approved).unwrap_err().contains("outside.md"));
        fs::remove_file(root.join("outside.md")).unwrap();

        fs::write(root.join("protected.md"), "staged outside scope").unwrap();
        git(&root, &["add", "--", "protected.md", "allowed.md"]).unwrap();
        fs::write(root.join("protected.md"), "baseline").unwrap();
        assert!(audit(&root, &base, &approved)
            .unwrap_err()
            .contains("protected.md"));
        commit(&root);
        git(&root, &["add", "--", "protected.md"]).unwrap();
        commit(&root);
        assert!(audit(&root, &base, &approved)
            .unwrap_err()
            .contains("protected.md"));
        fs::remove_dir_all(root).unwrap();
    }
}
