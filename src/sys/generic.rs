use crate::xdg_default;
use std::path::PathBuf;

// ---------------------------------------------------------------------------
// Public Functions >> Base
// ---------------------------------------------------------------------------

#[inline(always)]
pub(crate) fn cache_home() -> Option<PathBuf> {
    Some(xdg_default("$HOME/.cache"))
}

#[inline(always)]
pub(crate) fn config_home() -> Option<PathBuf> {
    Some(xdg_default("$HOME/.config"))
}

#[inline(always)]
pub(crate) fn data_home() -> Option<PathBuf> {
    Some(xdg_default("$HOME/.local/share"))
}

#[inline(always)]
pub(crate) fn state_home() -> Option<PathBuf> {
    Some(xdg_default("$HOME/.local/state"))
}

#[inline(always)]
pub(crate) fn runtime_dir() -> Option<PathBuf> {
    Some(xdg_default("/var/run"))
}

#[inline(always)]
pub(crate) fn data_dirs() -> Option<PathBuf> {
    Some(xdg_default("/usr/local/share/:/usr/share/"))
}

#[inline(always)]
pub(crate) fn config_dirs() -> Option<PathBuf> {
    Some(xdg_default("/etc/xdg"))
}

// ---------------------------------------------------------------------------
// Public Functions >> Base Extensions
// ---------------------------------------------------------------------------

pub(crate) fn local_bin_home() -> Option<PathBuf> {
    Some(xdg_default("$HOME/.local/bin"))
}

pub(crate) fn local_lib_home() -> Option<PathBuf> {
    Some(xdg_default("$HOME/.local/lib"))
}

// ---------------------------------------------------------------------------
// Public Functions >> User
// ---------------------------------------------------------------------------

#[inline(always)]
pub(crate) fn desktop_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Desktop"))
}

#[inline(always)]
pub(crate) fn documents_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Documents"))
}

#[inline(always)]
pub(crate) fn download_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Downloads"))
}

#[inline(always)]
pub(crate) fn music_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Music"))
}

#[inline(always)]
pub(crate) fn pictures_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Pictures"))
}

#[inline(always)]
pub(crate) fn public_share_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Public"))
}

#[allow(dead_code)]
#[inline(always)]
pub(crate) fn templates_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Templates"))
}

#[allow(dead_code)]
#[inline(always)]
pub(crate) fn videos_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Videos"))
}

// ---------------------------------------------------------------------------
// Public Functions >> User Extensions
// ---------------------------------------------------------------------------

#[allow(dead_code)]
#[inline(always)]
pub(crate) fn favorites_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Favorites"))
}

#[allow(dead_code)]
#[inline(always)]
pub(crate) fn fonts_dir() -> Option<PathBuf> {
    Some(xdg_default("$HOME/Fonts"))
}

// ---------------------------------------------------------------------------
// Public Functions >> Apps
// ---------------------------------------------------------------------------

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
#[inline(always)]
pub(crate) fn application_dir() -> Option<PathBuf> {
    None
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
#[inline(always)]
pub(crate) fn application_shared_dir() -> Option<PathBuf> {
    None
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
#[inline(always)]
pub(crate) fn user_application_dir() -> Option<PathBuf> {
    None
}

// ------------------------------------------------------------------------------------------------
// Unit Tests
// ------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use std::env::home_dir;
    use std::path::PathBuf;

    fn assert_dir_eq(dir: PathBuf, path: &str) {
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
    fn test_cache_home() {
        assert_dir_eq(super::cache_home().unwrap(), ".cache");
    }

    #[test]
    fn test_cache_home_for() {
        assert_dir_eq(
            crate::base::cache_home_for("cuppa").unwrap(),
            ".cache/cuppa",
        );
    }

    #[test]
    fn test_config_home() {
        assert_dir_eq(super::config_home().unwrap(), ".config");
    }

    #[test]
    fn test_config_home_for() {
        assert_dir_eq(
            crate::base::config_home_for("cuppa").unwrap(),
            ".config/cuppa",
        );
    }

    #[test]
    fn test_data_home() {
        assert_dir_eq(super::data_home().unwrap(), ".local/share");
    }

    #[test]
    fn test_data_home_for() {
        assert_dir_eq(
            crate::base::data_home_for("cuppa").unwrap(),
            ".local/share/cuppa",
        );
    }

    #[test]
    fn test_state_home() {
        assert_dir_eq(super::state_home().unwrap(), ".local/state");
    }
    #[test]
    fn test_state_home_for() {
        assert_dir_eq(
            crate::base::state_home_for("cuppa").unwrap(),
            ".local/state/cuppa",
        );
    }
}
