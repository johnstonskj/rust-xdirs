use std::{
    collections::BTreeMap,
    env::home_dir,
    error::Error,
    fmt::{Display, Formatter, Result as FmtResult},
    fs, io,
    io::BufRead as _,
    path::{Path, PathBuf},
};

pub fn load_xdg_base_dirs() -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_xdg_base_dirs_into(BTreeMap::default())
}

pub fn load_xdg_base_dirs_from(directory: &Path) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_xdg_base_dirs_from_into(directory, BTreeMap::default())
}

pub fn load_xdg_base_dirs_into(
    map: BTreeMap<String, PathBuf>,
) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_xdg_base_dirs_from_into(&home_dir().map(|p| p.join(".config")).unwrap(), map)
}

pub fn load_xdg_base_dirs_from_into(
    directory: &Path,
    mut map: BTreeMap<String, PathBuf>,
) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    parse_dirs_file(directory, XdgFile::Base, &mut map)?;
    Ok(map)
}

pub fn load_xdg_user_dirs() -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_xdg_user_dirs_into(BTreeMap::default())
}

pub fn load_xdg_user_dirs_from(directory: &Path) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_xdg_user_dirs_from_into(directory, BTreeMap::default())
}

pub fn load_xdg_user_dirs_into(
    map: BTreeMap<String, PathBuf>,
) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_xdg_user_dirs_from_into(&home_dir().map(|p| p.join(".config")).unwrap(), map)
}

pub fn load_xdg_user_dirs_from_into(
    directory: &Path,
    mut map: BTreeMap<String, PathBuf>,
) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    parse_dirs_file(directory, XdgFile::User, &mut map)?;
    Ok(map)
}

pub fn load_all_xdg_dirs() -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_all_xdg_dirs_into(BTreeMap::default())
}

pub fn load_all_xdg_dirs_from(directory: &Path) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_all_xdg_dirs_from_into(directory, BTreeMap::default())
}

pub fn load_all_xdg_dirs_into(
    map: BTreeMap<String, PathBuf>,
) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    load_all_xdg_dirs_from_into(&home_dir().map(|p| p.join(".config")).unwrap(), map)
}

pub fn load_all_xdg_dirs_from_into(
    directory: &Path,
    mut map: BTreeMap<String, PathBuf>,
) -> Result<BTreeMap<String, PathBuf>, XdgError> {
    parse_dirs_file(directory, XdgFile::Base, &mut map)?;
    parse_dirs_file(directory, XdgFile::User, &mut map)?;
    Ok(map)
}

#[derive(Clone, Debug, PartialEq)]
pub enum XdgError {
    NoHomeDir,
    NoDirFile(XdgFile),
    ReadFile(io::ErrorKind),
    UnknownKey(XdgFile, usize, String),
    InvalidKey(XdgFile, usize, String),
    InvalidPath(XdgFile, usize, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XdgFile {
    Base,
    User,
}

impl Display for XdgError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::NoHomeDir => "No home directory found.".to_string(),
            Self::NoDirFile(file) => format!("No file named `{file}` found."),
            Self::ReadFile(kind) => format!("Failed to read file, I/O error reported: {kind}"),
            Self::UnknownKey(file, line, key) => {
                format!("Unknown key `{key} found in file `{file}:{line}`.")
            }
            Self::InvalidKey(file, line, key) => {
                format!("Invalid, or badly-formed key `{key} found in file `{file}:{line}`.")
            }
            Self::InvalidPath(file, line, path) => {
                format!("Invalid, or badly-formed path `{path} found in file `{file}:{line}`.")
            }
        }
        .fmt(f)
    }
}

impl Error for XdgError {}

impl Display for XdgFile {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Base => "base-dirs.dirs",
            Self::User => "user-dirs.dirs",
        }
        .fmt(f)
    }
}

fn parse_dirs_file(
    directory: &Path,
    file: XdgFile,
    map: &mut BTreeMap<String, PathBuf>,
) -> Result<(), XdgError> {
    let home = home_dir().ok_or(XdgError::NoHomeDir)?;
    let file_name = directory.join(file.to_string());
    file_name.is_file().ok_or(XdgError::NoDirFile(file))?;
    let fh = fs::OpenOptions::new()
        .read(true)
        .open(&file_name)
        .map_err(|e| XdgError::ReadFile(e.kind()))?;
    let reader = io::BufReader::new(fh);

    for (number, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| XdgError::ReadFile(e.kind()))?;
        // comment and whitespace handling.
        if let Some((line, _)) = line.split_once('#') {
            line.trim()
        } else {
            line.trim()
        };

        if let Some((key, path)) = line.split_once('=') {
            let key = key.trim();
            if let Some(_) = key.strip_prefix("XDG_")
                && key.chars().all(|c| c.is_ascii_uppercase() || c == '_')
            {
                let path = path.trim();
                let path = if path.starts_with('"') && path.ends_with('"') {
                    let mut unescaped: Vec<u8> = Vec::with_capacity(path.len());
                    let mut i = path.as_bytes().iter().cloned();

                    while let Some(b) = i.next() {
                        if b == b'\\' {
                            if let Some(b) = i.next() {
                                if [b'$', b'\\', b'"', b'\'', b'\n'].contains(&b) {
                                    unescaped.push(b);
                                }
                            }
                        } else {
                            unescaped.push(b);
                        }
                    }

                    path
                } else {
                    path
                };
                let path = if path == "$HOME" || path == "$HOME/" {
                    // According to https://www.freedesktop.org/wiki/Software/xdg-user-dirs/
                    // "To disable a directory, point it to the homedir", so we ignore any such
                    // entry.
                    continue;
                } else if path.starts_with("$HOME/") {
                    home.join(&path[b"$HOME/".len()..])
                } else if path.starts_with("/") {
                    PathBuf::from(path)
                } else {
                    return Err(XdgError::InvalidPath(file, number, path.to_string()));
                };
                map.insert(key.to_string(), path);
            } else {
                return Err(XdgError::InvalidKey(file, number, key.to_string()));
            }
        } else {
            panic!()
        }
    }
    Ok(())
}
