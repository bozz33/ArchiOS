//! Verrous consultatifs de fichiers, non bloquants, libérés par le système à
//! la fermeture du descripteur ou à la mort du processus (pas de verrou
//! orphelin après un crash).

use crate::error::{Error, Result};
use std::fs::{File, OpenOptions};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockMode {
    Shared,
    Exclusive,
}

pub struct LockGuard {
    file: File,
}

impl LockGuard {
    /// Tente d'acquérir le verrou sans attendre. Retourne `None` s'il est déjà
    /// détenu de manière incompatible par un autre descripteur ou processus.
    pub fn try_acquire(path: &Path, mode: LockMode) -> Result<Option<Self>> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|error| Error::io(format!("ouverture du verrou {}", path.display()), error))?;
        match sys::try_lock(&file, mode)
            .map_err(|error| Error::io(format!("verrouillage de {}", path.display()), error))?
        {
            true => Ok(Some(Self { file })),
            false => Ok(None),
        }
    }
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        sys::unlock(&self.file);
    }
}

#[cfg(unix)]
mod sys {
    use super::LockMode;
    use std::fs::File;
    use std::io;
    use std::os::unix::io::AsRawFd;

    extern "C" {
        fn flock(fd: i32, operation: i32) -> i32;
    }

    const LOCK_SH: i32 = 1;
    const LOCK_EX: i32 = 2;
    const LOCK_NB: i32 = 4;
    const LOCK_UN: i32 = 8;

    pub fn try_lock(file: &File, mode: LockMode) -> io::Result<bool> {
        let operation = match mode {
            LockMode::Shared => LOCK_SH,
            LockMode::Exclusive => LOCK_EX,
        } | LOCK_NB;
        let result = unsafe { flock(file.as_raw_fd(), operation) };
        if result == 0 {
            Ok(true)
        } else {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::WouldBlock {
                Ok(false)
            } else {
                Err(error)
            }
        }
    }

    pub fn unlock(file: &File) {
        let _ = unsafe { flock(file.as_raw_fd(), LOCK_UN) };
    }
}

#[cfg(windows)]
mod sys {
    use super::LockMode;
    use std::ffi::c_void;
    use std::fs::File;
    use std::io;
    use std::os::windows::io::AsRawHandle;

    #[repr(C)]
    struct Overlapped {
        internal: usize,
        internal_high: usize,
        offset: u32,
        offset_high: u32,
        event: *mut c_void,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LockFileEx(
            file: *mut c_void,
            flags: u32,
            reserved: u32,
            bytes_low: u32,
            bytes_high: u32,
            overlapped: *mut Overlapped,
        ) -> i32;
        fn UnlockFileEx(
            file: *mut c_void,
            reserved: u32,
            bytes_low: u32,
            bytes_high: u32,
            overlapped: *mut Overlapped,
        ) -> i32;
    }

    const LOCKFILE_FAIL_IMMEDIATELY: u32 = 0x1;
    const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x2;
    const ERROR_SHARING_VIOLATION: i32 = 32;
    const ERROR_LOCK_VIOLATION: i32 = 33;

    fn zeroed_overlapped() -> Overlapped {
        Overlapped {
            internal: 0,
            internal_high: 0,
            offset: 0,
            offset_high: 0,
            event: std::ptr::null_mut(),
        }
    }

    pub fn try_lock(file: &File, mode: LockMode) -> io::Result<bool> {
        let mut flags = LOCKFILE_FAIL_IMMEDIATELY;
        if mode == LockMode::Exclusive {
            flags |= LOCKFILE_EXCLUSIVE_LOCK;
        }
        let mut overlapped = zeroed_overlapped();
        let result = unsafe { LockFileEx(file.as_raw_handle(), flags, 0, 1, 0, &mut overlapped) };
        if result != 0 {
            Ok(true)
        } else {
            let error = io::Error::last_os_error();
            match error.raw_os_error() {
                Some(ERROR_SHARING_VIOLATION) | Some(ERROR_LOCK_VIOLATION) => Ok(false),
                _ => Err(error),
            }
        }
    }

    pub fn unlock(file: &File) {
        let mut overlapped = zeroed_overlapped();
        let _ = unsafe { UnlockFileEx(file.as_raw_handle(), 0, 1, 0, &mut overlapped) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::unique_nonce;
    use std::fs;

    fn temporary_lock_path() -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "wce-lock-test-{}-{}.lock",
            std::process::id(),
            unique_nonce()
        ))
    }

    #[test]
    fn exclusive_blocks_shared_and_exclusive_until_release() {
        let path = temporary_lock_path();
        let first = LockGuard::try_acquire(&path, LockMode::Exclusive)
            .unwrap()
            .expect("premier verrou exclusif");
        assert!(LockGuard::try_acquire(&path, LockMode::Exclusive)
            .unwrap()
            .is_none());
        assert!(LockGuard::try_acquire(&path, LockMode::Shared)
            .unwrap()
            .is_none());
        drop(first);
        let shared = LockGuard::try_acquire(&path, LockMode::Shared)
            .unwrap()
            .expect("verrou partagé après libération");
        drop(shared);
        assert!(LockGuard::try_acquire(&path, LockMode::Exclusive)
            .unwrap()
            .is_some());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn shared_locks_coexist_but_block_exclusive() {
        let path = temporary_lock_path();
        let first = LockGuard::try_acquire(&path, LockMode::Shared)
            .unwrap()
            .expect("premier verrou partagé");
        let second = LockGuard::try_acquire(&path, LockMode::Shared)
            .unwrap()
            .expect("second verrou partagé");
        assert!(LockGuard::try_acquire(&path, LockMode::Exclusive)
            .unwrap()
            .is_none());
        drop(first);
        assert!(LockGuard::try_acquire(&path, LockMode::Exclusive)
            .unwrap()
            .is_none());
        drop(second);
        assert!(LockGuard::try_acquire(&path, LockMode::Exclusive)
            .unwrap()
            .is_some());
        let _ = fs::remove_file(&path);
    }
}
