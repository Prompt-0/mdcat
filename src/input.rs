use std::io::Read;
use anyhow::Result;

/// A resolved input source — either a file path or stdin.
pub enum InputSource {
    File(std::path::PathBuf),
    Stdin,
}

impl InputSource {
    /// Human-readable label for display in multi-file headers.
    pub fn label(&self) -> String {
        match self {
            InputSource::File(p) => p.display().to_string(),
            InputSource::Stdin => "<stdin>".into(),
        }
    }
}

/// Resolve CLI file arguments to a list of input sources.
/// - Empty args  → single stdin source (implicit fallback)
/// - "-"         → stdin sentinel
/// - anything else → file path
pub fn resolve_inputs(files: &[String]) -> Vec<InputSource> {
    if files.is_empty() {
        return vec![InputSource::Stdin];
    }
    files.iter().map(|f| {
        if f == "-" {
            InputSource::Stdin
        } else {
            InputSource::File(std::path::PathBuf::from(f))
        }
    }).collect()
}

/// Read the full content of an input source into a String.
pub fn read_input(src: &InputSource) -> Result<String> {
    match src {
        InputSource::File(path) => {
            std::fs::read_to_string(path)
                .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))
        }
        InputSource::Stdin => {
            let mut buf = String::new();
            std::io::stdin().lock().read_to_string(&mut buf)?;
            Ok(buf)
        }
    }
}
