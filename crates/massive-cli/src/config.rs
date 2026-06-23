use massive_sdk::error::MassiveError;
use std::path::{Path, PathBuf};

/// Load the Massive API key with the precedence: flag > env > config file.
/// Returns `MissingApiKey` if none of the sources yields a non-empty key.
pub fn load_api_key(flag_override: Option<&str>) -> Result<String, MassiveError> {
    // 1. Flag (highest priority).
    if let Some(key) = flag_override {
        let trimmed = key.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }

    // 2. .env in current dir (existing behavior, no-op if missing).
    dotenvy::dotenv().ok();

    // 3. Env var.
    if let Ok(key) = std::env::var("MASSIVE_API_KEY") {
        let trimmed = key.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }

    // 4. Config file in $HOME.
    if let Some(key) = read_config_file() {
        return Ok(key);
    }

    Err(MassiveError::MissingApiKey)
}

/// Read the API key from one of the standard config file locations.
/// Returns `None` if no file is present or the file is empty.
fn read_config_file() -> Option<String> {
    let home = std::env::var_os("HOME")?;
    let candidates = [
        PathBuf::from(&home).join(".config/massive/api_key"),
        PathBuf::from(&home).join(".massive/api_key"),
    ];
    candidates
        .iter()
        .map(PathBuf::as_path)
        .find_map(read_api_key_from)
}

/// Read and trim a file's contents as a possible API key.
/// Returns `None` if the file doesn't exist, can't be read, or is empty.
fn read_api_key_from(path: &Path) -> Option<String> {
    let contents = std::fs::read_to_string(path).ok()?;
    let trimmed = contents.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn read_api_key_from_returns_trimmed_contents() {
        let dir = std::env::temp_dir().join("massive_cfg_test_trim");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("key");
        fs::write(&path, "  abc123  \n").unwrap();
        assert_eq!(read_api_key_from(&path), Some("abc123".to_string()));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn read_api_key_from_treats_empty_as_missing() {
        let dir = std::env::temp_dir().join("massive_cfg_test_empty");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("key");
        fs::write(&path, "   \n  \n").unwrap();
        assert_eq!(read_api_key_from(&path), None);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn read_api_key_from_missing_file_is_none() {
        let path = std::env::temp_dir().join("massive_cfg_test_definitely_missing");
        assert_eq!(read_api_key_from(&path), None);
    }

    #[test]
    fn load_api_key_flag_is_used_when_provided() {
        let key = load_api_key(Some("flag-key")).unwrap();
        assert_eq!(key, "flag-key");
    }

    #[test]
    fn load_api_key_empty_flag_falls_through() {
        // Empty flag should not be returned as-is; it should be treated as
        // missing so the next source (env) is tried.
        let result = load_api_key(Some("   "));
        // We can't assert the exact key (depends on the test env), but we
        // can assert that the empty flag was not returned.
        if let Ok(k) = &result {
            assert_ne!(k, "   ");
            assert!(!k.trim().is_empty());
        }
    }
}
