//! Identifiants d'application et de runtime : une seule composante de chemin,
//! portable Windows/Linux, sans traversée ni noms réservés.

use std::path::Path;

const RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

pub fn valid_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 64 {
        return false;
    }
    let bytes = id.as_bytes();
    if !(bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit()) {
        return false;
    }
    if !bytes.iter().all(|byte| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
    }) {
        return false;
    }
    if id.ends_with('.') || id.contains("..") {
        return false;
    }
    if RESERVED.contains(&id) {
        return false;
    }
    true
}

/// Propose un identifiant stable à partir du nom du fichier installateur.
pub fn suggest_app_id(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("app");
    let mut output = String::new();
    let mut last_separator = false;
    for character in stem.chars() {
        let lowered = character.to_ascii_lowercase();
        if lowered.is_ascii_lowercase()
            || lowered.is_ascii_digit()
            || matches!(lowered, '.' | '_' | '-')
        {
            output.push(lowered);
            last_separator = false;
        } else if !last_separator {
            output.push('-');
            last_separator = true;
        }
    }
    while output.contains("..") {
        output = output.replace("..", "-");
    }
    let trimmed = output.trim_matches(|character| matches!(character, '-' | '.' | '_'));
    let mut candidate = if trimmed.is_empty() {
        "app".to_string()
    } else {
        trimmed.to_string()
    };
    if candidate.len() > 64 {
        candidate.truncate(64);
        candidate = candidate.trim_end_matches(['.', '-', '_']).to_string();
    }
    if candidate.is_empty() {
        candidate = "app".to_string();
    }
    if RESERVED.contains(&candidate.as_str()) {
        candidate = format!("app-{}", candidate);
    }
    if !valid_id(&candidate) {
        "app".to_string()
    } else {
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_expected_ids() {
        for id in ["7zip", "wine-11.0-test", "app_1", "a"] {
            assert!(valid_id(id), "{id} devrait être valide");
        }
    }

    #[test]
    fn rejects_unsafe_ids() {
        for id in [
            "",
            "..",
            "a..b",
            "../evil",
            "a/b",
            "a\\b",
            "Wine",
            "-wine",
            ".hidden",
            "trailing.",
            "con",
            "com1",
            &"a".repeat(65),
            "a b",
        ] {
            assert!(!valid_id(id), "{id:?} devrait être refusé");
        }
    }

    #[test]
    fn suggests_from_installers() {
        assert_eq!(suggest_app_id(Path::new("7z2602-x64.exe")), "7z2602-x64");
        assert_eq!(
            suggest_app_id(Path::new("Mon App (x64)!.exe")),
            "mon-app-x64"
        );
        assert_eq!(suggest_app_id(Path::new("...exe")), "app");
        assert_eq!(suggest_app_id(Path::new("CON.exe")), "app-con");
        let long = format!("{}.exe", "A".repeat(100));
        let suggested = suggest_app_id(Path::new(&long));
        assert!(valid_id(&suggested));
        assert!(suggested.len() <= 64);
    }
}
