//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use time::format_description::{FormatItem, parse_borrowed};

use std::path::PathBuf;
use std::sync::{Arc, LazyLock, RwLock};

pub mod icons;
pub mod locale;
pub mod sandbox;
pub mod tools;
pub mod utils;

#[cfg(test)] mod sandbox_test;

/// This macro is used to clone the variables into the closures without the compiler complaining.
///
/// Mainly for use with UI stuff, but you can use it with anything clonable.
#[macro_export]
macro_rules! clone {
    (@param _) => ( _ );
    (@param $x:ident) => ( $x );
    ($($n:ident),+ => move || $body:expr) => (
        {
            $( let $n = $n.clone(); )+
            move || $body
        }
    );
    ($($y:ident $n:ident),+ => move || $body:expr) => (
        {
            $( #[allow(unused_mut)] let mut $n = $n.clone(); )+
            move || $body
        }
    );
    ($($n:ident),+ => move |$($p:tt),+| $body:expr) => (
        {
            $( let $n = $n.clone(); )+
            move |$(clone!(@param $p),)+| $body
        }
    );
    ($($y:ident $n:ident),+ => move |$($p:tt),+| $body:expr) => (
        {
            $( #[allow(unused_mut)] let mut $n = $n.clone(); )+
            move |$(clone!(@param $p),)+| $body
        }
    );
}

/// Path were the stuff used by RPFM (settings, schemas,...) is. In debug mode, we just take the current path
/// (so we don't break debug builds). In Release mode, we take the `.exe` path.
pub static PROGRAM_PATH: LazyLock<PathBuf> = LazyLock::new(|| if cfg!(debug_assertions) {
    std::env::current_dir().unwrap()
} else {
    let mut path = std::env::current_exe().unwrap();
    path.pop();
    path
});

/// Path that contains the extra assets we need, like images.
pub static ASSETS_PATH: LazyLock<PathBuf> = LazyLock::new(|| if cfg!(debug_assertions) {
    PROGRAM_PATH.to_path_buf()
} else {
    // For release builds:
    // - Windows: Same as RFPM exe.
    // - Linux: /usr/share/rpfm, or /app/share if running in a container.
    // - macOS: Contents/Resources in an app bundle, or same as the executable for loose builds.
    if cfg!(target_os = "linux") {
        if std::env::var("container").is_ok() {
            PathBuf::from("/app/share/".to_owned() + &APP_NAME.read().unwrap())
        } else {
            PathBuf::from("/usr/share/".to_owned() + &APP_NAME.read().unwrap())
        }
    } else if cfg!(target_os = "macos") {
        PROGRAM_PATH.parent()
            .map(|contents_path| contents_path.join("Resources"))
            .filter(|resources_path| resources_path.is_dir())
            .unwrap_or_else(|| PROGRAM_PATH.to_path_buf())
    } else {
        PROGRAM_PATH.to_path_buf()
    }
});

/// Formatted date, so we can reuse it instead of re-parsing it on each use.
pub static FULL_DATE_FORMAT: LazyLock<Vec<FormatItem<'static>>> = LazyLock::new(|| parse_borrowed::<1>("[year]-[month]-[day] [hour]:[minute]:[second]").unwrap());
pub static SLASH_DMY_DATE_FORMAT: LazyLock<Vec<FormatItem<'static>>> = LazyLock::new(|| parse_borrowed::<1>("[day]/[month]/[year]").unwrap());
pub static SLASH_MDY_DATE_FORMAT: LazyLock<Vec<FormatItem<'static>>> = LazyLock::new(|| parse_borrowed::<1>("[month]/[day]/[year]").unwrap());

pub static ORG_DOMAIN: LazyLock<Arc<RwLock<String>>> = LazyLock::new(|| Arc::new(RwLock::new(String::from("com"))));
pub static ORG_NAME: LazyLock<Arc<RwLock<String>>> = LazyLock::new(|| Arc::new(RwLock::new(String::from("FrodoWazEre"))));
pub static APP_NAME: LazyLock<Arc<RwLock<String>>> = LazyLock::new(|| Arc::new(RwLock::new(String::from("rpfm"))));

pub const ROOT_NODE_TYPE: i32 = 23;
pub const ROOT_NODE_TYPE_EDITABLE_PACKFILE: i32 = 0;
pub const ROOT_NODE_TYPE_MYMOD_PACKFILE: i32 = 5;
pub const ITEM_PACK_KEY: i32 = 25;
