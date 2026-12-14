use std::path::PathBuf;

pub(crate) fn cache_home() -> Option<PathBuf> {
    None
}

pub(crate) fn config_home() -> Option<PathBuf> {
    None
}

pub(crate) fn data_home() -> Option<PathBuf> {
    None
}

pub(crate) fn state_home() -> Option<PathBuf> {
    None
}

pub(crate) fn runtime_dir() -> Option<PathBuf> {
    None
}

pub(crate) fn data_dirs() -> Option<PathBuf> {
    None
}

pub(crate) fn config_dirs() -> Option<PathBuf> {
    None
}

pub(crate) fn local_bin_home() -> Option<PathBuf> {
    None
}

pub(crate) fn local_lib_home() -> Option<PathBuf> {
    None
}

pub(crate) fn desktop_dir() -> Option<PathBuf> {
    None
}

pub(crate) fn documents_dir() -> Option<PathBuf> {
    None
}

pub(crate) fn download_dir() -> Option<PathBuf> {
    None
}

pub(crate) fn music_dir() -> Option<PathBuf> {
    None
}

pub(crate) fn pictures_dir() -> Option<PathBuf> {
    None
}

pub(crate) fn public_share_dir() -> Option<PathBuf> {
    None
}

pub(crate) fn templates_dir() -> Option<PathBuf> {
    None
}

// ---------------------------------------------------------------------------
// Public Functions >> Platform Extensions
// ---------------------------------------------------------------------------

#[inline(always)]
pub(crate) fn videos_dir() -> Option<PathBuf> {
    None
}

#[inline(always)]
pub(crate) fn favorites_dir() -> Option<PathBuf> {
    None
}

#[inline(always)]
pub(crate) fn fonts_dir() -> Option<PathBuf> {
    None
}

// ---------------------------------------------------------------------------
// Public Functions >> Apps
// ---------------------------------------------------------------------------

#[inline(always)]
pub(crate) fn application_dir() -> Option<PathBuf> {
    None
}

#[inline(always)]
pub(crate) fn application_shared_dir() -> Option<PathBuf> {
    None
}

#[inline(always)]
pub(crate) fn user_application_dir() -> Option<PathBuf> {
    None
}

// ------------------------------------------------------------------------------------------------
// Unit Tests
// ------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use std::{env::home_dir, path::PathBuf};

    fn test_user_dir(dir: PathBuf, suffix: &str) {
        assert_eq!(
            dir.to_string_lossy().to_string(),
            format!(
                "{}\\{}",
                home_dir().unwrap().to_string_lossy().to_string(),
                suffix
            )
        )
    }

    fn test_dir(dir: PathBuf, path: &str) {
        assert_eq!(
            dir.to_string_lossy().to_string(),
            format!("{}\\{}", std::env::var("SystemDrive").unwrap(), path)
        )
    }

    fn test_dir_is_none(dir: Option<PathBuf>) {
        assert!(dir.is_none())
    }

    // --------------------------------------------------------------------------------------------

    #[test]
    fn test_application_dir() {
        test_dir(crate::application_dir().unwrap(), "Program Files");
    }

    #[test]
    fn test_application_shared_dir() {
        test_dir(
            crate::application_shared_dir().unwrap(),
            "Program Files\\Common Files",
        );
    }

    #[test]
    fn test_user_application_dir() {
        test_dir_is_none(crate::user_application_dir());
    }

    // --------------------------------------------------------------------------------------------

    #[test]
    fn test_app_container_dir_for() {
        test_dir_is_none(crate::app_container_dir_for("Chrome"));
    }

    #[test]
    fn test_app_container_executable_dir_for() {
        test_dir_is_none(crate::app_container_executable_dir_for("Chrome"));
    }

    #[test]
    fn test_user_app_container_dir_for() {
        test_dir_is_none(crate::user_app_container_dir_for("Chrome"));
    }

    #[test]
    fn test_user_app_container_executable_dir_for() {
        test_dir_is_none(crate::user_app_container_executable_dir_for("Chrome"));
    }

    // --------------------------------------------------------------------------------------------

    #[test]
    fn test_cache_dir() {
        test_user_dir(crate::cache_dir().unwrap(), "AppData\\Local");
    }

    #[test]
    fn test_cache_dir_for() {
        test_user_dir(
            crate::cache_dir_for("Chrome").unwrap(),
            "AppData\\Local\\Chrome\\Cache",
        );
    }

    #[test]
    fn test_config_dir() {
        test_user_dir(crate::config_dir().unwrap(), "AppData\\Roaming");
    }

    #[test]
    fn test_config_dir_for() {
        test_user_dir(
            crate::config_dir_for("Chrome").unwrap(),
            "AppData\\Roaming\\Chrome",
        );
    }

    #[test]
    fn test_data_dir() {
        test_user_dir(crate::data_dir().unwrap(), "AppData\\Roaming");
    }

    #[test]
    fn test_data_dir_for() {
        test_user_dir(
            crate::data_dir_for("Chrome").unwrap(),
            "AppData\\Roaming\\Chrome",
        );
    }

    #[test]
    fn test_data_local_dir() {
        test_user_dir(crate::data_local_dir().unwrap(), "AppData\\Local");
    }

    #[test]
    fn test_data_local_dir_for() {
        test_user_dir(
            crate::data_local_dir_for("Chrome").unwrap(),
            "AppData\\Local\\Chrome",
        );
    }

    #[test]
    fn test_favorites_dir() {
        test_user_dir(crate::favorites_dir().unwrap(), "Favorites");
    }

    #[test]
    fn test_favorites_dir_for() {
        test_user_dir(
            crate::favorites_dir_for("Chrome").unwrap(),
            "Favorites\\Chrome",
        );
    }

    #[test]
    fn test_log_dir() {
        test_user_dir(crate::log_dir().unwrap(), "AppData\\Local\\Logs");
    }

    #[test]
    fn test_log_dir_for() {
        test_user_dir(
            crate::log_dir_for("Chrome").unwrap(),
            "AppData\\Local\\Logs\\Chrome",
        );
    }

    #[test]
    fn test_preference_dir() {
        test_user_dir(crate::preference_dir().unwrap(), "AppData\\Roaming");
    }

    #[test]
    fn test_preference_dir_for() {
        test_user_dir(
            crate::preference_dir_for("Chrome").unwrap(),
            "AppData\\Roaming\\Chrome",
        );
    }

    #[test]
    fn test_template_dir() {
        test_user_dir(
            crate::template_dir().unwrap(),
            "AppData\\Roaming\\Microsoft\\Windows\\Templates",
        );
    }

    #[test]
    fn test_template_dir_for() {
        test_user_dir(
            crate::template_dir_for("Chrome").unwrap(),
            "AppData\\Roaming\\Microsoft\\Windows\\Templates\\Chrome",
        );
    }
}
