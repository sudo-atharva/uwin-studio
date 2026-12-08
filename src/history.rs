//! Project history: every save (editor or MCP agent) becomes a git commit.
//! The repository lives in `<project folder>/.uwin-history`, never in an enclosing repo,
//! so a project inside another git checkout is not committed there.
//! Needs `git` on PATH; without it history is silently off.

use std::path::Path;
use std::process::Command;

pub struct Entry {
    pub hash: String,
    pub when: String,
    pub msg: String,
}

fn git(project: &Path, args: &[&str]) -> Option<String> {
    let dir = project.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let mut cmd = Command::new("git");
    cmd.arg(format!("--git-dir={}", dir.join(".uwin-history").display()))
        .arg(format!("--work-tree={}", dir.display()))
        .args(["-c", "user.name=UWIN Studio", "-c", "user.email=uwin@localhost", "-c", "core.autocrlf=false"])
        .args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flash from the GUI
    }
    let out = cmd.output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Commit the project file and its assets/ folder. Nothing changed = no commit.
pub fn commit(project: &Path, msg: &str) {
    let Some(dir) = project.parent() else { return };
    let repo = dir.join(".uwin-history");
    if !repo.exists() {
        if git(project, &["init", "-q"]).is_none() {
            return;
        }
        // An enclosing repo must not pick up these files.
        let _ = std::fs::write(repo.join(".gitignore"), "*\n");
    }
    let file = project.file_name().unwrap().to_string_lossy().into_owned();
    let mut add = vec!["add", "--", file.as_str()];
    if dir.join("assets").is_dir() {
        add.push("assets");
    }
    let _ = git(project, &add);
    let _ = git(project, &["commit", "-q", "-m", msg]);
}

/// Newest first.
pub fn log(project: &Path, max: usize) -> Vec<Entry> {
    let file = project.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let n = format!("-{max}");
    git(project, &["log", &n, "--format=%h\t%cr\t%s", "--", &file])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let mut it = l.splitn(3, '\t');
            Some(Entry { hash: it.next()?.into(), when: it.next()?.into(), msg: it.next()?.into() })
        })
        .collect()
}

/// The project file as it was at `hash`.
pub fn show(project: &Path, hash: &str) -> Option<String> {
    let file = project.file_name()?.to_string_lossy().into_owned();
    git(project, &["show", &format!("{hash}:{file}")])
}

#[cfg(test)]
mod tests {
    #[test]
    fn commit_log_show() {
        let dir = std::env::temp_dir().join(format!("uwin_hist_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.uwin");
        std::fs::write(&p, "one").unwrap();
        super::commit(&p, "first");
        std::fs::write(&p, "two").unwrap();
        super::commit(&p, "second");
        super::commit(&p, "unchanged"); // no-op
        let log = super::log(&p, 10);
        if log.is_empty() {
            return; // git not installed
        }
        assert_eq!(log.iter().map(|e| e.msg.as_str()).collect::<Vec<_>>(), ["second", "first"]);
        assert_eq!(super::show(&p, &log[1].hash).as_deref(), Some("one"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
