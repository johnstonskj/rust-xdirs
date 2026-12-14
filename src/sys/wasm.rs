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
