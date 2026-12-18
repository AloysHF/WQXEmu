//! Temporary files for atomic state saves.
//!
//! Where `tempfile` is a dependency the real crate is used; the cfg on
//! that dependency (Cargo.toml) and the re-export below must agree, or
//! the browser build - which has no `tempfile` - fails to resolve it. The Vita
//! build cannot take it: `tempfile` >= 3.4 depends on `rustix`, whose libc
//! bindings call `dirfd` unconditionally, and the `libc` crate never declared
//! `dirfd` for newlib targets, so `rustix` does not compile for
//! `armv7-sony-vita-newlibeabihf` (bytecodealliance/rustix#1576). Excluding
//! the dependency for that one target keeps every other platform on the
//! battle-tested crate and confines the substitute to `cfg(target_os = "vita")`.

// The cfg must match the dependency's in Cargo.toml: tempfile is also
// absent on Emscripten, where save.rs's writer is compiled out, so the
// browser build resolves no name here at all.
#[cfg(all(not(target_os = "vita"), not(target_os = "emscripten")))]
pub use tempfile::NamedTempFile;

#[cfg(target_os = "vita")]
pub use vita::NamedTempFile;

/// The Vita's own `NamedTempFile`: a unique file under the directory it was
/// created in, removed on drop unless [`NamedTempFile::persist`] moved it.
/// Compiled on the host under `cfg(test)` as well, so the substitute stays
/// covered by the normal test run.
#[cfg(any(test, target_os = "vita"))]
mod vita {
    use std::fs::{self, File};
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// A [`File`] that deletes its path on drop unless persisted.
    pub struct NamedTempFile {
        file: File,
        path: PathBuf,
    }

    /// The error [`NamedTempFile::persist`] returns when the rename fails;
    /// `error` is the I/O failure, `file` keeps the temporary file alive.
    pub struct PersistError {
        pub error: io::Error,
        // Kept so Drop still removes the temporary file when the caller
        // discards the error; nothing reads it.
        #[allow(dead_code)]
        file: NamedTempFile,
    }

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    impl NamedTempFile {
        /// Create a unique file inside `dir`.
        pub fn new_in<P: AsRef<Path>>(dir: P) -> io::Result<NamedTempFile> {
            let dir = dir.as_ref();
            let pid = std::process::id();
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let mut last_err = None;
            for _ in 0..64 {
                let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
                let path = dir.join(format!("n32tmp-{}-{}-{}", pid, stamp, seq));
                match File::create_new(&path) {
                    Ok(file) => return Ok(NamedTempFile { file, path }),
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => last_err = Some(e),
                    Err(e) => return Err(e),
                }
            }
            Err(last_err.unwrap_or_else(|| {
                io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "could not create a temporary file",
                )
            }))
        }

        /// Borrow the file for writing.
        pub fn as_file_mut(&mut self) -> &mut File {
            &mut self.file
        }

        /// Borrow the file for syncing and reading.
        pub fn as_file(&self) -> &File {
            &self.file
        }

        /// Move the file onto `path`, replacing it, and keep it on failure.
        pub fn persist<P: AsRef<Path>>(self, path: P) -> Result<(), PersistError> {
            let path = path.as_ref();
            match fs::rename(&self.path, path) {
                Ok(()) => Ok(()),
                Err(error) => {
                    // Windows cannot rename over an existing file; the Vita
                    // (newlib) rename replaces it, so this only fires elsewhere.
                    if path.exists() && fs::remove_file(path).is_ok() {
                        match fs::rename(&self.path, path) {
                            Ok(()) => Ok(()),
                            Err(error) => Err(PersistError { error, file: self }),
                        }
                    } else {
                        Err(PersistError { error, file: self })
                    }
                }
            }
        }
    }

    impl Drop for NamedTempFile {
        fn drop(&mut self) {
            // Best effort: a failed cleanup must not panic during unwind.
            let _ = fs::remove_file(&self.path);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::io::Write;

        #[test]
        fn writes_and_cleans_up_on_drop() {
            let dir = std::env::temp_dir();
            let mut t = NamedTempFile::new_in(&dir).unwrap();
            t.as_file_mut().write_all(b"hello").unwrap();
            let path = t.path.clone();
            drop(t);
            assert!(!path.exists());
        }

        #[test]
        fn persist_replaces_the_destination() {
            let dir = std::env::temp_dir();
            let dest = dir.join(format!("n32tmp-dest-{}", std::process::id()));
            let _ = fs::remove_file(&dest);
            fs::write(&dest, b"old").unwrap();

            let mut t = NamedTempFile::new_in(&dir).unwrap();
            t.as_file_mut().write_all(b"new").unwrap();
            t.as_file().sync_all().unwrap();
            t.persist(&dest).map_err(|e| e.error).unwrap();

            assert_eq!(fs::read(&dest).unwrap(), b"new");
            let _ = fs::remove_file(&dest);
        }

        #[test]
        fn persist_keeps_the_file_on_failure() {
            let dir = std::env::temp_dir();
            let dest = dir.join(format!("n32tmp-missing-{}", std::process::id()));
            let missing = dest.join("no-such-dir");
            let mut t = NamedTempFile::new_in(&dir).unwrap();
            t.as_file_mut().write_all(b"x").unwrap();
            let path = t.path.clone();
            let err = t.persist(&missing).unwrap_err();
            assert!(
                err.error.kind() == io::ErrorKind::NotFound
                    || err.error.kind() == io::ErrorKind::Other
            );
            // The failure kept the temporary file; Drop removes it now.
            assert!(path.exists());
        }
    }
}
