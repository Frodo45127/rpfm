//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//!This module contains the code to build/use the ***Settings*** UI.

use qt_widgets::QApplication;
use qt_widgets::QCheckBox;
use qt_widgets::QVBoxLayout;
use qt_widgets::QComboBox;
use qt_widgets::QDialog;
use qt_widgets::{QDialogButtonBox, q_dialog_button_box, q_dialog_button_box::ButtonRole};
use qt_widgets::{QFileDialog, q_file_dialog::{FileMode, Option as QFileDialogOption}};
use qt_widgets::QLabel;
use qt_widgets::QLineEdit;
use qt_widgets::QSpinBox;
use qt_widgets::QPushButton;
use qt_widgets::QScrollArea;
use qt_widgets::QWidget;

use qt_gui::{QColor, q_color::NameFormat};
use qt_gui::{QPalette, q_palette::ColorRole};

use qt_core::QBox;
use qt_core::QByteArray;
use qt_core::QEasingCurve;
use qt_core::q_easing_curve;
use qt_core::QFlags;
use qt_core::QLocale;
use qt_core::QObject;
use qt_core::QPoint;
use qt_core::QPropertyAnimation;
use qt_core::QPtr;
use qt_core::QSettings;
use qt_core::QString;
use qt_core::QVariant;
use qt_core::SlotNoArgs;

use cpp_core::CastInto;
use cpp_core::Ptr;

use anyhow::{anyhow, Result};
use directories::ProjectDirs;
use getset::Getters;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use rpfm_ipc::settings::{custom_config_path, set_custom_config_path};
use rpfm_ipc::settings_keys::*;

use rpfm_lib::games::supported_games::*;

use rpfm_telemetry::{info, warn};

use rpfm_ui_common::ASSETS_PATH;
use rpfm_ui_common::locale::Locale;
use rpfm_ui_common::sandbox;
use rpfm_ui_common::tools::{Tool, Tools};
use rpfm_ui_common::utils::create_grid_layout;

use crate::app_ui::AppUI;
use crate::ffi::*;
use crate::SUPPORTED_GAMES;
use crate::github_ui;
use crate::settings_ui::backend::{backup_autosave_path, config_path, settings_get_all, settings_set_bool, settings_set_i32, settings_set_string};
use crate::updater_ui::{BETA, STABLE, update_channel, UpdateChannel};
use crate::utils::{show_dialog_flatpak_permissions, tr, qtr, qtre};

use self::slots::SettingsUISlots;

pub mod backend;
mod connections;
mod slots;

/// Helper macro to create a self-contained setting row: label on the left (stretching),
/// control widget on the right. Each row is its own QWidget so settings don't share
/// column alignment with each other.
macro_rules! setting_row {
    ($vbox:expr, $parent:expr, $label:expr, $control:expr) => {{
        let row = QWidget::new_1a($parent);
        let lay = create_grid_layout(row.static_upcast());
        lay.set_contents_margins_4a(0, 6, 0, 2);
        lay.set_vertical_spacing(4);
        lay.set_column_stretch(0, 1);
        lay.add_widget_5a(&$label, 0, 0, 1, 1);
        lay.add_widget_5a(&$control, 0, 1, 1, 1);
        let sep = qt_widgets::QFrame::new_1a(&row);
        sep.set_frame_shape(qt_widgets::q_frame::Shape::HLine);
        sep.set_frame_shadow(qt_widgets::q_frame::Shadow::Sunken);
        lay.add_widget_5a(&sep, 1, 0, 1, 2);
        $vbox.add_widget_1a(&row);
    }};
    // 3-column variant for path rows: label, line_edit (stretch), button.
    ($vbox:expr, $parent:expr, $label:expr, $line_edit:expr, $button:expr) => {{
        let row = QWidget::new_1a($parent);
        let lay = create_grid_layout(row.static_upcast());
        lay.set_contents_margins_4a(0, 6, 0, 2);
        lay.set_vertical_spacing(4);
        lay.set_column_stretch(1, 1);
        lay.add_widget_5a(&$label, 0, 0, 1, 1);
        lay.add_widget_5a(&$line_edit, 0, 1, 1, 1);
        lay.add_widget_5a(&$button, 0, 2, 1, 1);
        let sep = qt_widgets::QFrame::new_1a(&row);
        sep.set_frame_shape(qt_widgets::q_frame::Shape::HLine);
        sep.set_frame_shadow(qt_widgets::q_frame::Shadow::Sunken);
        lay.add_widget_5a(&sep, 1, 0, 1, 3);
        $vbox.add_widget_1a(&row);
    }};
}

//-------------------------------------------------------------------------------//
//                              Enums & Structs
//-------------------------------------------------------------------------------//

/// This struct holds all the widgets used in the Settings Window.
#[derive(Getters)]
#[getset(get = "pub")]
pub struct SettingsUI {

    //-------------------------------------------------------------------------------//
    // `Dialog` window.
    //-------------------------------------------------------------------------------//
    dialog: QBox<QDialog>,

    //-------------------------------------------------------------------------------//
    // `Path` section of the `Settings` dialog.
    //-------------------------------------------------------------------------------//
    paths_config_line_edit: QBox<QLineEdit>,
    paths_config_button: QBox<QPushButton>,
    paths_mymod_line_edit: QBox<QLineEdit>,
    paths_mymod_button: QBox<QPushButton>,
    paths_secondary_line_edit: QBox<QLineEdit>,
    paths_secondary_button: QBox<QPushButton>,

    paths_spoilers: BTreeMap<String, QBox<QWidget>>,

    paths_games_line_edits: BTreeMap<String, QBox<QLineEdit>>,
    paths_games_buttons: BTreeMap<String, QBox<QPushButton>>,

    paths_asskit_line_edits: BTreeMap<String, QBox<QLineEdit>>,
    paths_asskit_buttons: BTreeMap<String, QBox<QPushButton>>,

    //-------------------------------------------------------------------------------//
    // Settings widgets, keyed by their backend settings key.
    //-------------------------------------------------------------------------------//
    general_language_combobox: QBox<QComboBox>,
    general_theme_combobox: QBox<QComboBox>,
    extra_global_default_game_combobox: QBox<QComboBox>,
    extra_network_update_channel_combobox: QBox<QComboBox>,
    extra_packfile_autosave_interval_spinbox: QBox<QSpinBox>,
    extra_packfile_autosave_amount_spinbox: QBox<QSpinBox>,
    ai_api_url_line_edit: QBox<QLineEdit>,
    ai_api_key_line_edit: QBox<QLineEdit>,
    ai_model_line_edit: QBox<QLineEdit>,
    deepl_api_key_line_edit: QBox<QLineEdit>,
    github_account_label: QBox<QLabel>,
    github_account_button: QBox<QPushButton>,
    font_data: Rc<RefCell<(String, i32)>>,

    /// All boolean settings checkboxes, keyed by their backend settings key.
    checkboxes: BTreeMap<String, QBox<QCheckBox>>,

    /// All colour picker buttons, keyed by their QSettings colour key.
    colour_buttons: BTreeMap<String, QBox<QPushButton>>,

    //-------------------------------------------------------------------------------//
    // Action buttons (not settings themselves).
    //-------------------------------------------------------------------------------//
    debug_clear_dependencies_cache_folder_button: QBox<QPushButton>,
    debug_clear_autosave_folder_button: QBox<QPushButton>,
    debug_clear_autosave_folder_size_label: QBox<QLabel>,
    debug_clear_schema_folder_button: QBox<QPushButton>,
    debug_clear_layout_settings_button: QBox<QPushButton>,
    debug_add_rpfm_to_runcher_tools_button: QBox<QPushButton>,

    //-------------------------------------------------------------------------------//
    // `ButtonBox` section of the `Settings` dialog.
    //-------------------------------------------------------------------------------//
    button_box_restore_default_button: QPtr<QPushButton>,
    button_box_text_editor_settings_button: QBox<QPushButton>,
    button_box_shortcuts_button: QBox<QPushButton>,
    button_box_font_settings_button: QBox<QPushButton>,
    button_box_cancel_button: QPtr<QPushButton>,
    button_box_accept_button: QPtr<QPushButton>,
}

//-------------------------------------------------------------------------------//
//                              Implementations
//-------------------------------------------------------------------------------//

/// Implementation of `SettingsUI`.
impl SettingsUI {

    /// This function creates a ***Settings*** dialog, execute it, and returns a new `Settings`, or `None` if you close/cancel the dialog.
    pub unsafe fn new(app_ui: &Rc<AppUI>) -> Result<bool> {
        let settings_ui = Self::new_with_parent(app_ui.main_window())?;
        let settings_ui = Rc::new(settings_ui);
        let slots = SettingsUISlots::new(&settings_ui, app_ui);

        connections::set_connections(&settings_ui, &slots);

        // If load fails due to missing locale folder, show the error and cancel the settings edition.
        settings_ui.load()?;
        if settings_ui.dialog.exec() == 1 {
            settings_ui.save()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// This function creates a new `SettingsUI` and links it to the provided parent.
    unsafe fn new_with_parent(parent: impl CastInto<Ptr<QWidget>>) -> Result<Self> {

        // Initialize and configure the settings window.
        let dialog = QDialog::new_1a(parent);
        dialog.set_window_title(&qtr("settings_title"));
        dialog.set_modal(true);
        dialog.resize_2a(900, 600);
        //dialog.set_attribute_1a(WidgetAttribute::WADeleteOnClose);

        let main_grid = create_grid_layout(dialog.static_upcast());
        main_grid.set_contents_margins_4a(4, 0, 4, 4);
        main_grid.set_spacing(4);

        // Search field at the top, spanning both columns.
        let search_field = QLineEdit::from_q_widget(&dialog);
        search_field.set_placeholder_text(&qtr("settings_search_placeholder"));
        search_field.set_clear_button_enabled(true);
        main_grid.add_widget_5a(&search_field, 0, 0, 1, 2);

        //-----------------------------------------------//
        // Left panel
        //-----------------------------------------------//
        let nav_widget = QWidget::new_1a(&dialog);
        let nav_layout = QVBoxLayout::new_1a(&nav_widget);
        nav_layout.set_contents_margins_4a(0, 0, 0, 0);
        nav_layout.set_spacing(2);
        nav_widget.set_fixed_width(160);

        let category_keys = [
            "settings_tab_paths",
            "settings_ui_title",
            "settings_table_title",
            "settings_debug_title",
            "settings_diagnostics_title",
            "settings_telemetry_title",
            "settings_ai_title",
            "settings_github_title",
        ];
        let mut nav_buttons: Vec<QBox<QPushButton>> = Vec::new();
        for key in &category_keys {
            nav_buttons.push(new_category_button(&nav_widget, &nav_layout, key));
        }
        nav_layout.add_stretch_1a(1);

        // Select first category by default.
        if !nav_buttons.is_empty() {
            nav_buttons[0].set_checked(true);
        }

        main_grid.add_widget_5a(&nav_widget, 1, 0, 2, 1);

        //-----------------------------------------------//
        // Right panel
        //-----------------------------------------------//
        let scroll_area = QScrollArea::new_1a(&dialog);
        scroll_area.set_widget_resizable(true);
        scroll_area.set_frame_shape(qt_widgets::q_frame::Shape::NoFrame);

        let content_widget = QWidget::new_0a();
        let content_layout = QVBoxLayout::new_1a(&content_widget);
        content_layout.set_contents_margins_4a(4, 4, 4, 4);
        content_layout.set_spacing(8);
        scroll_area.set_widget(&content_widget);

        // Hint pinned above the scroll area (stays visible during scroll/filter).
        let hint_label = QLabel::from_q_string_q_widget(
            &QString::from_std_str(format!(
                "<span style='color: gray; font-style: italic;'>{}<br>{}</span>",
                tr("settings_hint_restart"),
                tr("settings_hint_game_switch"),
            )),
            &dialog,
        );
        hint_label.set_text_format(qt_core::TextFormat::RichText);
        hint_label.set_word_wrap(true);
        hint_label.set_contents_margins_4a(4, 2, 4, 2);
        main_grid.add_widget_5a(&hint_label, 1, 1, 1, 1);

        main_grid.add_widget_5a(&scroll_area, 2, 1, 1, 1);

        //-----------------------------------------------//
        // `Game Paths` Frame.
        //-----------------------------------------------//
        let paths_header = QLabel::from_q_string_q_widget(&qtr("settings_game_paths_title"), &dialog);
        paths_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let paths_description = QLabel::from_q_string_q_widget(&qtr("settings_game_paths_description"), &dialog);
        paths_description.set_word_wrap(true);
        paths_description.set_style_sheet(&QString::from_std_str("color: gray; font-style: italic; padding: 0 4px 4px 4px;"));
        let paths_frame = QWidget::new_1a(&dialog);
        let main_paths_grid = create_grid_layout(paths_frame.static_upcast());
        main_paths_grid.set_contents_margins_4a(4, 0, 4, 0);

        // We automatically add a Label/LineEdit/Button for each game we support.
        let mut paths_spoilers = BTreeMap::new();

        let mut paths_games_line_edits = BTreeMap::new();
        let mut paths_games_buttons = BTreeMap::new();

        let mut paths_asskit_line_edits = BTreeMap::new();
        let mut paths_asskit_buttons = BTreeMap::new();

        for (index, game_supported) in SUPPORTED_GAMES.games_sorted().iter().enumerate() {
            let spoiler = new_spoiler_safe(&QString::from_std_str(game_supported.display_name()).as_ptr(), 200, &paths_frame.as_ptr().static_upcast());
            spoiler.set_accessible_name(&QString::from_std_str(game_supported.display_name()));

            // Note: ignore the warnings caused by this. They're harmless.
            let game_path_layout = create_grid_layout(spoiler.static_upcast());

            let game_key = game_supported.key();
            let (game_line_edit, game_button) = new_setting_grid_path(&game_path_layout, &spoiler, 0, "settings_game_label", "settings_game_line_ph", game_supported.display_name());

            // Add the LineEdit and Button to the list.
            paths_games_line_edits.insert(game_key.to_owned(), game_line_edit);
            paths_games_buttons.insert(game_key.to_owned(), game_button);

            if game_key != KEY_EMPIRE &&
                game_key != KEY_NAPOLEON &&
                game_key != KEY_ARENA {

                let (asskit_line_edit, asskit_button) = new_setting_grid_path(&game_path_layout, &spoiler, 1, "settings_asskit_label", "settings_asskit_line_ph", game_supported.display_name());

                // Add the LineEdit and Button to the list.
                paths_asskit_line_edits.insert(game_key.to_owned(), asskit_line_edit);
                paths_asskit_buttons.insert(game_key.to_owned(), asskit_button);
            }

            set_spoiler_layout_safe(&spoiler.as_ptr(), &game_path_layout.as_ptr().static_upcast());
            main_paths_grid.add_widget_5a(&spoiler, index as i32 + 1, 0, 1, 1);
            paths_spoilers.insert(game_key.to_owned(), spoiler);
        }

        content_layout.add_widget_1a(&paths_header);
        content_layout.add_widget_1a(&paths_description);
        content_layout.add_widget_1a(&paths_frame);

        //-----------------------------------------------//
        // `Extra Paths` Frame.
        //-----------------------------------------------//

        let extra_paths_header = QLabel::from_q_string_q_widget(&qtr("settings_extra_paths_title"), &dialog);
        extra_paths_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let extra_paths_description = QLabel::from_q_string_q_widget(&qtr("settings_extra_paths_description"), &dialog);
        extra_paths_description.set_word_wrap(true);
        extra_paths_description.set_style_sheet(&QString::from_std_str("color: gray; font-style: italic; padding: 0 4px 4px 4px;"));
        let extra_paths_frame = QWidget::new_1a(&dialog);
        let extra_paths_vbox = QVBoxLayout::new_1a(&extra_paths_frame);
        extra_paths_vbox.set_contents_margins_4a(4, 0, 4, 0);
        extra_paths_vbox.set_spacing(2);

        let (paths_config_line_edit, paths_config_button) = new_setting_path(&extra_paths_vbox, &extra_paths_frame, "settings_paths_config", "settings_paths_config_ph");
        let (paths_mymod_line_edit, paths_mymod_button) = new_setting_path(&extra_paths_vbox, &extra_paths_frame, "settings_paths_mymod", "settings_paths_mymod_ph");
        let (paths_secondary_line_edit, paths_secondary_button) = new_setting_path(&extra_paths_vbox, &extra_paths_frame, "settings_paths_secondary", "settings_paths_secondary_ph");

        content_layout.add_widget_1a(&extra_paths_header);
        content_layout.add_widget_1a(&extra_paths_description);
        content_layout.add_widget_1a(&extra_paths_frame);

        //-----------------------------------------------//
        // `General` Frame.
        //-----------------------------------------------//
        let general_header = QLabel::from_q_string_q_widget(&qtr("settings_ui_title"), &dialog);
        general_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let general_frame = QWidget::new_1a(&dialog);
        let general_vbox = QVBoxLayout::new_1a(&general_frame);
        general_vbox.set_contents_margins_4a(4, 0, 4, 0);
        general_vbox.set_spacing(2);

        let locales = Locale::get_available_locales(&ASSETS_PATH.to_string_lossy()).unwrap_or_default();
        let locale_names = locales.iter().map(|(name, _)| &**name).collect::<Vec<_>>();
        let game_names = SUPPORTED_GAMES.games_sorted().iter().map(|x| *x.display_name()).collect::<Vec<_>>();
        let general_language_combobox = new_setting_combobox(&general_vbox, &general_frame, "settings_ui_language", "tt_settings_ui_language_tip", &locale_names);

        // Theme options are index-based (see load/save), so the order here must stay
        // [OS Preferred, Light, Dark] to match THEME_OS/THEME_LIGHT/THEME_DARK.
        let theme_os = tr("settings_theme_os");
        let theme_light = tr("settings_theme_light");
        let theme_dark = tr("settings_theme_dark");
        let theme_names = [&*theme_os, &*theme_light, &*theme_dark];
        let general_theme_combobox = new_setting_combobox(&general_vbox, &general_frame, "settings_theme", "tt_settings_theme_tip", &theme_names);

        let extra_global_default_game_combobox = new_setting_combobox(&general_vbox, &general_frame, "settings_default_game", "tt_settings_default_game_tip", &game_names);
        let extra_network_update_channel_combobox = new_setting_combobox(&general_vbox, &general_frame, "settings_update_channel", "tt_settings_update_channel_tip", &[STABLE, BETA]);
        let extra_packfile_autosave_amount_spinbox = new_setting_spinbox(&general_vbox, &general_frame, "settings_autosave_amount", "tt_settings_autosave_amount");
        let extra_packfile_autosave_interval_spinbox = new_setting_spinbox(&general_vbox, &general_frame, "settings_autosave_interval", "tt_settings_autosave_interval_tip");
        let mut checkboxes = BTreeMap::new();

        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, CHECK_UPDATES_ON_START, "settings_check_updates_on_start", "tt_extra_network_check_updates_on_start_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, CHECK_SCHEMA_UPDATES_ON_START, "settings_check_schema_updates_on_start", "tt_extra_network_check_schema_updates_on_start_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, CHECK_LUA_AUTOGEN_UPDATES_ON_START, "settings_check_lua_autogen_updates_on_start", "tt_settings_check_lua_autogen_updates_on_start_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, CHECK_OLD_AK_UPDATES_ON_START, "settings_check_old_ak_updates_on_start", "tt_settings_check_old_ak_updates_on_start_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, ALLOW_EDITING_OF_CA_PACKFILES, "settings_allow_editing_of_ca_packfiles", "tt_extra_packfile_allow_editing_of_ca_packfiles_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, DISABLE_FILE_PREVIEWS, "settings_disable_file_previews", "tt_settings_disable_file_previews_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, START_MAXIMIZED, "settings_ui_window_start_maximized_label", "tt_ui_window_start_maximized_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, PACKFILE_TREEVIEW_RESIZE_TO_FIT, "settings_packfile_treeview_resize_to_fit", "");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, EXPAND_TREEVIEW_WHEN_ADDING_ITEMS, "settings_expand_treeview_when_adding_items", "settings_expand_treeview_when_adding_items_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, INCLUDE_BASE_FOLDER_ON_ADD_FROM_FOLDER, "include_base_folder_on_add_from_folder", "settings_include_base_folder_on_add_from_folder");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, DELETE_EMPTY_FOLDERS_ON_DELETE, "delete_empty_folders_on_delete", "settings_delete_empty_folders_on_delete");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, IGNORE_GAME_FILES_IN_AK, "ignore_game_files_in_ak", "settings_ignore_game_files_in_ak");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, ENABLE_MULTIFOLDER_FILEPICKER, "enable_multifolder_filepicker", "settings_enable_multifolder_filepicker");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, ENABLE_PACK_CONTENTS_DRAG_AND_DROP, "enable_pack_contents_drag_and_drop", "settings_enable_pack_contents_drag_and_drop");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, CLEAN_UI, "settings_clean_ui", "tt_settings_clean_ui_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, SINGLE_PACK_MODE, "settings_single_pack_mode", "tt_settings_single_pack_mode_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, GLOBAL_SEARCH_COLLAPSE_RESULTS, "settings_global_search_collapse_results", "tt_settings_global_search_collapse_results_tip");
        new_setting_checkbox(&mut checkboxes, &general_vbox, &general_frame, GLOBAL_SEARCH_AUTO_SELECT_OPEN_PACKS, "settings_global_search_auto_select_open_packs", "tt_settings_global_search_auto_select_open_packs_tip");

        content_layout.add_widget_1a(&general_header);
        content_layout.add_widget_1a(&general_frame);

        //-----------------------------------------------//
        // `Table` Frame.
        //-----------------------------------------------//

        let table_header = QLabel::from_q_string_q_widget(&qtr("settings_table_title"), &dialog);
        table_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let ui_table_view_frame = QWidget::new_1a(&dialog);
        let ui_table_vbox = QVBoxLayout::new_1a(&ui_table_view_frame);
        ui_table_vbox.set_contents_margins_4a(4, 0, 4, 0);
        ui_table_vbox.set_spacing(2);

        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, ADJUST_COLUMNS_TO_CONTENT, "settings_ui_table_adjust_columns_to_content", "tt_ui_table_adjust_columns_to_content_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, DISABLE_COMBOS_ON_TABLES, "settings_ui_table_disable_combos", "tt_ui_table_disable_combos_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, EXTEND_LAST_COLUMN_ON_TABLES, "settings_ui_table_extend_last_column_label", "tt_ui_table_extend_last_column_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, TIGHT_TABLE_MODE, "settings_ui_table_tight_table_mode_label", "tt_ui_table_tight_table_mode_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, TABLE_RESIZE_ON_EDIT, "settings_table_resize_on_edit", "tt_settings_table_resize_on_edit_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, TABLES_USE_OLD_COLUMN_ORDER, "settings_ui_table_use_old_column_order_label", "tt_settings_tables_use_old_column_order_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, TABLES_USE_OLD_COLUMN_ORDER_FOR_TSV, "settings_ui_table_use_old_column_order_for_tsv_label", "tt_settings_tables_use_old_column_order_for_tsv_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, DISABLE_UUID_REGENERATION_ON_DB_TABLES, "settings_disable_uuid_regeneration_tables", "tt_extra_disable_uuid_regeneration_on_db_tables_label_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, USE_RIGHT_SIZE_MARKERS, "settings_use_right_side_markers", "tt_ui_table_use_right_side_markers_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, ENABLE_LOOKUPS, "settings_enable_lookups", "tt_settings_enable_lookups_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, ENABLE_ICONS, "settings_enable_icons", "tt_settings_enable_icons_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, ENABLE_DIFF_MARKERS, "settings_enable_diff_markers", "tt_settings_enable_diff_markers_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, SHOW_TABLE_TOOLBAR, "settings_ui_show_table_toolbar_label", "tt_settings_ui_show_table_toolbar_tip");
        new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, TABLE_FILTER_NEW_CHIPS_SHARE_GROUP, "settings_ui_table_filter_new_chips_share_group_label", "tt_settings_ui_table_filter_new_chips_share_group_tip");
        // new_setting_checkbox(&mut checkboxes, &ui_table_vbox, &ui_table_view_frame, HIDE_UNUSED_COLUMNS, "hide_unused_columns", "settings_hide_unused_columns");

        // Colour pairs.
        let mut colour_buttons = BTreeMap::new();
        new_setting_colour_pair(&mut colour_buttons, &ui_table_vbox, &ui_table_view_frame, "settings_colour_added", "tt_settings_colour_added", COLOUR_LIGHT_TABLE_ADDED, COLOUR_DARK_TABLE_ADDED);
        new_setting_colour_pair(&mut colour_buttons, &ui_table_vbox, &ui_table_view_frame, "settings_colour_modified", "tt_settings_colour_modified", COLOUR_LIGHT_TABLE_MODIFIED, COLOUR_DARK_TABLE_MODIFIED);
        new_setting_colour_pair(&mut colour_buttons, &ui_table_vbox, &ui_table_view_frame, "settings_colour_error", "tt_settings_colour_error", COLOUR_LIGHT_DIAGNOSTIC_ERROR, COLOUR_DARK_DIAGNOSTIC_ERROR);
        new_setting_colour_pair(&mut colour_buttons, &ui_table_vbox, &ui_table_view_frame, "settings_colour_warning", "tt_settings_colour_warning", COLOUR_LIGHT_DIAGNOSTIC_WARNING, COLOUR_DARK_DIAGNOSTIC_WARNING);
        new_setting_colour_pair(&mut colour_buttons, &ui_table_vbox, &ui_table_view_frame, "settings_colour_info", "tt_settings_colour_info", COLOUR_LIGHT_DIAGNOSTIC_INFO, COLOUR_DARK_DIAGNOSTIC_INFO);

        content_layout.add_widget_1a(&table_header);
        content_layout.add_widget_1a(&ui_table_view_frame);

        //-----------------------------------------------//
        // `Debug` Frame.
        //-----------------------------------------------//
        let debug_header = QLabel::from_q_string_q_widget(&qtr("settings_debug_title"), &dialog);
        debug_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let debug_frame = QWidget::new_1a(&dialog);
        let debug_vbox = QVBoxLayout::new_1a(&debug_frame);
        debug_vbox.set_contents_margins_4a(4, 0, 4, 0);
        debug_vbox.set_spacing(2);

        new_setting_checkbox(&mut checkboxes, &debug_vbox, &debug_frame, CHECK_FOR_MISSING_TABLE_DEFINITIONS, "settings_debug_missing_table", "tt_debug_check_for_missing_table_definitions_tip");
        new_setting_checkbox(&mut checkboxes, &debug_vbox, &debug_frame, ENABLE_DEBUG_MENU, "settings_debug_enable_debug_menu", "tt_settings_enable_debug_menu_tip");
        new_setting_checkbox(&mut checkboxes, &debug_vbox, &debug_frame, ENABLE_UNIT_EDITOR, "settings_enable_unit_editor", "tt_settings_debug_enable_unit_editor");
        new_setting_checkbox(&mut checkboxes, &debug_vbox, &debug_frame, ENABLE_ESF_EDITOR, "settings_enable_esf_editor", "tt_settings_enable_esf_editor_tip");
        new_setting_checkbox(&mut checkboxes, &debug_vbox, &debug_frame, USE_DEBUG_VIEW_UNIT_VARIANT, "settings_use_debug_view_unit_variant", "tt_settings_use_debug_view_unit_variant_tip");
        new_setting_checkbox(&mut checkboxes, &debug_vbox, &debug_frame, USE_DEBUG_VIEW_GROUP_FORMATIONS, "settings_use_debug_view_group_formations", "tt_settings_use_debug_view_group_formations_tip");
        #[cfg(feature = "support_model_renderer")] new_setting_checkbox(&mut checkboxes, &debug_vbox, &debug_frame, ENABLE_RENDERER, "settings_enable_renderer", "tt_settings_enable_renderer_tip");
        new_setting_checkbox(&mut checkboxes, &debug_vbox, &debug_frame, USE_LAZY_LOADING, "settings_use_lazy_loading", "tt_extra_packfile_use_lazy_loading_tip");

        // Buttons: text goes in a label (col 0), button gets a short action label (col 1).
        let debug_clear_dependencies_cache_folder_button = new_setting_button(&debug_vbox, &debug_frame, "settings_debug_clear_dependencies_cache_folder", "tt_settings_debug_clear_dependencies_cache_folder", "settings_action_clear");
        let (debug_clear_autosave_folder_button, debug_clear_autosave_folder_size_label) = new_setting_button_with_value(&debug_vbox, &debug_frame, "settings_debug_clear_autosave_folder", "tt_settings_debug_clear_autosave_folder", "settings_action_clear");
        let debug_clear_schema_folder_button = new_setting_button(&debug_vbox, &debug_frame, "settings_debug_clear_schema_folder", "tt_settings_debug_clear_schema_folder", "settings_action_clear");
        let debug_clear_layout_settings_button = new_setting_button(&debug_vbox, &debug_frame, "settings_debug_clear_layout_settings", "tt_settings_debug_clear_layout_settings", "settings_action_clear");
        let debug_add_rpfm_to_runcher_tools_button = new_setting_button(&debug_vbox, &debug_frame, "settings_add_rpfm_to_runcher_tools", "tt_settings_add_rpfm_to_runcher_tools_tip", "settings_action_add");

        content_layout.add_widget_1a(&debug_header);
        content_layout.add_widget_1a(&debug_frame);

        //-----------------------------------------------//
        // `Diagnostics` Frame.
        //-----------------------------------------------//
        let diagnostics_header = QLabel::from_q_string_q_widget(&qtr("settings_diagnostics_title"), &dialog);
        diagnostics_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let diagnostics_frame = QWidget::new_1a(&dialog);
        let diagnostics_vbox = QVBoxLayout::new_1a(&diagnostics_frame);
        diagnostics_vbox.set_contents_margins_4a(4, 0, 4, 0);
        diagnostics_vbox.set_spacing(2);

        new_setting_checkbox(&mut checkboxes, &diagnostics_vbox, &diagnostics_frame, DIAGNOSTICS_TRIGGER_ON_OPEN, "settings_diagnostics_trigger_on_open", "tt_diagnostics_trigger_diagnostics_on_open_tip");
        new_setting_checkbox(&mut checkboxes, &diagnostics_vbox, &diagnostics_frame, DIAGNOSTICS_TRIGGER_ON_TABLE_EDIT, "settings_diagnostics_trigger_on_edit", "tt_diagnostics_trigger_diagnostics_on_table_edit_tip");

        content_layout.add_widget_1a(&diagnostics_header);
        content_layout.add_widget_1a(&diagnostics_frame);

        //-----------------------------------------------//
        // `Telemetry` Frame.
        //-----------------------------------------------//
        let telemetry_header = QLabel::from_q_string_q_widget(&qtr("settings_telemetry_title"), &dialog);
        telemetry_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let telemetry_frame = QWidget::new_1a(&dialog);
        let telemetry_vbox = QVBoxLayout::new_1a(&telemetry_frame);
        telemetry_vbox.set_contents_margins_4a(4, 0, 4, 0);
        telemetry_vbox.set_spacing(2);

        new_setting_checkbox(&mut checkboxes, &telemetry_vbox, &telemetry_frame, ENABLE_USAGE_TELEMETRY, "settings_enable_usage_telemetry", "tt_enable_usage_telemetry_tip");
        new_setting_checkbox(&mut checkboxes, &telemetry_vbox, &telemetry_frame, ENABLE_CRASH_REPORTS, "settings_enable_crash_reports", "tt_enable_crash_reports_tip");

        content_layout.add_widget_1a(&telemetry_header);
        content_layout.add_widget_1a(&telemetry_frame);

        //-------------------------------------------------------------------------------//
        // `AI` section of the `Settings` dialog.
        //-------------------------------------------------------------------------------//
        let ai_header = QLabel::from_q_string_q_widget(&qtr("settings_ai_title"), &dialog);
        ai_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let ai_frame = QWidget::new_1a(&dialog);
        let ai_vbox = QVBoxLayout::new_1a(&ai_frame);
        ai_vbox.set_contents_margins_4a(4, 0, 4, 0);
        ai_vbox.set_spacing(2);

        let ai_api_url_line_edit = new_setting_line_edit(&ai_vbox, &ai_frame, "settings_ai_api_url", "tt_ai_api_url_tip");
        let ai_api_key_line_edit = new_setting_line_edit(&ai_vbox, &ai_frame, "settings_ai_api_key", "tt_ai_api_key_tip");
        let ai_model_line_edit = new_setting_line_edit(&ai_vbox, &ai_frame, "settings_ai_model", "tt_ai_model_tip");
        let deepl_api_key_line_edit = new_setting_line_edit(&ai_vbox, &ai_frame, "settings_deepl_api_key", "tt_deepl_api_key_tip");

        // Endpoint URLs and API keys are long; bump the AI inputs width.
        // QLineEdit size hint so users can actually see what they paste in.
        let ai_field_width = (ai_api_url_line_edit.size_hint().width() * 5) / 2;
        ai_api_url_line_edit.set_minimum_width(ai_field_width);
        ai_api_key_line_edit.set_minimum_width(ai_field_width);
        ai_model_line_edit.set_minimum_width(ai_field_width);
        deepl_api_key_line_edit.set_minimum_width(ai_field_width);

        content_layout.add_widget_1a(&ai_header);
        content_layout.add_widget_1a(&ai_frame);

        //-------------------------------------------------------------------------------//
        // `GitHub` section of the `Settings` dialog.
        //-------------------------------------------------------------------------------//
        let github_header = QLabel::from_q_string_q_widget(&qtr("settings_github_title"), &dialog);
        github_header.set_style_sheet(&QString::from_std_str("font-weight: bold; font-size: 13px; padding: 8px 0 4px 0;"));
        let github_frame = QWidget::new_1a(&dialog);
        let github_vbox = QVBoxLayout::new_1a(&github_frame);
        github_vbox.set_contents_margins_4a(4, 0, 4, 0);
        github_vbox.set_spacing(2);

        let (github_account_button, github_account_label) = new_setting_button_with_value(&github_vbox, &github_frame, "settings_github_account", "tt_settings_github_account", "settings_github_sign_in");

        content_layout.add_widget_1a(&github_header);
        content_layout.add_widget_1a(&github_frame);

        // Add stretch at the end so frames don't expand vertically.
        content_layout.add_stretch_1a(1);

        // Collect category headers (for scroll navigation) and sections (for filtering).
        // Order must match nav_buttons: [Paths, General, Table, Debug, Diagnostics, Telemetry, AI, GitHub]
        let category_headers: Vec<QBox<QLabel>> = vec![
            paths_header,
            general_header,
            table_header,
            debug_header,
            diagnostics_header,
            telemetry_header,
            ai_header,
            github_header,
        ];
        // Note: extra_paths is a sub-section of Paths, stored separately for the extra_paths_header.
        let category_sections: Vec<QBox<QWidget>> = vec![
            paths_frame,  // Paths category (game paths with spoilers)
            general_frame,
            ui_table_view_frame,
            debug_frame,
            diagnostics_frame,
            telemetry_frame,
            ai_frame,
            github_frame,
        ];

        // Wire nav buttons to smooth-scroll to corresponding category header.
        for (i, btn) in nav_buttons.iter().enumerate() {
            let scroll_area_ptr = scroll_area.as_ptr();
            let header_ptr = QPtr::from_raw(category_headers[i].as_mut_raw_ptr());
            let all_nav_ptrs: Vec<QPtr<QPushButton>> = nav_buttons.iter().map(|b| QPtr::from_raw(b.as_mut_raw_ptr())).collect();
            let slot = SlotNoArgs::new(btn, move || {
                // Calculate target scroll position: the header's y position relative to the scroll content.
                let target_y = header_ptr.map_to_parent_q_point(&QPoint::new_2a(0, 0)).y();
                let scrollbar = scroll_area_ptr.vertical_scroll_bar();

                // Animate the scrollbar to the target position.
                let anim = QPropertyAnimation::new_3a(
                    scrollbar.static_upcast::<QObject>(),
                    &QByteArray::from_slice(b"value"),
                    scrollbar.static_upcast::<QObject>(),
                );
                anim.set_duration(750);
                anim.set_start_value(&QVariant::from_int(scrollbar.value()));
                anim.set_end_value(&QVariant::from_int(target_y));

                let easing = QEasingCurve::new_0a();
                easing.set_type(q_easing_curve::Type::OutQuint);
                anim.set_easing_curve(&easing);
                anim.start_0a();

                for (j, nav_ptr) in all_nav_ptrs.iter().enumerate() {
                    nav_ptr.set_checked(j == i);
                }
            });
            btn.released().connect(&slot);
        }

        // Wire search field to filter categories and settings.
        {
            let header_ptrs: Vec<QPtr<QLabel>> = category_headers.iter().map(|h| QPtr::from_raw(h.as_mut_raw_ptr())).collect();
            let section_ptrs: Vec<QPtr<QWidget>> = category_sections.iter().map(|s| QPtr::from_raw(s.as_mut_raw_ptr())).collect();
            let nav_buttons_ptrs: Vec<QPtr<QPushButton>> = nav_buttons.iter().map(|b| QPtr::from_raw(b.as_mut_raw_ptr())).collect();
            // Also track the extra paths_frame + header (index 0 is extra_paths, mapped to same nav as paths).
            let extra_paths_header_ptr = QPtr::<QLabel>::from_raw(extra_paths_header.as_mut_raw_ptr());
            let extra_paths_section_ptr = QPtr::<QWidget>::from_raw(extra_paths_frame.as_mut_raw_ptr());

            let timer = qt_core::QTimer::new_1a(&dialog);
            timer.set_single_shot(true);
            timer.set_interval(200);

            let search_field_ptr = search_field.as_ptr();
            let timer_ptr = timer.as_ptr();
            let filter_slot = SlotNoArgs::new(&timer, move || {
                let filter_text = search_field_ptr.text().to_std_string().to_lowercase();

                for (idx, (header, section)) in header_ptrs.iter().zip(section_ptrs.iter()).enumerate() {

                    if filter_text.is_empty() {
                        header.show();
                        section.show();
                        nav_buttons_ptrs[idx].show();

                        let layout = section.layout();
                        for i in 0..layout.count() {
                            let item = layout.item_at(i);
                            if !item.is_null() {
                                let widget = item.widget();
                                if !widget.is_null() {
                                    widget.show();
                                }
                            }
                        }
                        continue;
                    }

                    let title = header.text().to_std_string().to_lowercase();
                    let title_matches = title.contains(&filter_text);

                    // Each section uses either:
                    // - A QVBoxLayout of setting_row widgets (General, Table, Debug, etc.)
                    // - A QGridLayout of spoiler widgets (Game Paths)
                    // For each child, collect searchable text from both the widget itself
                    // and its children (labels inside row layouts).
                    let layout = section.layout();
                    let mut any_child_visible = false;
                    for i in 0..layout.count() {
                        let item = layout.item_at(i);
                        if item.is_null() { continue; }
                        let row_widget = item.widget();
                        if row_widget.is_null() { continue; }

                        // Start with the widget's own searchable properties (handles spoilers
                        // which store the game name as accessible_name).
                        let mut row_text = String::new();
                        let self_name = row_widget.accessible_name().to_std_string().to_lowercase();
                        let self_tooltip = row_widget.tool_tip().to_std_string().to_lowercase();
                        row_text.push_str(&format!("{self_name} {self_tooltip} "));

                        // Then check children (labels, controls inside setting_row grids).
                        let row_layout = row_widget.layout();
                        if !row_layout.is_null() {
                            for j in 0..row_layout.count() {
                                let child_item = row_layout.item_at(j);
                                if child_item.is_null() { continue; }
                                let child = child_item.widget();
                                if child.is_null() { continue; }
                                let name = child.object_name().to_std_string().to_lowercase();
                                let accessible = child.accessible_name().to_std_string().to_lowercase();
                                let tooltip = child.tool_tip().to_std_string().to_lowercase();
                                let description = child.accessible_description().to_std_string().to_lowercase();
                                row_text.push_str(&format!("{name} {accessible} {tooltip} {description} "));
                            }
                        }

                        let visible = title_matches || row_text.contains(&filter_text);
                        row_widget.set_visible(visible);
                        if visible {
                            any_child_visible = true;
                        }
                    }

                    let visible = title_matches || any_child_visible;
                    header.set_visible(visible);
                    section.set_visible(visible);
                    nav_buttons_ptrs[idx].set_visible(visible);
                }

                // The extra paths section follows the same visibility as the Paths category (index 0).
                let paths_visible = nav_buttons_ptrs[0].is_visible();
                extra_paths_header_ptr.set_visible(paths_visible);
                extra_paths_section_ptr.set_visible(paths_visible);
            });
            timer.timeout().connect(&filter_slot);

            let trigger_slot = SlotNoArgs::new(&search_field, move || {
                timer_ptr.start_0a();
            });
            search_field.text_changed().connect(&trigger_slot);

            // Some sections are hidden for some bizarre reason. Trigger a filter to fix them.
            timer.start_0a();
        }

        //-----------------------------------------------//
        // `ButtonBox` Button Box.
        //-----------------------------------------------//
        let button_box = QDialogButtonBox::from_q_widget(&dialog);
        let button_box_shortcuts_button = QPushButton::from_q_string_q_widget(&qtr("shortcut_title"), &button_box);
        let button_box_text_editor_settings_button = QPushButton::from_q_string_q_widget(&qtr("settings_text_title"), &button_box);
        let button_box_font_settings_button = QPushButton::from_q_string_q_widget(&qtr("settings_font_title"), &button_box);

        let button_box_restore_default_button = button_box.add_button_standard_button(q_dialog_button_box::StandardButton::RestoreDefaults);
        button_box.add_button_q_abstract_button_button_role(&button_box_shortcuts_button, ButtonRole::ResetRole);
        button_box.add_button_q_abstract_button_button_role(&button_box_text_editor_settings_button, ButtonRole::ResetRole);
        button_box.add_button_q_abstract_button_button_role(&button_box_font_settings_button, ButtonRole::ResetRole);
        let button_box_cancel_button = button_box.add_button_standard_button(q_dialog_button_box::StandardButton::Cancel);
        let button_box_accept_button = button_box.add_button_standard_button(q_dialog_button_box::StandardButton::Save);

        main_grid.add_widget_5a(&button_box, 3, 0, 1, 2);

        // Now, we build the `SettingsUI` struct and return it.
        Ok(Self {

            //-------------------------------------------------------------------------------//
            // `Dialog` window.
            //-------------------------------------------------------------------------------//
            dialog,

            //-------------------------------------------------------------------------------//
            // `Path` section of the `Settings` dialog.
            //-------------------------------------------------------------------------------//
            paths_config_line_edit,
            paths_config_button,
            paths_mymod_line_edit,
            paths_mymod_button,
            paths_secondary_line_edit,
            paths_secondary_button,
            paths_spoilers,
            paths_games_line_edits,
            paths_games_buttons,
            paths_asskit_line_edits,
            paths_asskit_buttons,

            //-------------------------------------------------------------------------------//
            // Settings widgets.
            //-------------------------------------------------------------------------------//
            general_language_combobox,
            general_theme_combobox,
            extra_global_default_game_combobox,
            extra_network_update_channel_combobox,
            extra_packfile_autosave_amount_spinbox,
            extra_packfile_autosave_interval_spinbox,
            ai_api_url_line_edit,
            ai_api_key_line_edit,
            ai_model_line_edit,
            deepl_api_key_line_edit,
            github_account_label,
            github_account_button,
            font_data: Rc::new(RefCell::new((String::new(), -1))),
            checkboxes,
            colour_buttons,

            //-------------------------------------------------------------------------------//
            // Action buttons.
            //-------------------------------------------------------------------------------//
            debug_clear_dependencies_cache_folder_button,
            debug_clear_autosave_folder_button,
            debug_clear_autosave_folder_size_label,
            debug_clear_schema_folder_button,
            debug_clear_layout_settings_button,
            debug_add_rpfm_to_runcher_tools_button,

            //-------------------------------------------------------------------------------//
            // `ButtonBox` section of the `Settings` dialog.
            //-------------------------------------------------------------------------------//
            button_box_restore_default_button,
            button_box_text_editor_settings_button,
            button_box_shortcuts_button,
            button_box_font_settings_button,
            button_box_cancel_button,
            button_box_accept_button,
        })
    }

    /// This function loads the data from the provided `Settings` into our `SettingsUI`.
    /// Show which GitHub account is signed in, and whether the button signs in or out.
    pub unsafe fn refresh_github_account(&self) {
        match github_ui::account() {
            Ok(Some(login)) => {
                self.github_account_label.set_text(&qtre("settings_github_signed_in_as", &[&login]));
                self.github_account_label.set_tool_tip(&QString::new());
                self.github_account_button.set_text(&qtr("settings_github_sign_out"));
            },
            Ok(None) => {
                self.github_account_label.set_text(&qtr("settings_github_not_signed_in"));
                self.github_account_label.set_tool_tip(&QString::new());
                self.github_account_button.set_text(&qtr("settings_github_sign_in"));
            },
            Err(error) => {
                self.github_account_label.set_text(&qtr("settings_github_unavailable"));
                self.github_account_label.set_tool_tip(&QString::from_std_str(error.to_string()));
                self.github_account_button.set_text(&qtr("settings_github_sign_in"));
            },
        }
    }

    pub unsafe fn load(&self) -> Result<()> {

        // Fetch all settings in a single IPC call.
        let settings = settings_get_all();

        let get_str = |key: &str| settings.string.get(key).cloned().unwrap_or_default();
        let get_int = |key: &str| settings.i32.get(key).copied().unwrap_or_default();
        let get_bool = |key: &str| settings.bool.get(key).copied().unwrap_or_default();

        // Load the custom config folder. It's stored apart from the settings JSON, so fetch it on its own.
        let custom_config = custom_config_path().ok().flatten().map(|path| path.to_string_lossy().to_string()).unwrap_or_default();
        self.paths_config_line_edit.set_text(&QString::from_std_str(&custom_config));

        // Load the MyMod and secondary paths.
        self.paths_mymod_line_edit.set_text(&QString::from_std_str(get_str(MYMOD_BASE_PATH)));
        self.paths_secondary_line_edit.set_text(&QString::from_std_str(get_str(SECONDARY_PATH)));

        // Load the Game Paths.
        for (key, path) in self.paths_games_line_edits.iter() {
            if let Some(spoiler) = self.paths_spoilers.get(key) {
                let stored_path = get_str(key);
                if !stored_path.is_empty() {
                    path.set_text(&QString::from_std_str(&stored_path));
                    toggle_animated_safe(&spoiler.as_ptr());
                }
            }
        }

        for (key, path) in self.paths_asskit_line_edits.iter() {
            path.set_text(&QString::from_std_str(get_str(&(key.to_owned() + ASSEMBLY_KIT_SUFFIX))));
        }

        // Get the default game.
        let default_game = get_str(DEFAULT_GAME);
        for (index, game) in SUPPORTED_GAMES.games_sorted().iter().enumerate() {
            if game.key() == default_game {
                self.extra_global_default_game_combobox.set_current_index(index as i32);
                break;
            }
        }

        let language_selected = get_str(LANGUAGE);
        let language_selected_split = language_selected.split('_').collect::<Vec<&str>>()[0];
        for (index, (language,_)) in Locale::get_available_locales(&ASSETS_PATH.to_string_lossy())?.iter().enumerate() {
            if *language == language_selected_split {
                self.general_language_combobox.set_current_index(index as i32);
                break;
            }
        }

        let theme_index = match get_str(THEME).as_str() {
            THEME_LIGHT => 1,
            THEME_DARK => 2,
            _ => 0,
        };
        self.general_theme_combobox.set_current_index(theme_index);

        for (index, update_channel_name) in [UpdateChannel::Stable, UpdateChannel::Beta].iter().enumerate() {
            if update_channel_name == &update_channel() {
                self.extra_network_update_channel_combobox.set_current_index(index as i32);
                break;
            }
        }

        // Seed the font from the live application font when unset (new installs have no font
        // settings), so the font selector always opens with a valid font instead of crashing.
        let font_name = get_str(FONT_NAME);
        let font_size = get_int(FONT_SIZE);
        if !font_name.is_empty() && font_size > 0 {
            *self.font_data.borrow_mut() = (font_name, font_size);
        } else {
            let font = QApplication::font();
            *self.font_data.borrow_mut() = (font.family().to_std_string(), font.point_size());
        }

        // Load spinboxes.
        self.extra_packfile_autosave_amount_spinbox.set_value(get_int(AUTOSAVE_AMOUNT));
        self.extra_packfile_autosave_interval_spinbox.set_value(get_int(AUTOSAVE_INTERVAL));

        // Show the current autosave folder size beside its "Clear" button.
        self.debug_clear_autosave_folder_size_label.set_text(&QString::from_std_str(autosave_folder_size_text()));

        // Load all checkboxes from their backend keys.
        for (key, checkbox) in &self.checkboxes {
            checkbox.set_checked(get_bool(key));
        }

        // Load AI keys.
        self.ai_api_url_line_edit.set_text(&QString::from_std_str(get_str(AI_API_URL)));
        self.ai_api_key_line_edit.set_text(&QString::from_std_str(get_str(AI_API_KEY)));
        self.ai_model_line_edit.set_text(&QString::from_std_str(get_str(AI_MODEL)));
        self.deepl_api_key_line_edit.set_text(&QString::from_std_str(get_str(DEEPL_API_KEY)));

        self.refresh_github_account();

        // Load colours.
        let q_settings = QSettings::new();
        for (key, button) in &self.colour_buttons {
            let colour = QColor::from_q_string(&q_settings.value_1a(&QString::from_std_str(key)).to_string());
            button.set_palette(&QPalette::from_q_color(&colour));
            button.set_style_sheet(&QString::from_std_str(format!("background-color: {}", colour.name_1a(NameFormat::HexArgb).to_std_string())));
        }

        Ok(())
    }

    /// This function saves the data from our `SettingsUI` into a `Settings` and return it.
    pub unsafe fn save(&self) -> Result<()> {

        // Only touch the custom config folder if it actually changed, as applying it recreates the whole config tree.
        let new_config = self.paths_config_line_edit.text().to_std_string();
        let old_config = custom_config_path().ok().flatten().map(|path| path.to_string_lossy().to_string()).unwrap_or_default();
        if new_config != old_config {
            let _ = set_custom_config_path(Some(Path::new(&new_config)));
        }

        let _ = settings_set_string(MYMOD_BASE_PATH, &self.paths_mymod_line_edit.text().to_std_string());
        let _ = settings_set_string(SECONDARY_PATH, &self.paths_secondary_line_edit.text().to_std_string());

        // For each entry, we check if it's a valid directory and save it into settings_
        for (key, line_edit) in self.paths_games_line_edits.iter() {
            let _ = settings_set_string(key, &line_edit.text().to_std_string());
        }

        for (key, line_edit) in self.paths_asskit_line_edits.iter() {
            let _ = settings_set_string(&(key.to_owned() + ASSEMBLY_KIT_SUFFIX), &line_edit.text().to_std_string());
        }

        // We get his game's folder, depending on the selected game.
        let mut game = self.extra_global_default_game_combobox.current_text().to_std_string();
        if let Some(index) = game.find('&') { game.remove(index); }
        game = game.replace(' ', "_").to_lowercase();
        let _ = settings_set_string(DEFAULT_GAME, &game);

        // We need to store the full locale filename, not just the visible name!
        let mut language = self.general_language_combobox.current_text().to_std_string();
        if let Some(index) = language.find('&') { language.remove(index); }
        if let Some((_, locale)) = Locale::get_available_locales(&ASSETS_PATH.to_string_lossy())?.iter().find(|(x, _)| &language == x) {
            let file_name = format!("{}_{}", language, locale.language);
            let _ = settings_set_string(LANGUAGE, &file_name);
        }

        let theme_value = match self.general_theme_combobox.current_index() {
            1 => THEME_LIGHT,
            2 => THEME_DARK,
            _ => THEME_OS,
        };
        let _ = settings_set_string(THEME, theme_value);

        let _ = settings_set_string(UPDATE_CHANNEL, &self.extra_network_update_channel_combobox.current_text().to_std_string());

        let _ = settings_set_string(FONT_NAME, &self.font_data.borrow().0);
        let _ = settings_set_i32(FONT_SIZE, self.font_data.borrow().1);

        // Save spinboxes.
        let _ = settings_set_i32(AUTOSAVE_AMOUNT, self.extra_packfile_autosave_amount_spinbox.value());
        let _ = settings_set_i32(AUTOSAVE_INTERVAL, self.extra_packfile_autosave_interval_spinbox.value());

        // Save all checkboxes.
        for (key, checkbox) in &self.checkboxes {
            let _ = settings_set_bool(key, checkbox.is_checked());
        }

        // Save AI keys.
        let _ = settings_set_string(AI_API_URL, &self.ai_api_url_line_edit.text().to_std_string());
        let _ = settings_set_string(AI_API_KEY, &self.ai_api_key_line_edit.text().to_std_string());
        let _ = settings_set_string(AI_MODEL, &self.ai_model_line_edit.text().to_std_string());
        let _ = settings_set_string(DEEPL_API_KEY, &self.deepl_api_key_line_edit.text().to_std_string());

        // Save colours.
        let q_settings = QSettings::new();
        for (key, button) in &self.colour_buttons {
            q_settings.set_value(
                &QString::from_std_str(key),
                &QVariant::from_q_string(&button.palette().color_1a(ColorRole::Window).name_1a(NameFormat::HexArgb)),
            );
        }
        q_settings.sync();

        self.warn_about_paths_blocked_by_sandbox();

        Ok(())
    }

    /// This function warns the user about configured paths that we cannot read because the Flatpak
    /// sandbox is blocking them, and tells them how to grant us access to those paths.
    ///
    /// Only paths belonging to other Flatpak apps are checked, as those are the ones our `host`
    /// filesystem permission doesn't cover. Any other unreadable path is just a wrong path.
    unsafe fn warn_about_paths_blocked_by_sandbox(&self) {
        if !sandbox::is_sandboxed() {
            return;
        }

        let mut paths = vec![
            self.paths_config_line_edit.text().to_std_string(),
            self.paths_mymod_line_edit.text().to_std_string(),
            self.paths_secondary_line_edit.text().to_std_string(),
        ];

        paths.extend(self.paths_games_line_edits.values().map(|line_edit| line_edit.text().to_std_string()));
        paths.extend(self.paths_asskit_line_edits.values().map(|line_edit| line_edit.text().to_std_string()));

        let blocked_paths = paths.iter()
            .filter(|path| !path.is_empty() && sandbox::owner_app_data_path(Path::new(path)).is_some())
            .filter_map(|path| sandbox::missing_permission_command(Path::new(path)).map(|command| (path.to_owned(), command)))
            .collect::<Vec<_>>();

        if !blocked_paths.is_empty() {
            for (path, _) in &blocked_paths {
                warn!("The Flatpak sandbox is blocking our access to the configured path: {path}.");
            }

            show_dialog_flatpak_permissions(&self.dialog, &blocked_paths);
        }
    }

    /// This function updates the path you have for the provided game (or mymod, if you pass it `None`)
    /// with the one you select in a `FileDialog`.
    unsafe fn update_entry_path(&self, game: &str, is_asskit_path: bool) {

        // We check if we have a game or not. If we have it, update the `LineEdit` for that game.
        // If we don't, update the `LineEdit` for `MyMod`s path.
        let (line_edit, is_file) = if is_asskit_path {
            match self.paths_asskit_line_edits.get(game) {
                Some(line_edit) => (line_edit, false),
                None => match game {
                    MYMOD_BASE_PATH => (&self.paths_mymod_line_edit, false),
                    SECONDARY_PATH => (&self.paths_secondary_line_edit, false),
                    _ => return,
                }
            }
        } else {
            match self.paths_games_line_edits.get(game) {
                Some(line_edit) => (line_edit, false),
                None => match game {
                    CUSTOM_CONFIG_PATH_KEY => (&self.paths_config_line_edit, false),
                    MYMOD_BASE_PATH => (&self.paths_mymod_line_edit, false),
                    SECONDARY_PATH => (&self.paths_secondary_line_edit, false),
                    _ => return,
                }
            }
        };

        // Create the `FileDialog` and configure it.
        let title = if is_file { qtr("settings_select_file") } else { qtr("settings_select_folder") };
        let file_dialog = QFileDialog::from_q_widget_q_string(
            &self.dialog,
            &title,
        );

        if !is_file {
            file_dialog.set_file_mode(FileMode::Directory);
            file_dialog.set_options(QFlags::from(QFileDialogOption::ShowDirsOnly));
        }

        // Get the old Path, if exists.
        let old_path = line_edit.text().to_std_string();

        // If said path is not empty, and is a dir, set it as the initial directory.
        if !old_path.is_empty() && Path::new(&old_path).is_dir() {
            file_dialog.set_directory_q_string(&line_edit.text());
        }

        // If the game path is set and the assembly kit path it isn't, use the game path to begin with.
        else if is_asskit_path {
            if let Some(line_edit) = self.paths_games_line_edits.get(game) {
                let old_game_path = line_edit.text().to_std_string();
                if !old_game_path.is_empty() && Path::new(&old_game_path).is_dir() {
                    file_dialog.set_directory_q_string(&line_edit.text());
                }
            }
        }

        // Run it and expect a response (1 => Accept, 0 => Cancel).
        if file_dialog.exec() == 1 {

            // Get the path of the selected file.
            let selected_files = file_dialog.selected_files();
            let path = selected_files.at(0);

            // Add the Path to the LineEdit.
            line_edit.set_text(path);

            if sandbox::is_sandboxed() {
                let path = path.to_std_string();
                info!("Path returned by the file dialog while sandboxed: {path} (readable: {}).", sandbox::is_path_readable(Path::new(&path)));
            }
        }
    }

    unsafe fn add_rpfm_to_runcher_tools(&self) -> Result<()> {
        let runcher_config_path = match ProjectDirs::from("com", "FrodoWazEre", "runcher") {
            Some(proj_dirs) => Ok(proj_dirs.config_dir().to_path_buf()),
            None => Err(anyhow!("Failed to get Runcher's config path."))
        }?;
        let fallback_config_path = config_path()?;
        let config_path = Some(runcher_config_path);
        let mut tools = Tools::load(&config_path, &fallback_config_path)?;

        match tools.tools_mut().iter_mut().find(|tool| tool.path().ends_with("rpfm_ui.exe")) {
            Some(tool) => {

                let exe = std::env::current_exe()?;
                if tool.path() != &exe {
                    tool.set_path(exe);
                }
            },
            None => {
                let mut tool = Tool::default();
                tool.set_name("RPFM".to_string());
                tool.set_path(std::env::current_exe()?);
                tool.set_games(SupportedGames::default().game_keys().iter().map(|x| x.to_string()).collect::<Vec<_>>());

                tools.tools_mut().push(tool);
            },
        }

        tools.save(&config_path, &fallback_config_path)?;

        Ok(())
    }
}

/// Creates a QLabel with the setting name and an optional inline description (tip) below it.
unsafe fn new_setting_label(container: &QBox<QWidget>, key: &str, tip_key: &str) -> QBox<QLabel> {
    let text = tr(key);
    let label = if tip_key.is_empty() {
        let l = QLabel::from_q_string_q_widget(&qtr(key), container);
        l.set_accessible_name(&QString::from_std_str(&text));
        l
    } else {
        let tip = tr(tip_key);
        // Tips are inserted into a RichText label, so literal newlines from the .ftl source
        // would be collapsed by the HTML renderer. Convert them to `<br>` so multi-line tips
        // (e.g. lists of example URLs) keep their layout.
        let tip_html = tip.replace('\n', "<br>");
        let rich = format!(
            "{}<br><span style='color: gray; font-size: small; font-style: italic; margin-top: 4px;'>{}</span>",
            text, tip_html
        );
        let l = QLabel::from_q_string_q_widget(&QString::from_std_str(rich), container);
        l.set_text_format(qt_core::TextFormat::RichText);
        l.set_word_wrap(true);
        l.set_accessible_name(&QString::from_std_str(&text));
        l.set_accessible_description(&QString::from_std_str(&tip));
        l
    };
    label
}

/// Creates a checkbox setting row and inserts into the checkboxes map keyed by `settings_key`.
unsafe fn new_setting_checkbox(
    checkboxes: &mut BTreeMap<String, QBox<QCheckBox>>,
    vbox: &QBox<QVBoxLayout>,
    container: &QBox<QWidget>,
    settings_key: &str,
    label_key: &str,
    tip_key: &str,
) {
    let label = new_setting_label(container, label_key, tip_key);
    let checkbox = QCheckBox::from_q_widget(container);
    setting_row!(vbox, container, label, checkbox);

    // On Linux/macOS, program updates are managed outside RPFM itself.
    if cfg!(any(target_os = "linux", target_os = "macos")) && settings_key == CHECK_UPDATES_ON_START {
        container.set_visible(false);
    }

    // Hidden settings.
    if settings_key == PACKFILE_TREEVIEW_RESIZE_TO_FIT {
        container.set_visible(false);
    }

    checkboxes.insert(settings_key.to_owned(), checkbox);
}

/// Creates a colour pair row: label + [light_btn | dark_btn] side by side, inserting both buttons into the map.
unsafe fn new_setting_colour_pair(
    colour_buttons: &mut BTreeMap<String, QBox<QPushButton>>,
    vbox: &QBox<QVBoxLayout>,
    container: &QBox<QWidget>,
    label_key: &str,
    tip_key: &str,
    light_key: &str,
    dark_key: &str,
) {
    let light_btn = QPushButton::from_q_widget(container);
    let dark_btn = QPushButton::from_q_widget(container);
    light_btn.set_auto_fill_background(true);
    dark_btn.set_auto_fill_background(true);
    light_btn.set_minimum_width(32);
    dark_btn.set_minimum_width(32);

    let label = new_setting_label(container, label_key, tip_key);
    let pair = QWidget::new_1a(container);
    let lay = create_grid_layout(pair.static_upcast());
    lay.set_contents_margins_4a(0, 0, 0, 0);
    lay.set_spacing(4);
    lay.add_widget_5a(&light_btn, 0, 0, 1, 1);
    lay.add_widget_5a(&dark_btn, 0, 1, 1, 1);
    lay.set_column_stretch(2, 1);
    setting_row!(vbox, container, label, pair);

    colour_buttons.insert(light_key.to_owned(), light_btn);
    colour_buttons.insert(dark_key.to_owned(), dark_btn);
}

unsafe fn new_setting_combobox(vbox: &QBox<QVBoxLayout>, container: &QBox<QWidget>, key: &str, tip_key: &str, values: &[&str]) -> QBox<QComboBox> {
    let label = new_setting_label(container, key, tip_key);
    let combobox = QComboBox::new_1a(container);
    for value in values {
        combobox.add_item_q_string(&QString::from_std_str(value));
    }
    setting_row!(vbox, container, label, combobox);

    // On Linux/macOS, program updates are managed outside RPFM itself.
    if cfg!(any(target_os = "linux", target_os = "macos")) && key == "settings_update_channel" {
        container.set_visible(false);
    }

    combobox
}

unsafe fn new_setting_spinbox(vbox: &QBox<QVBoxLayout>, container: &QBox<QWidget>, key: &str, tip_key: &str) -> QBox<QSpinBox> {
    let label = new_setting_label(container, key, tip_key);
    let spinbox = QSpinBox::new_1a(container);
    setting_row!(vbox, container, label, spinbox);
    spinbox
}

/// Creates a line edit setting row: label with description on the left, text input on the right.
unsafe fn new_setting_line_edit(
    vbox: &QBox<QVBoxLayout>,
    container: &QBox<QWidget>,
    label_key: &str,
    tip_key: &str,
) -> QBox<QLineEdit> {
    let label = new_setting_label(container, label_key, tip_key);
    let line_edit = QLineEdit::from_q_widget(container);
    setting_row!(vbox, container, label, line_edit);
    line_edit
}

/// Creates a button setting row: label with description on the left, action button on the right.
unsafe fn new_setting_button(
    vbox: &QBox<QVBoxLayout>,
    container: &QBox<QWidget>,
    label_key: &str,
    tip_key: &str,
    button_key: &str,
) -> QBox<QPushButton> {
    let label = new_setting_label(container, label_key, tip_key);
    let button = QPushButton::from_q_string_q_widget(&qtr(button_key), container);
    setting_row!(vbox, container, label, button);
    button
}

/// Like [`new_setting_button`], but with a read-only value (e.g. a folder size) shown right
/// before the button. Returns `(button, value_label)`; set the value via `value_label.set_text`.
unsafe fn new_setting_button_with_value(
    vbox: &QBox<QVBoxLayout>,
    container: &QBox<QWidget>,
    label_key: &str,
    tip_key: &str,
    button_key: &str,
) -> (QBox<QPushButton>, QBox<QLabel>) {
    let label = new_setting_label(container, label_key, tip_key);
    let value_label = QLabel::from_q_string_q_widget(&QString::from_std_str(""), container);
    let button = QPushButton::from_q_string_q_widget(&qtr(button_key), container);

    let pair = QWidget::new_1a(container);
    let lay = create_grid_layout(pair.static_upcast());
    lay.set_contents_margins_4a(0, 0, 0, 0);
    lay.set_spacing(8);
    lay.add_widget_5a(&value_label, 0, 0, 1, 1);
    lay.add_widget_5a(&button, 0, 1, 1, 1);
    setting_row!(vbox, container, label, pair);

    (button, value_label)
}

/// Returns the current autosave folder size as a localized human-readable string (empty on error).
pub(crate) fn autosave_folder_size_text() -> String {
    backup_autosave_path().ok()
        .and_then(|path| fs_extra::dir::get_size(path).ok())
        .map(|bytes| unsafe { QLocale::system().formatted_data_size_1a(bytes as i64).to_std_string() })
        .unwrap_or_default()
}

/// Creates a path row inside a QGridLayout at a specific row: label + line edit + "..." button.
/// The placeholder text uses `qtre` with the game display name as a replacement.
unsafe fn new_setting_grid_path(
    grid: &QBox<qt_widgets::QGridLayout>,
    parent: &QBox<QWidget>,
    row: i32,
    label_key: &str,
    placeholder_key: &str,
    game_name: &str,
) -> (QBox<QLineEdit>, QBox<QPushButton>) {
    let label = QLabel::from_q_string_q_widget(&qtr(label_key), parent);
    let line_edit = QLineEdit::from_q_widget(parent);
    let button = QPushButton::from_q_string_q_widget(&QString::from_std_str("..."), parent);
    line_edit.set_placeholder_text(&qtre(placeholder_key, &[game_name]));
    grid.add_widget_5a(&label, row, 0, 1, 1);
    grid.add_widget_5a(&line_edit, row, 1, 1, 1);
    grid.add_widget_5a(&button, row, 2, 1, 1);
    (line_edit, button)
}

/// Creates a path setting row: label + line edit + "..." browse button.
unsafe fn new_setting_path(
    vbox: &QBox<QVBoxLayout>,
    container: &QBox<QWidget>,
    label_key: &str,
    placeholder_key: &str,
) -> (QBox<QLineEdit>, QBox<QPushButton>) {
    let label = QLabel::from_q_string_q_widget(&qtr(label_key), container);
    let line_edit = QLineEdit::from_q_widget(container);
    let button = QPushButton::from_q_string_q_widget(&QString::from_std_str("..."), container);
    line_edit.set_placeholder_text(&qtr(placeholder_key));
    setting_row!(vbox, container, label, line_edit, button);
    (line_edit, button)
}

unsafe fn new_category_button(nav_widget: &QBox<QWidget>, nav_layout: &QBox<QVBoxLayout>, key: &&str) -> QBox<QPushButton> {
    let btn = QPushButton::from_q_string_q_widget(&qtr(key), nav_widget);
    btn.set_flat(true);
    btn.set_checkable(true);
    btn.set_minimum_height(30);
    btn.set_style_sheet(&QString::from_std_str("QPushButton { text-align: left; padding: 4px 8px; } QPushButton:checked { font-weight: bold; }"));
    nav_layout.add_widget_1a(&btn);
    btn
}
