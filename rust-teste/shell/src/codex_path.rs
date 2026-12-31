// Resolve a concrete executable for read-only Siri calls; do not change agent mode.
use std::path::{Path, PathBuf};

pub(super) fn resolve<I, F>(dirs: I, local: Option<PathBuf>, exists: F) -> Option<String>
where
    I: IntoIterator<Item = PathBuf>,
    F: Fn(&Path) -> bool,
{
    dirs.into_iter()
        .chain(local.map(|p| p.join("Programs").join("OpenAI").join("Codex").join("bin")))
        .filter(|p| p.is_absolute())
        .map(|p| p.join("codex.exe"))
        .filter_map(|p| {
            let text = p.to_str()?;
            if text.chars().any(|c| matches!(c, '"' | '%' | '!' | '^' | '&' | '|' | '<' | '>' | '\r' | '\n')) {
                return None;
            }
            exists(&p).then(|| text.to_owned())
        })
        .next()
}

pub(super) fn installed() -> Option<String> {
    let dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    resolve(dirs, std::env::var_os("LOCALAPPDATA").map(PathBuf::from), Path::is_file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_first_existing_absolute_executable_and_preserves_spaces() {
        let root = std::env::current_dir().unwrap();
        let a = root.join("Codex Folder A");
        let b = root.join("Codex Folder B");
        let executable = b.join("codex.exe");
        assert_eq!(resolve(vec![a, b], None, |p| p == executable.as_path()), executable.to_str().map(str::to_owned));
    }

    #[test]
    fn ignores_relative_and_shell_sensitive_paths() {
        let root = std::env::current_dir().unwrap();
        let valid = root.join("clean").join("codex.exe");
        assert_eq!(resolve(vec![PathBuf::from("."), root.join("%variable%"), root.join("clean")], None, |_| true), valid.to_str().map(str::to_owned));
    }

    #[test]
    fn falls_back_to_the_installed_cli() {
        let local = std::env::current_dir().unwrap();
        let executable = local.join("Programs").join("OpenAI").join("Codex").join("bin").join("codex.exe");
        assert_eq!(resolve(Vec::<PathBuf>::new(), Some(local), |p| p == executable.as_path()), executable.to_str().map(str::to_owned));
    }

    #[test]
    fn missing_executable_is_not_invented() {
        assert_eq!(resolve(vec![std::env::current_dir().unwrap()], None, |_| false), None);
    }
}
