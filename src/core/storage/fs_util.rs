use std::fmt::Display;
use std::fs;
use std::path::{Path, PathBuf};

use crate::types::Error;

/// Turn a failed filesystem operation into an `Error` with a
/// `"<context>: <cause>"` message. The context is only built on failure.
pub(crate) trait ErrorContext<T> {
    fn store_context<C: Display>(self, context: impl FnOnce() -> C) -> Result<T, Error>;
    fn file_context<C: Display>(self, context: impl FnOnce() -> C) -> Result<T, Error>;
}

impl<T, E: Display> ErrorContext<T> for Result<T, E> {
    fn store_context<C: Display>(self, context: impl FnOnce() -> C) -> Result<T, Error> {
        self.map_err(|e| Error::StoreCorruption {
            message: contextual(context, e),
        })
    }

    fn file_context<C: Display>(self, context: impl FnOnce() -> C) -> Result<T, Error> {
        self.map_err(|e| Error::FileError {
            message: contextual(context, e),
        })
    }
}

fn contextual<C: Display>(context: impl FnOnce() -> C, cause: impl Display) -> String {
    format!("{}: {cause}", context())
}

pub(crate) fn shell_quote(value: &str) -> Result<String, String> {
    shlex::try_quote(value)
        .map(std::borrow::Cow::into_owned)
        .map_err(|e| format!("value cannot be shell quoted: {e}"))
}

pub(crate) fn shell_quote_path(path: &Path) -> Result<String, String> {
    path.to_str()
        .ok_or_else(|| format!("path is not valid UTF-8: {}", path.display()))
        .and_then(shell_quote)
}

pub(crate) fn escapes_root(path: &Path) -> bool {
    path.is_absolute()
        || path.components().any(|component| {
            matches!(
                component,
                std::path::Component::ParentDir
                    | std::path::Component::RootDir
                    | std::path::Component::Prefix(_)
            )
        })
}

/// Paths of the entries in `dir`, for best-effort scans.
///
/// Opening `dir` must succeed (error: "failed to read <what> '<dir>': ...");
/// individual entries that cannot be read are skipped on purpose.
pub(crate) fn dir_paths(dir: &Path, what: &str) -> Result<impl Iterator<Item = PathBuf>, Error> {
    let entries =
        fs::read_dir(dir).store_context(|| format!("failed to read {what} '{}'", dir.display()))?;
    Ok(entries.filter_map(|entry| entry.ok().map(|entry| entry.path())))
}

/// The final path component as UTF-8, if it has one.
pub(crate) fn file_name_str(path: &Path) -> Option<&str> {
    path.file_name().and_then(|name| name.to_str())
}
