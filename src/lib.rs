use std::fmt;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

pub const MAX_HOPS: usize = 40;

#[derive(Debug)]
pub enum ResolveError {
    Io { path: PathBuf, source: io::Error },
    Cycle { chain: Vec<PathBuf> },
    TooManyHops { chain: Vec<PathBuf> },
}

impl fmt::Display for ResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolveError::Io { path, source } => {
                write!(f, "{}: {}", path.display(), source)
            }
            ResolveError::Cycle { chain } => {
                write!(f, "cycle detected: {}", display_chain(chain))
            }
            ResolveError::TooManyHops { chain } => {
                write!(
                    f,
                    "too many hops ({}): {}",
                    chain.len(),
                    display_chain(chain)
                )
            }
        }
    }
}

impl std::error::Error for ResolveError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub requested: PathBuf,
    pub final_path: PathBuf,
    pub hops: Vec<PathBuf>,
}

pub fn resolve_chain(path: &Path) -> Result<Resolution, ResolveError> {
    let requested = absolute(path)?;
    let mut current = normalize_lexical(&requested);
    let mut hops = Vec::new();

    loop {
        if hops.contains(&current) {
            let mut chain = hops.clone();
            chain.push(current);
            return Err(ResolveError::Cycle { chain });
        }
        if hops.len() >= MAX_HOPS {
            return Err(ResolveError::TooManyHops { chain: hops });
        }

        let metadata = fs::symlink_metadata(&current).map_err(|source| ResolveError::Io {
            path: current.clone(),
            source,
        })?;

        if !metadata.file_type().is_symlink() {
            return Ok(Resolution {
                requested,
                final_path: current,
                hops,
            });
        }

        hops.push(current.clone());
        let target = fs::read_link(&current).map_err(|source| ResolveError::Io {
            path: current.clone(),
            source,
        })?;
        current = normalize_lexical(&if target.is_absolute() {
            target
        } else {
            current
                .parent()
                .unwrap_or_else(|| Path::new("/"))
                .join(target)
        });
    }
}

fn absolute(path: &Path) -> Result<PathBuf, ResolveError> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let cwd = std::env::current_dir().map_err(|source| ResolveError::Io {
        path: PathBuf::from("."),
        source,
    })?;
    Ok(cwd.join(path))
}

pub fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => out.push(prefix.as_os_str()),
            Component::RootDir => out.push(Component::RootDir.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                let last = out.components().next_back();
                if matches!(last, Some(Component::Normal(_))) {
                    out.pop();
                } else if !out.has_root() {
                    out.push(Component::ParentDir.as_os_str());
                }
            }
            Component::Normal(part) => out.push(part),
        }
    }
    out
}

pub fn display_chain(chain: &[PathBuf]) -> String {
    chain
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(" -> ")
}
