//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

/*!
Module with all the utility functions, to make our programming lives easier.
!*/

use qt_widgets::QGridLayout;
use qt_widgets::QStatusBar;
use qt_widgets::QVBoxLayout;
use qt_widgets::{QMessageBox, q_message_box::{Icon, StandardButton}};
use qt_widgets::QWidget;

use qt_ui_tools::QUiLoader;

use qt_core::QBox;
use qt_core::QFlags;
use qt_core::QPtr;
use qt_core::QString;
use qt_core::QObject;

use cpp_core::CastInto;
use cpp_core::CppBox;
use cpp_core::CppDeletable;
use cpp_core::DynamicCast;
use cpp_core::Ptr;
use cpp_core::Ref;
use cpp_core::StaticUpcast;

use anyhow::{anyhow, Result};

use log::*;

use std::fmt::Display;
use std::fs::File;
use std::io::{BufReader, Read};
use std::sync::atomic::{AtomicPtr, Ordering};

use crate::ASSETS_PATH;

//----------------------------------------------------------------------------//
//              Utility functions (helpers and stuff like that)
//----------------------------------------------------------------------------//

pub fn atomic_from_cpp_box<T: CppDeletable>(cpp_box: CppBox<T>) -> AtomicPtr<T> {
    AtomicPtr::new(cpp_box.into_raw_ptr())
}

pub fn atomic_from_q_box<T: StaticUpcast<QObject> + CppDeletable>(q_box: QBox<T>) -> AtomicPtr<T> {
    unsafe { AtomicPtr::new(q_box.as_mut_raw_ptr()) }
}

pub fn atomic_from_ptr<T: Sized>(ptr: Ptr<T>) -> AtomicPtr<T> {
    AtomicPtr::new(ptr.as_mut_raw_ptr())
}

/// Loads a raw pointer from `ptr` and wraps it as a Qt `QPtr<T>`.
///
/// # Safety
///
/// The pointer stored in `ptr` must be null or point to a valid, live `T` (as required
/// by `QPtr::from_raw`), and must remain valid for as long as the returned `QPtr<T>` is
/// used.
pub unsafe fn q_ptr_from_atomic<T: Sized + StaticUpcast<QObject>>(ptr: &AtomicPtr<T>) -> QPtr<T> {
    QPtr::from_raw(ptr.load(Ordering::SeqCst))
}

/// Loads a raw pointer from `ptr` and wraps it as a `cpp_core::Ptr<T>`.
///
/// # Safety
///
/// The pointer stored in `ptr` must be null or point to a valid, live `T` (as required
/// by `Ptr::from_raw`), and must remain valid for as long as the returned `Ptr<T>` is
/// used.
pub unsafe fn ptr_from_atomic<T: Sized>(ptr: &AtomicPtr<T>) -> Ptr<T> {
    Ptr::from_raw(ptr.load(Ordering::SeqCst))
}

/// Loads a raw pointer from `ptr` and wraps it as a non-null `cpp_core::Ref<T>`.
///
/// Panics if the pointer stored in `ptr` is null.
///
/// # Safety
///
/// The pointer stored in `ptr` must be non-null, properly aligned, and point to a valid,
/// live `T` (as required by `Ref::from_raw`), and must remain valid for as long as the
/// returned `Ref<T>` is used.
pub unsafe fn ref_from_atomic<T: Sized>(ptr: &AtomicPtr<T>) -> Ref<T> {
    Ref::from_raw(ptr.load(Ordering::SeqCst)).unwrap()
}

/// Loads a raw pointer from `ptr` and wraps it as a non-null `cpp_core::Ref<T>`.
///
/// Panics if the pointer stored in `ptr` is null.
///
/// # Safety
///
/// The pointer stored in `ptr` must be non-null, properly aligned, and point to a valid,
/// live `T` (as required by `Ref::from_raw`), and must remain valid for as long as the
/// returned `Ref<T>` is used.
pub unsafe fn ref_from_atomic_ref<T: Sized>(ptr: &AtomicPtr<T>) -> Ref<T> {
    Ref::from_raw(ptr.load(Ordering::SeqCst)).unwrap()
}

/// This functions logs the provided message to the status bar, so it can be seen by the user.
pub fn log_to_status_bar_2<T: Display>(status_bar: QPtr<QStatusBar>, text: T) {
    unsafe { status_bar.show_message_2a(&QString::from_std_str(text.to_string()), 5000); }
    info!("{text}");
}

/// This function creates a modal dialog, for showing successes or errors.
///
/// It requires:
/// - parent: a pointer to the widget that'll be the parent of the dialog.
/// - title: something that implements the trait `Display`, to put as title of the dialog window.
/// - text: something that implements the trait `Display`, to put in the dialog window.
/// - is_success: true for `Success` Dialog, false for `Error` Dialog.
///
/// # Safety
///
/// Goes through Qt's `cpp_core` FFI; must be invoked from the Qt main thread, and
/// `parent` must point to a live widget owned by an existing window.
pub unsafe fn show_dialog<T: Display, U: Display>(parent: impl cpp_core::CastInto<Ptr<QWidget>>, title: T, text: U, is_success: bool) {

    // Depending on the type of the dialog, set everything specific here.
    let title = QString::from_std_str(title.to_string());
    let icon = if is_success { Icon::Information } else { Icon::Critical };

    // Create and run the dialog.
    let message_box = QMessageBox::from_icon2_q_string_q_flags_standard_button_q_widget(
        icon,
        &title,
        &QString::from_std_str(text.to_string()),
        QFlags::from(StandardButton::Ok),
        parent,
    );

    message_box.exec();
}

/// This function deletes all widgets from a widget's layout.
///
/// # Safety
///
/// Deletes Qt-owned children through `cpp_core`; must run on the Qt main thread and
/// `widget` must still be alive.
pub unsafe fn clear_layout(widget: &QPtr<QWidget>) {
    let layout = widget.layout();
    while !layout.is_empty() {
        let item = layout.take_at(0);
        item.widget().delete();
        item.delete();
    }
}

/// This function creates a `GridLayout` for the provided widget with the settings we want.
///
/// # Safety
///
/// Constructs Qt objects through `cpp_core`; must be invoked from the Qt main thread and
/// `widget` must still be alive.
pub unsafe fn create_grid_layout(widget: QPtr<QWidget>) -> QBox<QGridLayout> {
    let widget_layout = if widget.layout().is_null() {
        let layout = QGridLayout::new_1a(&widget);
        widget.set_layout(&layout);
        layout
    } else {
        QGridLayout::new_0a()
    };

    // Due to how Qt works, if we want a decent look on windows, we have to do some specific tweaks there.
    if cfg!(target_os = "windows") {
        widget_layout.set_contents_margins_4a(2, 2, 2, 2);
        widget_layout.set_spacing(1);
    }
    else {
        widget_layout.set_contents_margins_4a(0, 0, 0, 0);
        widget_layout.set_spacing(0);
    }

    widget_layout
}

/// This function returns the a widget from the view if it exits, and an error if it doesn't.
///
/// # Safety
///
/// Walks a Qt object tree via `cpp_core`; must be invoked from the Qt main thread and
/// `main_widget` must still be alive.
pub unsafe fn find_widget<T: StaticUpcast<qt_core::QObject>>(main_widget: &QPtr<QWidget>, widget_name: &str) -> Result<QPtr<T>>
    where QObject: DynamicCast<T> {
    main_widget.find_child(widget_name)
        .map_err(|_|
            anyhow!("One of the widgets of this view has not been found in the UI Template. This means either the code is wrong, or the template is incomplete/outdated.

            The missing widgets are: {}", widget_name))
}

/// This function load the template file in the provided path to memory, and returns it as a `QBox<QWidget>`.
///
/// # Safety
///
/// Constructs Qt widgets from a `.ui` template through `cpp_core`; must be invoked from
/// the Qt main thread and `parent` must point to a live widget.
pub unsafe fn load_template(parent: impl CastInto<Ptr<QWidget>>, path: &str) -> Result<QBox<QWidget>> {
    let path = format!("{}/{}", ASSETS_PATH.to_string_lossy(), path);
    let mut data = vec!();
    let mut file = BufReader::new(File::open(path)?);
    file.read_to_end(&mut data)?;

    let parent: Ptr<QWidget> = parent.cast_into();
    let layout = if parent.layout().is_null() {
        let layout = QVBoxLayout::new_1a(parent);
        parent.set_layout(&layout);
        layout
    } else {
        QVBoxLayout::new_0a()
    };

    let ui_loader = QUiLoader::new_0a();
    let main_widget = ui_loader.load_bytes_with_parent(&data, parent);

    layout.add_widget(&main_widget);

    Ok(main_widget)
}
