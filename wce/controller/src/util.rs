use crate::error::{Error, Result};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NONCE: AtomicU64 = AtomicU64::new(0);

/// Horodatage Unix en secondes (suffisant pour les journaux et enregistrements).
pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Suffixe unique pour noms temporaires (PID + compteur + nanosecondes).
pub fn unique_nonce() -> u64 {
    let counter = NONCE.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.subsec_nanos() as u64)
        .unwrap_or(0);
    (u64::from(std::process::id()) << 32) ^ (nanos << 8) ^ counter
}

/// Écriture atomique : fichier temporaire dans le même répertoire, fsync, rename.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or_else(|| {
        Error::new(format!(
            "chemin sans répertoire parent : {}",
            path.display()
        ))
    })?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| Error::new(format!("nom de fichier invalide : {}", path.display())))?;
    let temporary = parent.join(format!(
        ".{}.tmp-{}-{}",
        name,
        std::process::id(),
        unique_nonce()
    ));
    let write_result = (|| -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|error| Error::io(format!("création de {}", temporary.display()), error))?;
        file.write_all(bytes)
            .map_err(|error| Error::io(format!("écriture de {}", temporary.display()), error))?;
        file.sync_all().map_err(|error| {
            Error::io(format!("synchronisation de {}", temporary.display()), error)
        })?;
        Ok(())
    })();
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    if let Err(error) = fs::rename(&temporary, path) {
        let _ = fs::remove_file(&temporary);
        return Err(Error::io(
            format!("renommage vers {}", path.display()),
            error,
        ));
    }
    sync_dir(parent);
    Ok(())
}

/// Synchronisation best-effort du répertoire parent après rename (POSIX).
pub fn sync_dir(path: &Path) {
    #[cfg(unix)]
    {
        if let Ok(directory) = std::fs::File::open(path) {
            let _ = directory.sync_all();
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}
