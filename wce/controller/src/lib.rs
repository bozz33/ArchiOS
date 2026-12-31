//! WCE Controller — première tranche W1 du contrôleur de compatibilité
//! Windows d'ArchiOS. Voir `wce/controller/README.md` pour le périmètre exact
//! et les limites.

pub mod apps;
pub mod cli;
pub mod doctor;
pub mod error;
pub mod ids;
pub mod json;
pub mod lock;
pub mod log;
pub mod manifest;
pub mod manifest_gen;
pub mod recover;
pub mod runtime;
pub mod sha256;
pub mod store;
pub mod util;
