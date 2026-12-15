use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use fullstack_core::CalculatorState;
use serde::{Deserialize, Serialize};

const SESSION_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistedSession {
    pub version: u32,
    pub calculator: CalculatorState,
    #[serde(default)]
    pub history: Vec<String>,
    #[serde(default)]
    pub window_width: Option<i32>,
    #[serde(default)]
    pub window_height: Option<i32>,
}

impl PersistedSession {
    pub fn new(
        calculator: CalculatorState,
        mut history: Vec<String>,
        max_history: usize,
        window_width: Option<i32>,
        window_height: Option<i32>,
    ) -> Self {
        if history.len() > max_history {
            let drop_count = history.len() - max_history;
            history.drain(..drop_count);
        }
        Self {
            version: SESSION_VERSION,
            calculator,
            history,
            window_width,
            window_height,
        }
    }
}

/// Resolve `$XDG_STATE_HOME/fullstack`, falling back to `$HOME/.local/state/fullstack`.
pub fn state_dir() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_STATE_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("fullstack"));
    }
    env::var("HOME").ok().filter(|h| !h.is_empty()).map(|h| {
        PathBuf::from(h)
            .join(".local")
            .join("state")
            .join("fullstack")
    })
}

pub fn session_path() -> Option<PathBuf> {
    state_dir().map(|d| d.join("state.json"))
}

pub fn load_session() -> Option<PersistedSession> {
    let path = session_path()?;
    load_session_from(&path)
}

pub fn load_session_from(path: &Path) -> Option<PersistedSession> {
    if !path.exists() {
        return None;
    }
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("fullstack: failed to read {}: {err}", path.display());
            return None;
        }
    };
    match serde_json::from_str::<PersistedSession>(&content) {
        Ok(sess) if sess.version == SESSION_VERSION => Some(sess),
        Ok(sess) => {
            eprintln!(
                "fullstack: ignoring session file {} with unsupported version {}",
                path.display(),
                sess.version
            );
            None
        }
        Err(err) => {
            eprintln!("fullstack: failed to parse {}: {err}", path.display());
            None
        }
    }
}

pub fn save_session(session: &PersistedSession) {
    let Some(path) = session_path() else {
        return;
    };
    if let Err(err) = save_session_to(&path, session) {
        eprintln!("fullstack: failed to save {}: {err}", path.display());
    }
}

pub fn save_session_to(path: &Path, session: &PersistedSession) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(session).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fullstack_core::{AngleMode, Calculator, FormatOptions, NumberBase, NumberFormat};

    #[test]
    fn roundtrips_session_to_disk() {
        let mut calc = Calculator::with_defaults(
            FormatOptions {
                number_format: NumberFormat::Fixed(3),
                number_base: NumberBase::Dec,
                thousands_sep: true,
            },
            AngleMode::Degrees,
        );
        calc.eval_line("3 mi hr / * km hr / to").unwrap();
        calc.eval_line("100 'limit sto").unwrap();

        let sess = PersistedSession::new(
            calc.export_state(),
            vec![
                "1 2 +".to_string(),
                "3 mi hr / * km hr / to".to_string(),
                "100 'limit sto".to_string(),
            ],
            2,
            Some(500),
            Some(440),
        );
        // History should be truncated to max_history (keeping most recent).
        assert_eq!(sess.history.len(), 2);
        assert_eq!(sess.history[0], "3 mi hr / * km hr / to");
        assert_eq!(sess.history[1], "100 'limit sto");

        let dir = env::temp_dir().join(format!("fullstack-test-{}", std::process::id()));
        let path = dir.join("state.json");
        save_session_to(&path, &sess).unwrap();

        let loaded = load_session_from(&path).unwrap();
        assert_eq!(loaded, sess);

        // Older session JSON missing `last_x` still deserializes cleanly.
        let mut json_val = serde_json::to_value(&sess).unwrap();
        json_val["calculator"]
            .as_object_mut()
            .unwrap()
            .remove("last_x");
        let legacy: PersistedSession = serde_json::from_value(json_val).unwrap();
        assert_eq!(legacy.calculator.last_x, None);

        let _ = fs::remove_dir_all(&dir);
    }
}
