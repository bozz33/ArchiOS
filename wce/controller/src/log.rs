//! Journalisation structurée JSON Lines (un événement par ligne).

use crate::error::{Error, Result};
use crate::json::Json;
use crate::store::Store;
use crate::util::now_unix;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub struct Logger {
    path: PathBuf,
}

impl Logger {
    pub fn new(store: &Store) -> Self {
        Self {
            path: store.logs_dir().join("wce.jsonl"),
        }
    }

    pub fn record(&self, level: &str, event: &str, fields: Json) -> Result<()> {
        let line = Json::obj([
            ("ts", Json::Int(now_unix() as i64)),
            ("level", Json::Str(level.to_string())),
            ("event", Json::Str(event.to_string())),
            ("fields", fields),
        ])
        .to_string_compact();
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|error| {
                Error::io(
                    format!("ouverture du journal {}", self.path.display()),
                    error,
                )
            })?;
        file.write_all(line.as_bytes()).map_err(|error| {
            Error::io(
                format!("écriture du journal {}", self.path.display()),
                error,
            )
        })?;
        file.write_all(b"\n").map_err(|error| {
            Error::io(
                format!("écriture du journal {}", self.path.display()),
                error,
            )
        })?;
        file.sync_data().map_err(|error| {
            Error::io(
                format!("synchronisation du journal {}", self.path.display()),
                error,
            )
        })?;
        Ok(())
    }
}
