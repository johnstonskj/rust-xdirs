#[cfg(not(any(target_arch = "wasm32", windows)))]
mod generic;

#[cfg(not(any(
    target_arch = "wasm32",
    windows,
    target_os = "macos",
    target_os = "ios"
)))]
pub(crate) use generic::*;

#[cfg(any(target_os = "macos", target_os = "ios"))]
mod macos;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) use macos::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub(crate) use windows::*;

#[cfg(target_family = "wasm")]
mod wasm;
#[cfg(target_family = "wasm")]
pub(crate) use wasm::*;
