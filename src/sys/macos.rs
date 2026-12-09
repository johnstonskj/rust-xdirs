use crate::xdg_default;
use std::path::PathBuf;

// ---------------------------------------------------------------------------
// Public Functions >> Base
// ---------------------------------------------------------------------------

pub(crate) use super::generic::{
    cache_home, config_dirs, config_home, data_dirs, data_home, runtime_dir, state_home,
};

// ---------------------------------------------------------------------------
// Public Functions >> Base Extensions
// ---------------------------------------------------------------------------

pub(crate) use super::generic::{local_bin_home, local_lib_home};

// ---------------------------------------------------------------------------
// Public Functions >> User
// ---------------------------------------------------------------------------

pub(crate) use super::generic::{
    desktop_dir, documents_dir, download_dir, music_dir, pictures_dir, public_share_dir,
};

#[inline(always)]
pub(crate) fn templates_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Library/Application Support/Templates"))
}

#[inline(always)]
pub(crate) fn videos_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Movies"))
}

// ---------------------------------------------------------------------------
// Public Functions >> User Extensions
// ---------------------------------------------------------------------------

#[inline(always)]
pub(crate) fn favorites_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Library/Application Support/Favorites"))
}

#[inline(always)]
pub(crate) fn fonts_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Library/Fonts"))
}

// ---------------------------------------------------------------------------
// Public Functions >> Apps
// ---------------------------------------------------------------------------

#[inline(always)]
pub(crate) fn application_dir() -> Option<PathBuf> {
    Some(PathBuf::from("/Applications"))
}

#[inline(always)]
pub(crate) fn application_shared_dir() -> Option<PathBuf> {
    Some(PathBuf::from("/Library/Frameworks"))
}

#[inline(always)]
pub(crate) fn user_application_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Applications"))
}

// ------------------------------------------------------------------------------------------------
// Unit Tests
// ------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use std::env::home_dir;
    use std::path::PathBuf;

    fn test_dir(dir: PathBuf, path: &str) {
        assert_eq!(
            dir.display().to_string(),
            if path.starts_with('/') {
                path.to_string()
            } else {
                home_dir()
                    .map(|p| p.join(path).display().to_string())
                    .unwrap()
            }
        )
    }

    // --------------------------------------------------------------------------------------------

    #[test]
    fn test_application_dir() {
        test_dir(super::application_dir().unwrap(), "/Applications");
    }

    #[test]
    fn test_application_shared_dir() {
        test_dir(
            super::application_shared_dir().unwrap(),
            "/Library/Frameworks",
        );
    }

    #[test]
    fn test_user_application_dir() {
        test_dir(super::user_application_dir().unwrap(), "Applications");
    }

    #[test]
    fn test_favorites_dir() {
        test_dir(
            super::favorites_dir().unwrap(),
            "Library/Application Support/Favorites",
        );
    }

    #[test]
    fn test_template_for() {
        test_dir(
            super::templates_dir().unwrap(),
            "Library/Application Support/Templates",
        );
    }
}
