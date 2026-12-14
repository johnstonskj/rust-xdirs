//!
//! Additional functions for application paths, based on [dirs-next](https://crates.io/crates/dirs-next).
//!
//!
//! | Module        | Function              | Is Extension  | Has For Form  |
//! | ------------- | --------------------- | ------------- | ------------- |
//! | `base`        | `cache_home`          | No            | Yes           |
//! | `base`        | `config_home`         | No            | Yes           |
//! | `base`        | `data_home`           | No            | Yes           |
//! | `base`        | `state_home`          | No            | Yes           |
//! | `base`        | `runtime_dir`         | No            | Yes           |
//! | `base`        | `config_dirs`         | No            | No            |
//! | `base`        | `data_dirs`           | No            | No            |
//! | `base_ext`    | `local_bin_home`      | Yes           | Yes           |
//! | `base_ext`    | `local_lib_home`      | Yes           | Yes           |
//! | `user`        | `desktop_dir`         | No            | No            |
//! | `user`        | `documents_dir`       | No            | Yes           |
//! | `user`        | `download_dir`        | No            | No            |
//! | `user`        | `music_dir`           | No            | Yes           |
//! | `user`        | `pictures_dir`        | No            | Yes           |
//! | `user`        | `public_share_dir`    | No            | Yes           |
//! | `user`        | `videos_dir`          | No            | Yes           |
//! | `user_ext`    | `favorites_dir`       | Yes           | Yes           |
//! | `user_ext`    | `fonts_dir`           | Yes           | No            |
//! | `apps`        | `application_dir`     | Yes           | No            |
//! | `apps`        | `user_application_dir`| Yes           | No            |
//!
//! This crate extends the set of paths used by an application to store data and configuration. It
//! compliments functions such as `cache_dir`, `config_dir`, and `data_dir` with versions with a
//! suffix `_for` that take an application name. It is not the case that for all of such paths it
//! is safe to append an application name to the generic path, so these additional functions will
//! ensure the correct construction of the application-specific path.
//!
//! Additionally the following may be used to determine the location for installed applications.
//!
//! * [`application_dir`](fn.application_dir.html)
//! * [`application_shared_dir`](fn.application_shared_dir.html)
//! * [`user_application_dir`](fn.user_application_dir.html)
//!
//! Finally, for systems that support a notion of an application container or bundle, the following
//! will provide the location to these directories. Currently these only provide values on macOS.
//!
//! * [`app_container_dir_for`](fn.app_container_dir_for.html)
//! * [`app_container_executable_dir_for`](fn.app_container_executable_dir_for.html)
//! * [`user_app_container_dir_for`](fn.user_app_container_dir_for.html)
//! * [`user_app_container_executable_dir_for`](fn.user_app_container_executable_dir_for.html)
//!
//! As is the case for dirs-next, this library provides the location of these directories by leveraging
//! the mechanisms defined by
//!
//! * the [XDG base directory](https://standards.freedesktop.org/basedir-spec/basedir-spec-latest.html) and the [XDG user directory](https://www.freedesktop.org/wiki/Software/xdg-user-dirs/) specifications on Linux,
//! * the [Known Folder](https://msdn.microsoft.com/en-us/library/windows/desktop/bb776911(v=vs.85).aspx) system on Windows, and
//! * the [Standard Directories](https://developer.apple.com/library/content/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileSystemOverview/FileSystemOverview.html#//apple_ref/doc/uid/TP40010672-CH2-SW6) on macOS.
//!
//! # Example
//!
//! ```rust
//! use xdirs::{apps::application_dir, base::config_home_for, base::runtime_dir_for};
//!
//! const APP_NAME: &str = env!("CARGO_PKG_NAME");
//!
//! let where_is_my_app_installed = application_dir();
//! let where_do_i_read_my_config = config_home_for(APP_NAME);
//! let where_do_i_write_log_files = runtime_dir_for(APP_NAME);
//! ```
//!

#[cfg(unix)]
use nix::unistd::geteuid;
#[cfg(not(any(windows, target_family = "wasm")))]
use std::env::home_dir;
use std::{
    env::{VarError, var},
    path::PathBuf,
};

// ---------------------------------------------------------------------------
// Global Macros
// ---------------------------------------------------------------------------

macro_rules! xdg_function {
    (
        $( $fn_doc:literal )?
        $fn_name:ident
    ) => {
        $( #[doc = $fn_doc] )?
        #[inline]
        pub fn $fn_name() -> Option<::std::path::PathBuf> {
            $crate::sys::$fn_name()
        }
    };
    (
        $( $fn_doc:literal )?
        $fn_name:ident, $var_name:ident
    ) => {
        $( #[doc = $fn_doc] )?
        #[inline]
        pub fn $fn_name() -> Option<::std::path::PathBuf> {
            $crate::xdg_env($var_name).or_else($crate::sys::$fn_name)
        }
    };
    (
        $( $fn_doc:literal )?
        $fn_name:ident, $var_name:ident, $default_value:expr
    ) => {
        $( #[doc = $fn_doc] )?
        #[inline]
        pub fn $fn_name() -> Option<::std::path::PathBuf> {
            $crate::xdg_env($var_name)
                .or_else($crate::sys::$fn_name)
                .or_else(|| Some($crate::xdg_default($default_value)))
        }
    };
    (
        $( $fn_doc:literal )?
        $for_fn_name:ident => $fn_name:path
    ) => {
        $( #[doc = $fn_doc] )?
        #[inline(always)]
        pub fn $for_fn_name(app: &str) -> Option<::std::path::PathBuf> {
            $fn_name().map(|path| path.join(app))
        }
    };
}

// ---------------------------------------------------------------------------
// Public Modules
// ---------------------------------------------------------------------------

pub mod xdg;

/// XDG Base Directories
pub mod base {
    // -----------------------------------------------------------------------
    // Environment Variable Names
    // -----------------------------------------------------------------------

    /// The name of the environment variable that specifies the user's cache directory.
    pub const VAR_CACHE_HOME_NAME: &str = "XDG_CACHE_HOME";
    /// The name of the environment variable that specifies the user's config directory.
    pub const VAR_CONFIG_HOME_NAME: &str = "XDG_CONFIG_HOME";
    /// The name of the environment variable that specifies the user's data directory.
    pub const VAR_DATA_HOME_NAME: &str = "XDG_DATA_HOME";
    /// The name of the environment variable that specifies the user's state directory.
    pub const VAR_STATE_HOME_NAME: &str = "XDG_STATE_HOME";
    /// The name of the environment variable that specifies the user's runtime directory.
    pub const VAR_RUNTIME_DIR_NAME: &str = "XDG_RUNTIME_DIR";
    /// The name of the environment variable that specifies the system config directories.
    pub const VAR_CONFIG_DIRS_NAME: &str = "XDG_CONFIG_DIRS";
    /// The name of the environment variable that specifies the system data directories.
    pub const VAR_DATA_DIRS_NAME: &str = "XDG_DATA_DIRS";

    // -----------------------------------------------------------------------
    // Public Functions
    // -----------------------------------------------------------------------

    xdg_function!(
        r#"Return the path to the user's cache directory, if known.

> `$XDG_CACHE_HOME` defines the base directory relative to which user-specific non-essential data
> files should be stored. If `$XDG_CACHE_HOME` is either not set or empty, a default equal to
> `$HOME/.cache` should be used.

The path is determined by the `XDG_CACHE_HOME` environment variable."#
        cache_home, VAR_CACHE_HOME_NAME
    );
    xdg_function!(
        r#"Return the path to the user's cache directory for the given app, if known.
        
This relies on the corresponding base directory for the user, as returned by [`cache_home()`]."#
        cache_home_for => crate::base::cache_home
    );

    xdg_function!(
        r#"Return the path to the user's config directory, if known.

> `$XDG_CONFIG_HOME` defines the base directory relative to which user-specific configuration files
> should be stored. If `$XDG_CONFIG_HOME` is either not set or empty, a default equal to
> `$HOME/.config` should be used.

The path is determined by the `XDG_CONFIG_HOME` environment variable."#
        config_home, VAR_CONFIG_HOME_NAME
    );
    xdg_function!(
        r#"Return the path to the user's config directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`config_home()`]."#
        config_home_for => crate::base::config_home
    );

    xdg_function!(
        r#"Return the path to the user's data directory, if known.

> `$XDG_DATA_HOME` defines the base directory relative to which user-specific data files should
> be stored. If `$XDG_DATA_HOME` is either not set or empty, a default equal to `$HOME/.local/share`
> should be used.

The path is determined by the `XDG_DATA_HOME` environment variable."#
        data_home, VAR_DATA_HOME_NAME
    );
    xdg_function!(
        r#"Return the path to the user's data directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`data_home()`]."#
        data_home_for => crate::base::data_home
    );

    xdg_function!(
        r#"Return the path to the user's state directory, if known.

> `$XDG_STATE_HOME` defines the base directory relative to which user-specific state files should be
> stored. If `$XDG_STATE_HOME` is either not set or empty, a default equal to `$HOME/.local/state`
> should be used.
>
> The `$XDG_STATE_HOME` contains state data that should persist between (application) restarts, but
> that is not important or portable enough to the user that it should be stored in `$XDG_DATA_HOME`.
> It may contain:
>
> * actions history (logs, history, recently used files, …)
> * current state of the application that can be reused on a restart (view, layout, open files,
>   undo history, …)

The path is determined by the `XDG_STATE_HOME` environment variable."#
        state_home, VAR_STATE_HOME_NAME
    );
    xdg_function!(
        r#"Return the path to the user's state directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`state_home()`]."#
        state_home_for => crate::base::state_home
    );

    xdg_function!(
        r#"Return the path to the user's runtime directory, if known.

> `$XDG_RUNTIME_DIR` defines the base directory relative to which user-specific non-essential
> runtime files and other file objects (such as sockets, named pipes, ...) should be stored. The
> directory MUST be owned by the user, and they MUST be the only one having read and write access to
> it. Its Unix access mode MUST be 0700.
>
> The lifetime of the directory MUST be bound to the user being logged in. It MUST be created when
> the user first logs in and if the user fully logs out the directory MUST be removed. If the user
> logs in more than once they should get pointed to the same directory, and it is mandatory that the
> directory continues to exist from their first login to their last logout on the system, and not
> removed in between. Files in the directory MUST not survive reboot or a full logout/login cycle.
>
> The directory MUST be on a local file system and not shared with any other system. The directory
> MUST be fully-featured by the standards of the operating system. More specifically, on Unix-like
> operating systems AF_UNIX sockets, symbolic links, hard links, proper permissions, file locking,
> sparse files, memory mapping, file change notifications, a reliable hard link count must be
> supported, and no restrictions on the file name character set should be imposed. Files in this
> directory MAY be subjected to periodic clean-up. To ensure that your files are not removed, they
> should have their access time timestamp modified at least once every 6 hours of monotonic time or
> the 'sticky' bit should be set on the file.
>
> If `$XDG_RUNTIME_DIR` is not set applications should fall back to a replacement directory with
> similar capabilities and print a warning message. Applications should use this directory for
> communication and synchronization purposes and should not place larger files in it, since it might
> reside in runtime memory and cannot necessarily be swapped out to disk.

The path is determined by the `XDG_RUNTIME_DIR` environment variable."#
        runtime_dir, VAR_RUNTIME_DIR_NAME
    );
    xdg_function!(
        r#"Return the path to the user's runtime directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`runtime_dir()`]."#
        runtime_dir_for => crate::base::runtime_dir
    );

    xdg_function!(
        r#"Return an array of all data directories.

> `$XDG_DATA_DIRS` defines the preference-ordered set of base directories to search for data files
> in addition to the `$XDG_DATA_HOME` base directory. The directories in `$XDG_DATA_DIRS` should be
> separated with the separator used for `$PATH` on the platform (typically this is a colon `:`).
>
> If `$XDG_DATA_DIRS` is either not set or empty, a value equal to `/usr/local/share/:/usr/share/`
> should be used.

The array is determined by the `XDG_DATA_DIRS` environment variable,."#
        data_dirs, VAR_DATA_DIRS_NAME
    );

    xdg_function!(
        r#"Return an array of all config directories.

> `$XDG_CONFIG_DIRS` defines the preference-ordered set of base directories to search for
> configuration files in addition to the $XDG_CONFIG_HOME base directory. The directories in
> `$XDG_CONFIG_DIRS` should be separated with the separator used for `$PATH` on the platform
> (typically this is a colon `:`).
>
> If `$XDG_CONFIG_DIRS` is either not set or empty, a value equal to `/etc/xdg` should be used.

The array is determined by the `XDG_CONFIG_DIRS` environment variable."#
        config_dirs, VAR_CONFIG_DIRS_NAME
    );
}

/// XDG Base Extension Directories
pub mod base_ext {
    // -----------------------------------------------------------------------
    // Environment Variable Names
    // -----------------------------------------------------------------------

    /// The name of the environment variable that specifies the user's local binary directory.
    pub const VAR_LOCAL_BIN_HOME_NAME: &str = "XDG_LOCAL_BIN_HOME";

    /// The name of the environment variable that specifies the user's local library directory.
    pub const VAR_LOCAL_LIB_HOME_NAME: &str = "XDG_LOCAL_LIB_HOME";

    // -----------------------------------------------------------------------
    // Public Functions
    // -----------------------------------------------------------------------

    xdg_function!(
        r#"Return the path to the user's local bin directory, if known.

> User-specific executable files may be stored in `$HOME/.local/bin`. Distributions should ensure
> this directory shows up in the UNIX `$PATH` environment variable, at an appropriate place.
>
> Since `$HOME` might be shared between systems of different architectures, installing compiled
> binaries to `$HOME/.local/bin` could cause problems when used on systems of differing
> architectures. This is often not a problem, but the fact that `$HOME` becomes partially
> architecture-specific if compiled binaries are placed in it should be kept in mind.

The path is determined by the `XDG_LOCAL_BIN_HOME` environment variable."#
        local_bin_home
    );

    xdg_function!(
        r#"Return the path to the user's local lib directory, if known.

The path is determined by the `XDG_LOCAL_LIB_HOME` environment variable."#
        local_lib_home
    );
    xdg_function!(
        r#"Return the path to the user's local lib directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`local_lib_home()`]."#
        local_lib_home_for => crate::base_ext::local_lib_home
    );
}

/// XDG User Directories
pub mod user {
    // -----------------------------------------------------------------------
    // Environment Variable Names
    // -----------------------------------------------------------------------

    /// The name of the environment variable that specifies the user's desktop directory.
    pub const VAR_DESKTOP_DIR_NAME: &str = "XDG_DESKTOP_DIR";
    /// The name of the environment variable that specifies the user's documents directory.
    pub const VAR_DOCUMENTS_DIR_NAME: &str = "XDG_DOCUMENTS_DIR";
    /// The name of the environment variable that specifies the user's download directory.
    pub const VAR_DOWNLOAD_DIR_NAME: &str = "XDG_DOWNLOAD_DIR";
    /// The name of the environment variable that specifies the user's music directory.
    pub const VAR_MUSIC_DIR_NAME: &str = "XDG_MUSIC_DIR";
    /// The name of the environment variable that specifies the user's pictures directory.
    pub const VAR_PICTURES_DIR_NAME: &str = "XDG_PICTURES_DIR";
    /// The name of the environment variable that specifies the user's public share directory.
    pub const VAR_PUBLICSHARE_DIR_NAME: &str = "XDG_PUBLICSHARE_DIR";
    /// The name of the environment variable that specifies the user's templates directory.
    pub const VAR_TEMPLATES_DIR_NAME: &str = "XDG_TEMPLATES_DIR";
    /// The name of the environment variable that specifies the user's videos directory.
    pub const VAR_VIDEOS_DIR_NAME: &str = "XDG_VIDEOS_DIR";

    // -----------------------------------------------------------------------
    // Public Functions
    // -----------------------------------------------------------------------

    xdg_function!(
        r#"Return the path to the user's desktop directory, if known.

The path is determined by the `XDG_DESKTOP_DIR` environment variable."#
        desktop_dir, VAR_DESKTOP_DIR_NAME
    );

    xdg_function!(
        r#"Return the path to the user's documents directory, if known.

The path is determined by the `XDG_DOCUMENTS_DIR` environment variable."#
        documents_dir, VAR_DOCUMENTS_DIR_NAME
    );
    xdg_function!(
        r#"Return the path to the user's documents directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`documents_dir()`]."#
        documents_dir_for => crate::user::documents_dir
    );

    xdg_function!(
        r#"Return the path to the user's download directory, if known.

The path is determined by the `XDG_DOWNLOAD_DIR` environment variable."#
        download_dir, VAR_DOWNLOAD_DIR_NAME
    );
    xdg_function!(
        r#"Return the path to the user's music directory, if known.

The path is determined by the `XDG_MUSIC_DIR` environment variable."#
        music_dir, VAR_MUSIC_DIR_NAME
    );
    xdg_function!(
        r#"Return the path to the user's music directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`music_dir()`]."#
        music_dir_for => crate::user::music_dir
    );

    xdg_function!(
        r#"Return the path to the user's pictures directory, if known.

The path is determined by the `XDG_PICTURES_DIR` environment variable."#
        pictures_dir, VAR_PICTURES_DIR_NAME
    );
    xdg_function!(
        r#"Return the path to the user's pictures directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`pictures_dir()`]."#
        pictures_dir_for => crate::user::pictures_dir
    );

    xdg_function!(
        r#"Return the path to the user's public share directory, if known.

The path is determined by the `XDG_PUBLICSHARE_DIR` environment variable."#
        public_share_dir,
        VAR_PUBLICSHARE_DIR_NAME
    );
    xdg_function!(
        r#"Return the path to the user's public share directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`public_share_dir()`]."#
        public_share_dir_for => crate::user::public_share_dir
    );

    xdg_function!(
        r#"Return the path to the user's templates directory, if known.

The path is determined by the `XDG_TEMPLATES_DIR` environment variable."#
        templates_dir, VAR_TEMPLATES_DIR_NAME
    );
    xdg_function!(
        r#"Return the path to the user's templates directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`templates_dir()`]."#
        templates_dir_for => crate::user::templates_dir
    );

    xdg_function!(
        r#"Return the path to the user's videos directory, if known.

The path is determined by the `XDG_VIDEOS_DIR` environment variable."#
        videos_dir, VAR_VIDEOS_DIR_NAME
    );
    xdg_function!(
        r#"Return the path to the user's videos directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`videos_dir()`]."#
        videos_dir_for => crate::user::videos_dir
    );
}

// XDG User Extension Directories
pub mod user_ext {
    // -----------------------------------------------------------------------
    // Environment Variable Names
    // -----------------------------------------------------------------------

    /// The name of the environment variable that specifies the user's favorites directory.
    pub const VAR_FAVORITES_DIR_NAME: &str = "XDG_FAVORITES_DIR";
    /// The name of the environment variable that specifies the user's font directory.
    pub const VAR_FONTS_DIR_NAME: &str = "XDG_FONTS_DIR";

    // -----------------------------------------------------------------------
    // Public Functions
    // -----------------------------------------------------------------------

    xdg_function!(
        r#"Return the path to the user's favorites directory, if known.

The path is determined by the `XDG_FAVORITES_DIR` environment variable."#
        favorites_dir
    );
    xdg_function!(
        r#"Return the path to the user's favorites directory for the given app, if known.

This relies on the corresponding base directory for the user, as returned by [`favorites_dir()`]."#
        favorites_dir_for => crate::user_ext::favorites_dir
    );

    xdg_function!(
        r#"Return the path to the user's fonts directory, if known.

The path is determined by the `XDG_FONTS_DIR` environment variable."#
        fonts_dir
    );
}

/// Non-XDG directories for applications.
pub mod apps {
    use std::path::PathBuf;

    // -----------------------------------------------------------------------
    // Public Functions
    // -----------------------------------------------------------------------

    #[inline(always)]
    pub fn application_dir() -> Option<PathBuf> {
        crate::sys::application_dir()
    }

    #[inline(always)]
    pub fn application_shared_dir() -> Option<PathBuf> {
        crate::sys::application_shared_dir()
    }

    #[inline(always)]
    pub fn user_application_dir() -> Option<PathBuf> {
        crate::sys::user_application_dir()
    }
}

// ---------------------------------------------------------------------------
// Private Functions
// ---------------------------------------------------------------------------

fn xdg_env(var_name: &str) -> Option<PathBuf> {
    match var(var_name) {
        Ok(v) => Some(PathBuf::from(v)),
        Err(VarError::NotPresent) => None,
        Err(VarError::NotUnicode(_)) => panic!("Environment variable value is not Unicode"),
    }
}

#[cfg(not(any(windows, target_family = "wasm")))]
fn xdg_default(value: &str) -> PathBuf {
    if value.contains('$') {
        let value = value.replace(
            "$HOME",
            &home_dir().unwrap_or_default().display().to_string(),
        );
        #[cfg(unix)]
        let value = value.replace("$UID", &geteuid().to_string());
        PathBuf::from(value)
    } else {
        PathBuf::from(value)
    }
}

// ---------------------------------------------------------------------------
// Private Modules
// ---------------------------------------------------------------------------

mod sys;
