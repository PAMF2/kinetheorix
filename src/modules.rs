//! Import named theorem files from the same directory, once per invocation.
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
struct Loader {
    active: HashSet<PathBuf>,
    loaded: HashSet<PathBuf>,
    source: String,
}
impl Loader {
    fn visit(&mut self, path: &Path) -> Result<(), String> {
        if self.loaded.contains(path) {
            return Ok(());
        }
        if self.active.len() >= 64 {
            return Err("import nesting exceeds 64 modules".into());
        }
        if !self.active.insert(path.to_owned()) {
            return Err(format!("cyclic import: {}", path.display()));
        }
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut first = true;
        let mut body = String::new();
        for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let tokens = crate::ast::lex(line);
            if tokens.first() == Some(&"import") {
                let err = || {
                    format!(
                        "{}:{}: expected import NAME before theorem declarations",
                        path.display(),
                        i + 1
                    )
                };
                let ["import", name] = tokens.as_slice() else {
                    return Err(err());
                };
                if !first
                    || !name.starts_with(|c: char| c.is_ascii_alphabetic())
                    || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                {
                    return Err(err());
                }
                let file = path.with_file_name(format!("{name}.phy"));
                let canonical = file
                    .canonicalize()
                    .map_err(|e| format!("{}: {e}", file.display()))?;
                if canonical.parent() != path.parent() {
                    return Err(err());
                }
                self.visit(&canonical)?;
            } else {
                if first && !tokens.is_empty() {
                    if (self.active.len() > 1 || !self.loaded.is_empty()) && tokens[0] != "theorem"
                    {
                        return Err(format!(
                            "{}: imports require named theorem blocks",
                            path.display()
                        ));
                    }
                    first = false;
                }
                body.push_str(line);
                body.push('\n');
            }
        }
        if first && (self.active.len() > 1 || !self.loaded.is_empty()) {
            return Err(format!("{}: empty theorem module", path.display()));
        }
        self.source.push_str(&body);
        self.active.remove(path);
        self.loaded.insert(path.to_owned());
        Ok(())
    }
}
pub fn load(path: &str) -> Result<String, String> {
    let mut loader = Loader::default();
    loader.visit(
        &Path::new(path)
            .canonicalize()
            .map_err(|e| format!("{path}: {e}"))?,
    )?;
    Ok(loader.source)
}
