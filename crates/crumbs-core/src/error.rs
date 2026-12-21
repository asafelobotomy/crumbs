use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("I/O error on {}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
    #[error("refusing to use {} as a fake root: not under the temp dir", .0.display())]
    UnsafeRoot(PathBuf),
    #[error("command {program} failed: {message}")]
    Command { program: String, message: String },
    /// A feature that refuses to run in this situation; the message says why.
    #[error("{0}")]
    Unavailable(&'static str),
    /// A file the user named that crumbs will not touch; the message says why.
    #[error("{}: {message}", path.display())]
    File { path: PathBuf, message: String },
    #[error("failed to parse {what}: {message}")]
    Parse { what: String, message: String },
}

/// A failure from one app source, reported alongside partial results.
#[derive(serde::Serialize, Debug, Clone, PartialEq)]
pub struct SourceError {
    pub source: crate::model::SourceKind,
    pub message: String,
}
