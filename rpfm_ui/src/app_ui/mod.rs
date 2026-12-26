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
Module with all the code related to the main `AppUI`.

This module contains all the code needed to initialize the main Window and its menus.
!*/

use qt_widgets::QAbstractItemView;
use qt_widgets::QApplication;
use qt_widgets::QCheckBox;
use qt_widgets::QComboBox;
use qt_widgets::QDialog;
use qt_widgets::QDialogButtonBox;
use qt_widgets::q_dialog_button_box::{ButtonRole, StandardButton};
use qt_widgets::QFileDialog;
use qt_widgets::QGroupBox;
use qt_widgets::QGridLayout;
use qt_widgets::QLabel;
use qt_widgets::QLineEdit;
use qt_widgets::QListView;
use qt_widgets::QMainWindow;
use qt_widgets::QMenu;
use qt_widgets::QSpinBox;
use qt_widgets::{q_message_box, QMessageBox};
use qt_widgets::QScrollArea;
use qt_widgets::QProgressDialog;
use qt_widgets::QPushButton;
use qt_widgets::QSplitter;
use qt_widgets::QTabWidget;
use qt_widgets::QTableWidget;
use qt_widgets::QTableWidgetItem;
use qt_widgets::QTreeView;
use qt_widgets::QToolButton;
use qt_widgets::QWidget;

use qt_gui::QAction;
use qt_gui::QActionGroup;
use qt_gui::QGuiApplication;
use qt_gui::QIcon;
use qt_gui::QStandardItem;
use qt_gui::QStandardItemModel;

use qt_core::QTimer;
use qt_core::WindowModality;
use qt_core::ContextMenuPolicy;
use qt_core::QBox;
use qt_core::QEventLoop;
use qt_core::QListOfInt;
use qt_core::QListOfQObject;
use qt_core::QListOfQString;
use qt_core::QPointerOfQObject;
use qt_core::QPtr;
use qt_core::QRegularExpression;
use qt_core::{SlotNoArgs, SlotOfBool};
use qt_core::QSortFilterProxyModel;
use qt_core::SortOrder;
use qt_core::QString;
use qt_core::QVariant;

use cpp_core::CppBox;
use cpp_core::Ptr;

use anyhow::{anyhow, Result};
use getset::Getters;
use itertools::Itertools;
use self_update::cargo_crate_version;
use time::OffsetDateTime;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::ffi::OsStr;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{atomic::Ordering, RwLock};
use std::time::Instant;

use rpfm_extensions::merge::{MergeConflict, MergeResolution};
use rpfm_extensions::startpos::generator::SUPPORTED_GAMES as STARTPOS_GENERATOR_GAMES;

use rpfm_ipc::api::files::{CreateFile, FileRef, FileSource, GetViewData, NewFileKind, OpenInExternalProgram, ViewData};
use rpfm_ipc::api::packs::{ClosePack, CloseAllPacks, GetPackSettings, NewPack, OpenPack, UpdatePack};
use rpfm_ipc::api::schema::GetMissingDefinitions;
use rpfm_ipc::api::session::{GetDependenciesInfo, ListDependencyTables, RebuildDependencies, SetGame};
use rpfm_ipc::api::tables::GetColumnValues;
use rpfm_ipc::api::diagnostics::DiagnosticLevel;
use rpfm_ipc::api::tools::{ExtractStartposTables, FinishStartpos, GenerateStartpos, GetStartposCampaigns, KeepStartposCampaign, OptimizePack, StartStartpos, StartposIssue, UpdateAnimIds, ValidateStartpos, optimizer_option_values};
use rpfm_ipc::settings_keys::*;
use rpfm_ipc::helpers::{ContainerInfo, DataSource, NewFile};

use rpfm_lib::files::{animpack, ContainerPath, FileType, RFileDecoded, loc, text, pack::*, portrait_settings, text::TextFormat};
use rpfm_lib::games::{pfh_file_type::PFHFileType, supported_games::*};
use rpfm_telemetry::*;
use rpfm_lib::utils::*;

use rpfm_ui_common::utils::{create_grid_layout, find_widget, load_template};
use rpfm_ui_common::{ASSETS_PATH, PROGRAM_PATH};
use rpfm_ui_common::clone;
use rpfm_ui_common::FULL_DATE_FORMAT;
use rpfm_ui_common::icons::IconType;

use crate::CENTRAL_COMMAND;
use crate::communications::{THREADS_COMMUNICATION_ERROR, call_api, call_api_async, run_job, pack_details, pack_operational_mode, open_packs, save_pack, api_result, file_exists, folder_exists};
use crate::dependencies_ui::DependenciesUI;
use crate::diagnostics_ui::DiagnosticsUI;
use crate::ffi::*;
use crate::FIRST_GAME_CHANGE_DONE;
use crate::GAME_SELECTED;
use crate::global_search_ui::GlobalSearchUI;
use crate::NEW_FILE_VIEW_CREATED;
use crate::pack_tree::{BuildData, new_pack_file_tooltip, PackTree, TreeViewOperation};
use crate::packedfile_views::{anim_fragment_battle::*, animpack::*, anims_table::*, audio::FileAudioView, bmd::FileBMDView, decoder::*, dependencies_manager::*, esf::*, external::*, group_formations::*, image::*, matched_combat::*, FileView, packfile::PackFileExtraView, packfile_settings::*, portrait_settings::PortraitSettingsView, rigidmodel::*, SpecialView, table::*, text::*, unit_variant::*, video::*, View, ViewType, vmd::*};
use crate::packfile_contents_ui::PackFileContentsUI;
use crate::references_ui::ReferencesUI;
use crate::STATUS_BAR;
use crate::SUPPORTED_GAMES;
use crate::TAB_SPLITTER;
use crate::TREEVIEW_ICONS;
use crate::UI_STATE;
use crate::settings_ui::backend::*;
use crate::ui::GameSelectedIcons;
use crate::ui_state::OperationalMode;
use crate::utils::*;
use crate::welcome_page_ui::WelcomePageUI;

#[cfg(feature = "support_uic")]
use crate::packedfile_views::uic::*;

const NEW_FILE_VIEW_DEBUG: &str = "rpfm_ui/ui_templates/new_file_dialog.ui";
const NEW_FILE_VIEW_RELEASE: &str = "ui/new_file_dialog.ui";

const PACK_MAP_VIEW_DEBUG: &str = "rpfm_ui/ui_templates/pack_map_dialog.ui";
const PACK_MAP_VIEW_RELEASE: &str = "ui/pack_map_dialog.ui";

const MERGE_CONFLICTS_VIEW_DEBUG: &str = "rpfm_ui/ui_templates/merge_conflicts_dialog.ui";
const MERGE_CONFLICTS_VIEW_RELEASE: &str = "ui/merge_conflicts_dialog.ui";

const BUILD_STARPOS_VIEW_DEBUG: &str = "rpfm_ui/ui_templates/build_starpos_view.ui";
const BUILD_STARPOS_VIEW_RELEASE: &str = "ui/build_starpos_view.ui";

/// Result of the Build Startpos dialog when the startpos is to be generated by RPFM instead of the game.
const STARTPOS_GENERATE: i32 = 2;

/// Issues listed at most when reporting problems in the startpos tables.
const MAX_LISTED_STARTPOS_ISSUES: usize = 50;

const UPDATE_ANIM_IDS_VIEW_DEBUG: &str = "rpfm_ui/ui_templates/update_anim_ids_dialog.ui";
const UPDATE_ANIM_IDS_VIEW_RELEASE: &str = "ui/update_anim_ids_dialog.ui";

const OPTIMIZER_VIEW_DEBUG: &str = "rpfm_ui/ui_templates/optimizer_dialog.ui";
const OPTIMIZER_VIEW_RELEASE: &str = "ui/optimizer_dialog.ui";

pub mod connections;
pub mod slots;
pub mod tips;

//-------------------------------------------------------------------------------//
//                              Enums & Structs
//-------------------------------------------------------------------------------//

/// A deferred request to open one or more PackFiles.
///
/// Open-pack slots enqueue one of these and trigger `timer_open_pack_dispatch`;
/// the dispatcher slot drains the queue from a clean call stack so we never
/// re-enter `open_packfile` from inside another in-flight blocking IPC.
/// Identifies one of the two independent tab strips shown when split view is enabled.
///
/// A given file can only be open in one pane at a time; see `AppUI::open_packedfile`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Primary,
    Secondary,
}

#[derive(Debug, Clone)]
pub struct PendingOpenRequest {
    pub paths: Vec<PathBuf>,
    pub game_folder: String,
    pub additive: bool,
    pub trigger_diagnostics: bool,
}

/// This struct contains all the pointers we need to access to all the static widgets/actions created at the start of the program.
///
/// This means every widget/action that's static and created on start (menus, window,...) should be here.
#[derive(Debug, Getters)]
#[getset(get = "pub")]
pub struct AppUI {

    //-------------------------------------------------------------------------------//
    // Main Window.
    //-------------------------------------------------------------------------------//
    main_window: QBox<QMainWindow>,
    tab_bar_packed_file_splitter: QBox<QSplitter>,
    tab_bar_packed_file: QBox<QTabWidget>,
    tab_bar_packed_file_2: QBox<QTabWidget>,
    /// Pane new file views open in. Follows keyboard focus, and keeps its value while focus is outside both panes.
    active_pane: Cell<Pane>,
    welcome_page_ui: crate::welcome_page_ui::WelcomePageUI,
    shortcuts: CppBox<QListOfQObject>,
    message_widget: QPtr<QWidget>,

    //-------------------------------------------------------------------------------//
    // `MenuBar` menus.
    //-------------------------------------------------------------------------------//
    menu_bar_packfile: QPtr<QMenu>,
    menu_bar_mymod: QPtr<QMenu>,
    menu_bar_view: QPtr<QMenu>,
    menu_bar_debug: QPtr<QMenu>,

    //-------------------------------------------------------------------------------//
    // Command Palette actions.
    //-------------------------------------------------------------------------------//
    command_palette_open_files: QPtr<QAction>,
    command_palette_open_commands: QPtr<QAction>,

    //-------------------------------------------------------------------------------//
    // `PackFile` menu.
    //-------------------------------------------------------------------------------//
    packfile_new_packfile: QPtr<QAction>,
    packfile_open_packfiles: QPtr<QAction>,
    packfile_open_and_merge_packs: QPtr<QAction>,
    packfile_load_all_ca_packfiles: QPtr<QAction>,
    packfile_open_recent: QBox<QMenu>,
    packfile_open_from_content: QBox<QMenu>,
    packfile_open_from_secondary: QBox<QMenu>,
    packfile_open_from_data: QBox<QMenu>,
    packfile_open_from_autosave: QBox<QMenu>,
    packfile_close_pack_menu: QBox<QMenu>,
    packfile_save_pack_menu: QBox<QMenu>,
    packfile_save_pack_as_menu: QBox<QMenu>,
    packfile_save_all: QPtr<QAction>,
    packfile_save_current: QPtr<QAction>,
    packfile_select_session: QPtr<QAction>,
    packfile_settings: QPtr<QAction>,
    packfile_quit: QPtr<QAction>,

    //-------------------------------------------------------------------------------//
    // `MyMod` menu.
    //-------------------------------------------------------------------------------//
    mymod_open_mymod_folder: QPtr<QAction>,
    mymod_new: QPtr<QAction>,
    mymod_import_all: QPtr<QAction>,
    mymod_export_all: QPtr<QAction>,

    mymod_open_pharaoh_dynasties: QPtr<QMenu>,
    mymod_open_pharaoh: QPtr<QMenu>,
    mymod_open_warhammer_3: QPtr<QMenu>,
    mymod_open_troy: QPtr<QMenu>,
    mymod_open_three_kingdoms: QPtr<QMenu>,
    mymod_open_warhammer_2: QPtr<QMenu>,
    mymod_open_warhammer: QPtr<QMenu>,
    mymod_open_thrones_of_britannia: QPtr<QMenu>,
    mymod_open_attila: QPtr<QMenu>,
    mymod_open_rome_2: QPtr<QMenu>,
    mymod_open_shogun_2_complete_edition: QPtr<QMenu>,
    mymod_open_shogun_2: QPtr<QMenu>,
    mymod_open_napoleon: QPtr<QMenu>,
    mymod_open_empire: QPtr<QMenu>,

    //-------------------------------------------------------------------------------//
    // `View` menu.
    //-------------------------------------------------------------------------------//
    view_toggle_packfile_contents: QPtr<QAction>,
    view_toggle_global_search_panel: QPtr<QAction>,
    view_toggle_diagnostics_panel: QPtr<QAction>,
    view_toggle_dependencies_panel: QPtr<QAction>,
    view_toggle_references_panel: QPtr<QAction>,

    //-------------------------------------------------------------------------------//
    // `Game Selected` menu.
    //-------------------------------------------------------------------------------//
    game_selected_launch_game: QPtr<QAction>,

    game_selected_open_game_data_folder: QPtr<QAction>,
    game_selected_open_game_assembly_kit_folder: QPtr<QAction>,
    game_selected_open_config_folder: QPtr<QAction>,

    game_selected_pharaoh_dynasties: QPtr<QAction>,
    game_selected_pharaoh: QPtr<QAction>,
    game_selected_warhammer_3: QPtr<QAction>,
    game_selected_troy: QPtr<QAction>,
    game_selected_three_kingdoms: QPtr<QAction>,
    game_selected_warhammer_2: QPtr<QAction>,
    game_selected_warhammer: QPtr<QAction>,
    game_selected_thrones_of_britannia: QPtr<QAction>,
    game_selected_attila: QPtr<QAction>,
    game_selected_rome_2: QPtr<QAction>,
    game_selected_shogun_2_complete_edition: QPtr<QAction>,
    game_selected_shogun_2: QPtr<QAction>,
    game_selected_napoleon: QPtr<QAction>,
    game_selected_empire: QPtr<QAction>,
    game_selected_arena: QPtr<QAction>,

    game_selected_group: QBox<QActionGroup>,

    //-------------------------------------------------------------------------------//
    // `Game Selected` menu (continued).
    //-------------------------------------------------------------------------------//
    game_selected_generate_dependencies_cache: QPtr<QAction>,

    //-------------------------------------------------------------------------------//
    // `Tools` menu.
    //-------------------------------------------------------------------------------//
    tools_faction_painter: QPtr<QAction>,
    tools_unit_editor: QPtr<QAction>,
    tools_translator: QPtr<QAction>,
    tools_ceo_builder: QPtr<QAction>,

    //-------------------------------------------------------------------------------//
    // `About` menu.
    //-------------------------------------------------------------------------------//
    about_about_qt: QPtr<QAction>,
    about_about_rpfm: QPtr<QAction>,
    about_check_updates: QPtr<QAction>,

    //-------------------------------------------------------------------------------//
    // "Debug" menu.
    //-------------------------------------------------------------------------------//
    debug_update_current_schema_from_asskit: QPtr<QAction>,
    debug_import_schema_patch: QPtr<QAction>,
    debug_reload_style_sheet: QPtr<QAction>,

    //-------------------------------------------------------------------------------//
    // Extra stuff
    //-------------------------------------------------------------------------------//
    timer_server_status: QBox<QTimer>,

    /// Connection check timer & company, for the initial connection to the server.
    timer_connection_check: QBox<QTimer>,
    connection_deadline: Rc<Cell<Instant>>,
    connection_finalized: Rc<Cell<bool>>,

    /// When to warn that Windows may be blocking the unsigned server. Only set on Windows release builds.
    server_blocked_warning_deadline: Rc<Cell<Option<Instant>>>,

    /// Single-shot timer that fires the deferred open-pack dispatcher.
    /// See `request_open_packfile` and the dispatcher slot in `slots.rs`.
    timer_open_pack_dispatch: QBox<QTimer>,
    pending_open_requests: Rc<RefCell<VecDeque<PendingOpenRequest>>>,
    dispatch_open_in_progress: Rc<Cell<bool>>,

    tab_bar_packed_file_context_menu: QBox<QMenu>,
    tab_bar_packed_file_close: QPtr<QAction>,
    tab_bar_packed_file_close_all: QPtr<QAction>,
    tab_bar_packed_file_close_all_other: QPtr<QAction>,
    tab_bar_packed_file_close_all_left: QPtr<QAction>,
    tab_bar_packed_file_close_all_right: QPtr<QAction>,
    tab_bar_packed_file_prev: QPtr<QAction>,
    tab_bar_packed_file_next: QPtr<QAction>,
    tab_bar_packed_file_import_from_dependencies: QPtr<QAction>,
    tab_bar_packed_file_toggle_quick_notes: QPtr<QAction>,
    tab_bar_packed_file_open_in_other_pane: QPtr<QAction>,
    tab_bar_packed_file_merge_panes: QPtr<QAction>,

    /// Holds a `QPointer` to the last focused widget at the moment the main window is
    /// disabled, so we can restore focus when it's re-enabled.
    ///
    /// We use the real `QPointer<QObject>` here (and not a plain `QPtr<QWidget>`) because
    /// the focused widget may be an inline cell editor that gets destroyed by Qt while
    /// the save's blocking IPC call spins the event loop. `QPointer` auto-nulls on
    /// `QObject` deletion; the `QPtr` exposed by the `ritual` bindings does not.
    focused_widget: Rc<RwLock<Option<CppBox<QPointerOfQObject>>>>,
    disabled_counter: Rc<RwLock<u32>>,
}

//-------------------------------------------------------------------------------//
//                             Implementations
//-------------------------------------------------------------------------------//

/// Implementation of `AppUI`.
impl AppUI {

    /// This function creates an entire `AppUI` struct. Used to create the entire UI at start.
    pub unsafe fn new() -> Self {

        // Initialize and configure the main window.
        let main_window = new_q_main_window_custom_safe(are_you_sure);
        let widget = QWidget::new_1a(&main_window);
        let layout = create_grid_layout(widget.static_upcast());
        main_window.set_central_widget(&widget);
        main_window.resize_2a(1300, 800);
        QGuiApplication::set_window_icon(&QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/rpfm.png", ASSETS_PATH.to_string_lossy()))));

        // Get the menu and status bars.
        let menu_bar = main_window.menu_bar();
        let status_bar = main_window.status_bar();
        let message_widget = kmessage_widget_new_safe(&widget.as_ptr());

        // The splitter hosts both tab panes side by side. Each pane is only shown while it has
        // tabs open (see `toggle_welcome_visibility`), so pane 2 starts hidden.
        let tab_bar_packed_file_splitter = QSplitter::from_q_widget(&widget);
        TAB_SPLITTER.store(tab_bar_packed_file_splitter.as_mut_raw_ptr(), Ordering::SeqCst);
        layout.add_widget_5a(&tab_bar_packed_file_splitter, 0, 0, 1, 1);
        layout.add_widget_5a(&message_widget, 1, 0, 1, 1);
        layout.set_row_stretch(0, 10);

        let tab_bar_packed_file = QTabWidget::new_1a(&tab_bar_packed_file_splitter);
        tab_bar_packed_file.set_tabs_closable(true);
        tab_bar_packed_file.set_movable(true);
        tab_bar_packed_file.set_context_menu_policy(ContextMenuPolicy::CustomContextMenu);

        let tab_bar_packed_file_2 = QTabWidget::new_1a(&tab_bar_packed_file_splitter);
        tab_bar_packed_file_2.set_tabs_closable(true);
        tab_bar_packed_file_2.set_movable(true);
        tab_bar_packed_file_2.set_context_menu_policy(ContextMenuPolicy::CustomContextMenu);
        tab_bar_packed_file_2.hide();

        status_bar.set_size_grip_enabled(false);

        // Welcome widget, shown when no tabs are open in either pane.
        let welcome_page_ui = crate::welcome_page_ui::WelcomePageUI::new(&widget);
        layout.add_widget_5a(welcome_page_ui.welcome_widget(), 0, 0, 1, 1);
        tab_bar_packed_file_splitter.hide();
        welcome_page_ui.welcome_widget().show();

        STATUS_BAR.store(status_bar.as_mut_raw_ptr(), Ordering::SeqCst);

        let tab_bar_packed_file_context_menu = QMenu::from_q_widget(&tab_bar_packed_file);

        // Initialize shortcuts for the entire program.
        let shortcuts = QListOfQObject::new_0a();
        shortcut_collection_init_safe(&main_window.static_upcast::<qt_widgets::QWidget>().as_ptr(), shortcuts.as_ptr());

        // Create the Contextual Menu Actions.
        let tab_bar_packed_file_close = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "close_tab", "close_tab", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_close_all_left = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "close_other_tabs_left", "close_tabs_to_left", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_close_all_right = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "close_other_tabs_right", "close_tabs_to_right", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_close_all_other = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "close_other_tabs", "close_all_other_tabs", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_close_all = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "close_all_tabs", "close_all_tabs", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_prev = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "previus_tab", "prev_tab", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_next = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "next_tab", "next_tab", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_import_from_dependencies = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "import_from_dependencies", "import_from_dependencies", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_toggle_quick_notes = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "toggle_quick_notes", "toggle_quick_notes", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_open_in_other_pane = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "open_in_other_pane", "open_in_other_pane", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));
        let tab_bar_packed_file_merge_panes = add_action_to_menu(&tab_bar_packed_file_context_menu.static_upcast(), shortcuts.as_ref(), "file_tab", "merge_panes", "merge_panes", Some(tab_bar_packed_file.static_upcast::<qt_widgets::QWidget>()));

        tab_bar_packed_file_close.set_enabled(true);
        tab_bar_packed_file_close_all.set_enabled(true);
        tab_bar_packed_file_close_all_other.set_enabled(true);
        tab_bar_packed_file_close_all_left.set_enabled(true);
        tab_bar_packed_file_close_all_right.set_enabled(true);
        tab_bar_packed_file_prev.set_enabled(true);
        tab_bar_packed_file_next.set_enabled(true);
        tab_bar_packed_file_import_from_dependencies.set_enabled(true);
        tab_bar_packed_file_toggle_quick_notes.set_enabled(true);
        tab_bar_packed_file_open_in_other_pane.set_enabled(true);
        tab_bar_packed_file_merge_panes.set_enabled(true);

        tab_bar_packed_file_context_menu.insert_separator(&tab_bar_packed_file_prev);
        tab_bar_packed_file_context_menu.insert_separator(&tab_bar_packed_file_import_from_dependencies);
        tab_bar_packed_file_context_menu.insert_separator(&tab_bar_packed_file_open_in_other_pane);

        //-----------------------------------------------//
        // Menu bar.
        //-----------------------------------------------//

        // Create the `MenuBar` menus.
        let menu_bar_packfile = menu_bar.add_menu_q_string(&qtr("menu_bar_packfile"));
        let menu_bar_mymod = menu_bar.add_menu_q_string(&qtr("menu_bar_mymod"));
        let menu_bar_view = menu_bar.add_menu_q_string(&qtr("menu_bar_view"));
        let menu_bar_game_selected = menu_bar.add_menu_q_string(&qtr("menu_bar_game_selected"));
        let menu_bar_tools = menu_bar.add_menu_q_string(&qtr("menu_bar_tools"));
        let menu_bar_about = menu_bar.add_menu_q_string(&qtr("menu_bar_about"));

        // This menu is hidden unless you enable it.
        let menu_bar_debug = menu_bar.add_menu_q_string(&qtr("menu_bar_debug"));
        menu_bar_debug.menu_action().set_visible(false);

        //-----------------------------------------------//
        // Command Palette actions (not in any menu, just shortcuts).
        //-----------------------------------------------//
        let command_palette_open_files = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "command_palette", "open_file_palette", "command_palette_open_files", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let command_palette_open_commands = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "command_palette", "open_command_palette", "command_palette_open_commands", Some(main_window.static_upcast::<qt_widgets::QWidget>()));

        // Remove these from the menu — they're only needed for their shortcuts.
        menu_bar_packfile.remove_action(&command_palette_open_files);
        menu_bar_packfile.remove_action(&command_palette_open_commands);

        //-----------------------------------------------//
        // `PackFile` Menu.
        //-----------------------------------------------//

        // Populate the `PackFile` menu.
        let packfile_new_packfile = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "pack_menu", "new_pack", "new_packfile", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let packfile_open_packfiles = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "pack_menu", "open_packs", "open_packs", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let packfile_open_and_merge_packs = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "pack_menu", "open_and_merge_packs", "open_and_merge_packs", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let packfile_load_all_ca_packfiles = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "pack_menu", "load_all_ca_packs", "load_all_ca_packfiles", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let packfile_save_all = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "pack_menu", "save_all", "save_all", Some(main_window.static_upcast::<qt_widgets::QWidget>()));

        // Hidden action for the Ctrl+Shift+S shortcut.
        let packfile_save_current = add_action_to_widget(shortcuts.as_ref(), "pack_menu", "save_current", Some(main_window.static_upcast::<qt_widgets::QWidget>()));

        let packfile_open_recent = QMenu::from_q_string_q_widget(&qtr("open_recent"), &menu_bar_packfile);
        let packfile_open_from_content = QMenu::from_q_string_q_widget(&qtr("open_from_content"), &menu_bar_packfile);
        let packfile_open_from_secondary = QMenu::from_q_string_q_widget(&qtr("open_from_secondary"), &menu_bar_packfile);
        let packfile_open_from_data = QMenu::from_q_string_q_widget(&qtr("open_from_data"), &menu_bar_packfile);
        let packfile_open_from_autosave = QMenu::from_q_string_q_widget(&qtr("open_from_autosave"), &menu_bar_packfile);
        let packfile_close_pack_menu = QMenu::from_q_string_q_widget(&qtr("close_pack_menu"), &menu_bar_packfile);
        let packfile_save_pack_menu = QMenu::from_q_string_q_widget(&qtr("save_pack_menu"), &menu_bar_packfile);
        let packfile_save_pack_as_menu = QMenu::from_q_string_q_widget(&qtr("save_pack_as_menu"), &menu_bar_packfile);

        let packfile_select_session = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "pack_menu", "select_session", "select_session", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let packfile_settings = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "pack_menu", "settings", "settings", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let packfile_quit = add_action_to_menu(&menu_bar_packfile, shortcuts.as_ref(), "pack_menu", "quit", "quit", Some(main_window.static_upcast::<qt_widgets::QWidget>()));

        menu_bar_packfile.insert_menu(&packfile_save_all, &packfile_open_recent);
        menu_bar_packfile.insert_menu(&packfile_save_all, &packfile_open_from_content);
        menu_bar_packfile.insert_menu(&packfile_save_all, &packfile_open_from_secondary);
        menu_bar_packfile.insert_menu(&packfile_save_all, &packfile_open_from_data);
        menu_bar_packfile.insert_menu(&packfile_save_all, &packfile_open_from_autosave);
        menu_bar_packfile.insert_menu(&packfile_save_all, &packfile_close_pack_menu);
        menu_bar_packfile.insert_menu(&packfile_save_all, &packfile_save_pack_menu);
        menu_bar_packfile.insert_menu(&packfile_save_all, &packfile_save_pack_as_menu);

        menu_bar_packfile.insert_separator(packfile_open_recent.menu_action());
        menu_bar_packfile.insert_separator(packfile_close_pack_menu.menu_action());
        menu_bar_packfile.insert_separator(packfile_save_pack_menu.menu_action());
        menu_bar_packfile.insert_separator(&packfile_select_session);

        //-----------------------------------------------//
        // `MyMod` Menu.
        //-----------------------------------------------//
        let mymod_open_mymod_folder = add_action_to_menu(&menu_bar_mymod, shortcuts.as_ref(), "mymod_menu", "open_mymod_folder", "mymod_open_mymod_folder", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let mymod_new = add_action_to_menu(&menu_bar_mymod, shortcuts.as_ref(), "mymod_menu", "new_mymod", "mymod_new", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let mymod_import_all = add_action_to_menu(&menu_bar_mymod, shortcuts.as_ref(), "mymod_menu", "import_all_mymod", "mymod_import_all", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let mymod_export_all = add_action_to_menu(&menu_bar_mymod, shortcuts.as_ref(), "mymod_menu", "export_all_mymod", "mymod_export_all", Some(main_window.static_upcast::<qt_widgets::QWidget>()));

        menu_bar_mymod.add_separator();

        let mymod_open_pharaoh_dynasties = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_PHARAOH_DYNASTIES));
        let mymod_open_pharaoh = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_PHARAOH));
        let mymod_open_warhammer_3 = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_WARHAMMER_3));
        let mymod_open_troy = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_TROY));
        let mymod_open_three_kingdoms = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_THREE_KINGDOMS));
        let mymod_open_warhammer_2 = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_WARHAMMER_2));
        let mymod_open_warhammer = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_WARHAMMER));
        let mymod_open_thrones_of_britannia = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_THRONES_OF_BRITANNIA));
        let mymod_open_attila = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_ATTILA));
        let mymod_open_rome_2 = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_ROME_2));
        let mymod_open_shogun_2_complete_edition = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_SHOGUN_2_COMPLETE_EDITION));
        let mymod_open_shogun_2 = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_SHOGUN_2));
        let mymod_open_napoleon = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_NAPOLEON));
        let mymod_open_empire = menu_bar_mymod.add_menu_q_string(&QString::from_std_str(DISPLAY_NAME_EMPIRE));

        menu_bar_mymod.insert_separator(&mymod_new);

        mymod_new.set_enabled(false);
        mymod_import_all.set_enabled(false);
        mymod_export_all.set_enabled(false);

        mymod_open_pharaoh_dynasties.menu_action().set_visible(false);
        mymod_open_pharaoh.menu_action().set_visible(false);
        mymod_open_warhammer_3.menu_action().set_visible(false);
        mymod_open_troy.menu_action().set_visible(false);
        mymod_open_three_kingdoms.menu_action().set_visible(false);
        mymod_open_warhammer_2.menu_action().set_visible(false);
        mymod_open_warhammer.menu_action().set_visible(false);
        mymod_open_thrones_of_britannia.menu_action().set_visible(false);
        mymod_open_attila.menu_action().set_visible(false);
        mymod_open_rome_2.menu_action().set_visible(false);
        mymod_open_shogun_2_complete_edition.menu_action().set_visible(false);
        mymod_open_shogun_2.menu_action().set_visible(false);
        mymod_open_napoleon.menu_action().set_visible(false);
        mymod_open_empire.menu_action().set_visible(false);

        //-----------------------------------------------//
        // `View` Menu.
        //-----------------------------------------------//
        let view_toggle_packfile_contents = add_action_to_menu(&menu_bar_view, shortcuts.as_ref(), "view_menu", "pack_contents_panel", "view_toggle_packfile_contents", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let view_toggle_global_search_panel = add_action_to_menu(&menu_bar_view, shortcuts.as_ref(), "view_menu", "global_search_panel", "view_toggle_global_search_panel", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let view_toggle_diagnostics_panel = add_action_to_menu(&menu_bar_view, shortcuts.as_ref(), "view_menu", "diagnostics_panel", "view_toggle_diagnostics_panel", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let view_toggle_dependencies_panel = add_action_to_menu(&menu_bar_view, shortcuts.as_ref(), "view_menu", "dependencies_panel", "view_toggle_dependencies_panel", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let view_toggle_references_panel = add_action_to_menu(&menu_bar_view, shortcuts.as_ref(), "view_menu", "references_panel", "view_toggle_references_panel", Some(main_window.static_upcast::<qt_widgets::QWidget>()));

        view_toggle_packfile_contents.set_checkable(true);
        view_toggle_global_search_panel.set_checkable(true);
        view_toggle_diagnostics_panel.set_checkable(true);
        view_toggle_dependencies_panel.set_checkable(true);
        view_toggle_references_panel.set_checkable(true);

        //-----------------------------------------------//
        // `Game Selected` Menu.
        //-----------------------------------------------//
        let game_selected_launch_game = add_action_to_menu(&menu_bar_game_selected, shortcuts.as_ref(), "game_selected_menu", "launch_game", "game_selected_launch_game", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let game_selected_open_game_data_folder = add_action_to_menu(&menu_bar_game_selected, shortcuts.as_ref(), "game_selected_menu", "open_game_data_folder", "game_selected_open_game_data_folder", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let game_selected_open_game_assembly_kit_folder = add_action_to_menu(&menu_bar_game_selected, shortcuts.as_ref(), "game_selected_menu", "open_game_ak_folder", "game_selected_open_game_assembly_kit_folder", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let game_selected_open_config_folder = add_action_to_menu(&menu_bar_game_selected, shortcuts.as_ref(), "game_selected_menu", "open_rpfm_config_folder", "game_selected_open_config_folder", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let game_selected_generate_dependencies_cache = add_action_to_menu(&menu_bar_game_selected, shortcuts.as_ref(), "game_selected_menu", "generate_dependencies_cache", "game_selected_generate_dependencies_cache", Some(main_window.static_upcast::<qt_widgets::QWidget>()));

        let game_selected_pharaoh_dynasties = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_PHARAOH_DYNASTIES));
        let game_selected_pharaoh = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_PHARAOH));
        let game_selected_warhammer_3 = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_WARHAMMER_3));
        let game_selected_troy = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_TROY));
        let game_selected_three_kingdoms = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_THREE_KINGDOMS));
        let game_selected_warhammer_2 = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_WARHAMMER_2));
        let game_selected_warhammer = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_WARHAMMER));
        let game_selected_thrones_of_britannia = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_THRONES_OF_BRITANNIA));
        let game_selected_attila = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_ATTILA));
        let game_selected_rome_2 = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_ROME_2));
        let game_selected_shogun_2_complete_edition = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_SHOGUN_2_COMPLETE_EDITION));
        let game_selected_shogun_2 = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_SHOGUN_2));
        let game_selected_napoleon = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_NAPOLEON));
        let game_selected_empire = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_EMPIRE));
        let game_selected_arena = menu_bar_game_selected.add_action_q_string(&QString::from_std_str(DISPLAY_NAME_ARENA));

        game_selected_pharaoh_dynasties.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_PHARAOH_DYNASTIES).unwrap().icon_small()))).as_ref());
        game_selected_pharaoh.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_PHARAOH).unwrap().icon_small()))).as_ref());
        game_selected_warhammer_3.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_WARHAMMER_3).unwrap().icon_small()))).as_ref());
        game_selected_troy.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_TROY).unwrap().icon_small()))).as_ref());
        game_selected_three_kingdoms.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_THREE_KINGDOMS).unwrap().icon_small()))).as_ref());
        game_selected_warhammer_2.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_WARHAMMER_2).unwrap().icon_small()))).as_ref());
        game_selected_warhammer.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_WARHAMMER).unwrap().icon_small()))).as_ref());
        game_selected_thrones_of_britannia.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_THRONES_OF_BRITANNIA).unwrap().icon_small()))).as_ref());
        game_selected_attila.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_ATTILA).unwrap().icon_small()))).as_ref());
        game_selected_rome_2.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_ROME_2).unwrap().icon_small()))).as_ref());
        game_selected_shogun_2_complete_edition.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_SHOGUN_2_COMPLETE_EDITION).unwrap().icon_small()))).as_ref());
        game_selected_shogun_2.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_SHOGUN_2).unwrap().icon_small()))).as_ref());
        game_selected_napoleon.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_NAPOLEON).unwrap().icon_small()))).as_ref());
        game_selected_empire.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_EMPIRE).unwrap().icon_small()))).as_ref());
        game_selected_arena.set_icon(QIcon::from_q_string(&QString::from_std_str(format!("{}/icons/{}", ASSETS_PATH.to_string_lossy(), SUPPORTED_GAMES.game(KEY_ARENA).unwrap().icon_small()))).as_ref());

        let game_selected_group = QActionGroup::new(&menu_bar_game_selected);

        // Configure the `Game Selected` Menu.
        menu_bar_game_selected.insert_separator(&game_selected_pharaoh_dynasties);
        menu_bar_game_selected.insert_separator(&game_selected_arena);
        game_selected_group.add_action_q_action(&game_selected_pharaoh_dynasties);
        game_selected_group.add_action_q_action(&game_selected_pharaoh);
        game_selected_group.add_action_q_action(&game_selected_warhammer_3);
        game_selected_group.add_action_q_action(&game_selected_troy);
        game_selected_group.add_action_q_action(&game_selected_three_kingdoms);
        game_selected_group.add_action_q_action(&game_selected_warhammer_2);
        game_selected_group.add_action_q_action(&game_selected_warhammer);
        game_selected_group.add_action_q_action(&game_selected_thrones_of_britannia);
        game_selected_group.add_action_q_action(&game_selected_attila);
        game_selected_group.add_action_q_action(&game_selected_rome_2);
        game_selected_group.add_action_q_action(&game_selected_shogun_2_complete_edition);
        game_selected_group.add_action_q_action(&game_selected_shogun_2);
        game_selected_group.add_action_q_action(&game_selected_napoleon);
        game_selected_group.add_action_q_action(&game_selected_empire);
        game_selected_group.add_action_q_action(&game_selected_arena);
        game_selected_pharaoh_dynasties.set_checkable(true);
        game_selected_pharaoh.set_checkable(true);
        game_selected_warhammer_3.set_checkable(true);
        game_selected_troy.set_checkable(true);
        game_selected_three_kingdoms.set_checkable(true);
        game_selected_warhammer_2.set_checkable(true);
        game_selected_warhammer.set_checkable(true);
        game_selected_thrones_of_britannia.set_checkable(true);
        game_selected_attila.set_checkable(true);
        game_selected_rome_2.set_checkable(true);
        game_selected_shogun_2_complete_edition.set_checkable(true);
        game_selected_shogun_2.set_checkable(true);
        game_selected_napoleon.set_checkable(true);
        game_selected_empire.set_checkable(true);
        game_selected_arena.set_checkable(true);

        //-----------------------------------------------//
        // `Tools` Menu.
        //-----------------------------------------------//

        // Populate the `Tools` menu.
        let tools_faction_painter = menu_bar_tools.add_action_q_string(&qtr("tools_faction_painter"));
        let tools_unit_editor = menu_bar_tools.add_action_q_string(&qtr("tools_unit_editor"));
        let tools_translator = menu_bar_tools.add_action_q_string(&qtr("tools_translator"));
        let tools_ceo_builder = menu_bar_tools.add_action_q_string(&qtr("tools_ceo_builder"));
        if !settings_bool(ENABLE_UNIT_EDITOR) {
            tools_unit_editor.set_enabled(false);
        }

        //-----------------------------------------------//
        // `About` Menu.
        //-----------------------------------------------//
        let about_about_qt = add_action_to_menu(&menu_bar_about, shortcuts.as_ref(), "about_menu", "about_qt", "about_about_qt", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let about_about_rpfm = add_action_to_menu(&menu_bar_about, shortcuts.as_ref(), "about_menu", "about_rpfm", "about_about_rpfm", Some(main_window.static_upcast::<qt_widgets::QWidget>()));
        let about_check_updates = add_action_to_menu(&menu_bar_about, shortcuts.as_ref(), "about_menu", "check_updates", "about_check_updates", Some(main_window.static_upcast::<qt_widgets::QWidget>()));

        //-----------------------------------------------//
        // `Debug` Menu.
        //-----------------------------------------------//

        // Populate the `Debug` menu.
        let debug_update_current_schema_from_asskit = menu_bar_debug.add_action_q_string(&qtr("update_current_schema_from_asskit"));
        let debug_import_schema_patch = menu_bar_debug.add_action_q_string(&qtr("import_schema_patch"));
        let debug_reload_style_sheet = menu_bar_debug.add_action_q_string(&qtr("reload_style_sheet"));

        //-------------------------------------------------------------------------------//
        // "Extra stuff" menu.
        //-------------------------------------------------------------------------------//
        let timer_server_status = QTimer::new_1a(&main_window);
        timer_server_status.set_interval(5000);
        timer_server_status.start_0a();

        // Check for connection every 100ms. After 30 seconds without a connection we warn
        // the user but keep checking — debug builds can take minutes to compile rpfm_server.
        let timer_connection_check = QTimer::new_1a(&main_window);
        timer_connection_check.set_interval(100);
        timer_connection_check.start_0a();
        let connection_deadline = Rc::new(Cell::new(Instant::now() + std::time::Duration::from_secs(30)));
        let connection_finalized = Rc::new(Cell::new(false));
        let server_blocked_warning_deadline = Rc::new(Cell::new(
            if cfg!(all(target_os = "windows", not(debug_assertions))) {
                Some(Instant::now() + std::time::Duration::from_secs(7))
            } else {
                None
            }
        ));

        // Single-shot timer used to defer open-pack work out of the slot that requested it.
        // Slots only enqueue a PendingOpenRequest and start the timer; the real work happens
        // when the timer fires, by which point the requesting slot has fully unwound. This
        // sidesteps the re-entrancy bugs that come from `recv_try`'s nested `process_events`.
        let timer_open_pack_dispatch = QTimer::new_1a(&main_window);
        timer_open_pack_dispatch.set_single_shot(true);
        timer_open_pack_dispatch.set_interval(0);

        // Create ***Da monsta***.
        AppUI {

            //-------------------------------------------------------------------------------//
            // Main Window.
            //-------------------------------------------------------------------------------//
            main_window,
            tab_bar_packed_file_splitter,
            tab_bar_packed_file,
            tab_bar_packed_file_2,
            active_pane: Cell::new(Pane::Primary),
            welcome_page_ui,
            shortcuts,
            message_widget,

            //-------------------------------------------------------------------------------//
            // `MenuBar` menus.
            //-------------------------------------------------------------------------------//
            menu_bar_packfile,
            menu_bar_mymod,
            menu_bar_view,
            menu_bar_debug,

            command_palette_open_files,
            command_palette_open_commands,

            //-------------------------------------------------------------------------------//
            // "PackFile" menu.
            //-------------------------------------------------------------------------------//

            // Menus.
            packfile_new_packfile,
            packfile_open_packfiles,
            packfile_open_and_merge_packs,
            packfile_load_all_ca_packfiles,
            packfile_open_recent,
            packfile_open_from_content,
            packfile_open_from_secondary,
            packfile_open_from_data,
            packfile_open_from_autosave,
            packfile_close_pack_menu,
            packfile_save_pack_menu,
            packfile_save_pack_as_menu,
            packfile_save_all,
            packfile_save_current,
            packfile_select_session,
            packfile_settings,
            packfile_quit,

            //-------------------------------------------------------------------------------//
            // `MyMod` menu.
            //-------------------------------------------------------------------------------//
            mymod_open_mymod_folder,
            mymod_new,
            mymod_import_all,
            mymod_export_all,

            mymod_open_pharaoh_dynasties,
            mymod_open_pharaoh,
            mymod_open_warhammer_3,
            mymod_open_troy,
            mymod_open_three_kingdoms,
            mymod_open_warhammer_2,
            mymod_open_warhammer,
            mymod_open_thrones_of_britannia,
            mymod_open_attila,
            mymod_open_rome_2,
            mymod_open_shogun_2_complete_edition,
            mymod_open_shogun_2,
            mymod_open_napoleon,
            mymod_open_empire,

            //-------------------------------------------------------------------------------//
            // "View" menu.
            //-------------------------------------------------------------------------------//
            view_toggle_packfile_contents,
            view_toggle_global_search_panel,
            view_toggle_diagnostics_panel,
            view_toggle_dependencies_panel,
            view_toggle_references_panel,

            //-------------------------------------------------------------------------------//
            // "Game Selected" menu.
            //-------------------------------------------------------------------------------//
            game_selected_launch_game,

            game_selected_open_game_data_folder,
            game_selected_open_game_assembly_kit_folder,
            game_selected_open_config_folder,

            game_selected_pharaoh_dynasties,
            game_selected_pharaoh,
            game_selected_warhammer_3,
            game_selected_troy,
            game_selected_three_kingdoms,
            game_selected_warhammer_2,
            game_selected_warhammer,
            game_selected_thrones_of_britannia,
            game_selected_attila,
            game_selected_rome_2,
            game_selected_shogun_2_complete_edition,
            game_selected_shogun_2,
            game_selected_napoleon,
            game_selected_empire,
            game_selected_arena,

            game_selected_group,

            game_selected_generate_dependencies_cache,

            //-------------------------------------------------------------------------------//
            // "Tools" menu.
            //-------------------------------------------------------------------------------//
            tools_faction_painter,
            tools_unit_editor,
            tools_translator,
            tools_ceo_builder,

            //-------------------------------------------------------------------------------//
            // "About" menu.
            //-------------------------------------------------------------------------------//
            about_about_qt,
            about_about_rpfm,
            about_check_updates,

            //-------------------------------------------------------------------------------//
            // "Debug" menu.
            //-------------------------------------------------------------------------------//
            debug_update_current_schema_from_asskit,
            debug_import_schema_patch,
            debug_reload_style_sheet,

            //-------------------------------------------------------------------------------//
            // "Extra stuff" menu.
            //-------------------------------------------------------------------------------//
            timer_server_status,
            timer_connection_check,
            connection_deadline,
            connection_finalized,
            server_blocked_warning_deadline,

            timer_open_pack_dispatch,
            pending_open_requests: Rc::new(RefCell::new(VecDeque::new())),
            dispatch_open_in_progress: Rc::new(Cell::new(false)),

            tab_bar_packed_file_context_menu,
            tab_bar_packed_file_close,
            tab_bar_packed_file_close_all,
            tab_bar_packed_file_close_all_other,
            tab_bar_packed_file_close_all_left,
            tab_bar_packed_file_close_all_right,
            tab_bar_packed_file_prev,
            tab_bar_packed_file_next,
            tab_bar_packed_file_import_from_dependencies,
            tab_bar_packed_file_toggle_quick_notes,
            tab_bar_packed_file_open_in_other_pane,
            tab_bar_packed_file_merge_panes,

            focused_widget: Rc::new(RwLock::new(None)),
            disabled_counter: Rc::new(RwLock::new(0)),
        }
    }

    /// This function toggles visibility between the welcome widget and the tab widget(s).
    ///
    /// Each pane is only visible while it has tabs open. The primary pane stays visible when both are empty.
    pub unsafe fn toggle_welcome_visibility(&self) {
        self.welcome_page_ui.toggle_visibility(&self.tab_bar_packed_file_splitter, &self.tab_bar_packed_file, &self.tab_bar_packed_file_2);

        let primary_count = self.tab_bar_packed_file.count();
        let secondary_count = self.tab_bar_packed_file_2.count();

        self.tab_bar_packed_file.set_visible(primary_count > 0 || secondary_count == 0);
        self.tab_bar_packed_file_2.set_visible(secondary_count > 0);

        // A pane with tabs must never stay collapsed, which can happen after restoring a splitter state saved with pane 2 hidden.
        if primary_count > 0 && secondary_count > 0 {
            let current_sizes = self.tab_bar_packed_file_splitter.sizes();
            if (0..current_sizes.count()).any(|index| *current_sizes.at(index) == 0) {
                let sizes = QListOfInt::new_0a();
                sizes.append_int(&1);
                sizes.append_int(&1);
                self.tab_bar_packed_file_splitter.set_sizes(&sizes);
            }
        }

        // Don't leave a hidden pane as the target for newly opened files.
        let active_pane = self.active_pane.get();
        if self.tab_widget(active_pane).count() == 0 {
            let other_pane = match active_pane {
                Pane::Primary => Pane::Secondary,
                Pane::Secondary => Pane::Primary,
            };

            if self.tab_widget(other_pane).count() > 0 {
                self.active_pane.set(other_pane);
            }
        }
    }

    /// Returns the tab widget for the given pane.
    pub unsafe fn tab_widget(&self, pane: Pane) -> &QBox<QTabWidget> {
        match pane {
            Pane::Primary => &self.tab_bar_packed_file,
            Pane::Secondary => &self.tab_bar_packed_file_2,
        }
    }

    /// Resolves which pane currently hosts `widget`, if any.
    pub unsafe fn pane_of(&self, widget: &QBox<QWidget>) -> Option<Pane> {
        if self.tab_bar_packed_file.index_of(widget) != -1 {
            Some(Pane::Primary)
        } else if self.tab_bar_packed_file_2.index_of(widget) != -1 {
            Some(Pane::Secondary)
        } else {
            None
        }
    }

    /// Returns the tab widget of the active pane.
    pub unsafe fn active_tab_widget(&self) -> &QBox<QTabWidget> {
        self.tab_widget(self.active_pane.get())
    }

    /// Resolves which pane contains `widget`, at any depth.
    ///
    /// # Arguments
    ///
    /// * `widget` - Widget to look for, usually the one that just received keyboard focus.
    ///
    /// # Returns
    ///
    /// The pane containing the widget, or `None` if it's outside both panes (or null).
    pub unsafe fn pane_containing(&self, widget: &QPtr<QWidget>) -> Option<Pane> {
        if widget.is_null() {
            None
        } else if self.tab_bar_packed_file.is_ancestor_of(widget) {
            Some(Pane::Primary)
        } else if self.tab_bar_packed_file_2.is_ancestor_of(widget) {
            Some(Pane::Secondary)
        } else {
            None
        }
    }

    /// Moves an already-open file view from its current pane into `target_pane`.
    ///
    /// Does nothing if the view is already in `target_pane`, or isn't open in any pane.
    pub unsafe fn move_file_view_to_pane(app_ui: &Rc<Self>, file_view: &FileView, target_pane: Pane) {
        let widget = file_view.main_widget();
        let source_pane = match app_ui.pane_of(widget) {
            Some(pane) if pane != target_pane => pane,
            _ => return,
        };

        let source_tab_widget = app_ui.tab_widget(source_pane);
        let target_tab_widget = app_ui.tab_widget(target_pane);
        let source_index = source_tab_widget.index_of(widget);
        let tab_text = source_tab_widget.tab_text(source_index);
        let icon_type = IconType::File(file_view.path_copy());
        let icon = TREEVIEW_ICONS.icon(icon_type);

        target_tab_widget.add_tab_3a(widget, icon, &tab_text);
        target_tab_widget.set_current_widget(widget);
        source_tab_widget.remove_tab(source_index);
        app_ui.active_pane.set(target_pane);

        app_ui.update_views_names();
    }

    /// Function to toggle the main window on and off, while keeping the stupid focus from breaking.
    pub unsafe fn toggle_main_window(&self, enable: bool) {
        if enable {
            if *self.disabled_counter.read().unwrap() == 0 {
                error!("Bug: disabled counter broke. Needs investigation.");
            }

            if *self.disabled_counter.read().unwrap() > 0 {
                *self.disabled_counter.write().unwrap() -= 1;
            }

            if *self.disabled_counter.read().unwrap() == 0 && !self.main_window().is_enabled() {
                self.main_window().set_enabled(true);
                if let Some(qpointer) = &*self.focused_widget.read().unwrap() {

                    // QPointer auto-nulls on QObject deletion, so this check is reliable.
                    // No Qt event loop runs between here and `set_focus_0a` below, so the
                    // object cannot be deleted in between.
                    if !qpointer.is_null() {
                        let widget = qpointer.data().dynamic_cast::<QWidget>();
                        if !widget.is_null() && widget.is_visible() && widget.is_enabled() {
                            widget.set_focus_0a();
                        }
                    }
                }

                *self.focused_widget.write().unwrap() = None;
            }
        }

        // Disabling, so store the focused widget. Do nothing if the window was already disabled.
        else {
            *self.disabled_counter.write().unwrap() += 1;
            if self.main_window().is_enabled() {
                let mut focus_widget = QApplication::focus_widget();

                // Do not focus on inline editors.
                if !focus_widget.is_null() && Self::is_cell_editor(&focus_widget) {
                    focus_widget.clear_focus();
                    focus_widget = QApplication::focus_widget();
                }

                if !focus_widget.is_null() {
                    let qpointer = QPointerOfQObject::new();
                    qpointer.copy_from_q_object(&focus_widget);
                    *self.focused_widget.write().unwrap() = Some(qpointer);
                }

                self.main_window().set_enabled(false);
            }
        }
    }

    /// Returns `true` if `widget` is hosted inside a `QAbstractItemView` — i.e. it's
    /// almost certainly an inline cell editor whose lifetime is managed by the view
    /// and ends as soon as it loses focus.
    unsafe fn is_cell_editor(widget: &QPtr<QWidget>) -> bool {
        let mut current = widget.parent_widget();

        // Cap the walk so a malformed parent chain can never loop forever.
        for _ in 0..16 {
            if current.is_null() {
                return false;
            }
            if !current.dynamic_cast::<QAbstractItemView>().is_null() {
                return true;
            }
            current = current.parent_widget();
        }
        false
    }

    /// This function takes care of updating the Main Window's title to reflect the current state of the program.
    pub unsafe fn update_window_title(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>) {

        // First check if we have a PackFile open. If not, just leave the default title.
        let current_version = cargo_crate_version!().split('.').map(|x| x.parse::<i32>().unwrap_or(0)).collect::<Vec<i32>>();
        let appendix = if current_version[2] >= 99 { " - Beta - " } else { "" };
        let model = pack_file_contents_ui.packfile_contents_tree_model();
        let pack_count = if model.invisible_root_item().is_null() { 0 } else { model.invisible_root_item().row_count() };
        let window_title =
            if pack_count == 0 {
            "Rusted PackFile Manager[*]".to_owned() + appendix
        }

        // If there is a single `PackFile` open, show its name. With several open, also show how many.
        else {
            let first_name = model.item_1a(0).text().to_std_string();
            if pack_count == 1 {
                format!("{}[*]{}", first_name, appendix)
            } else {
                // Count goes first so it stays visible even when a long pack name is truncated.
                format!("[{}] {}[*]{}", pack_count, first_name, appendix)
            }
        };

        app_ui.main_window.set_window_modified(UI_STATE.get_is_modified());
        app_ui.main_window.set_window_title(&QString::from_std_str(window_title));
    }

    /// This function pops up a modal asking you if you're sure you want to do an action that may result in unsaved data loss.
    ///
    /// If you are trying to delete the open MyMod, pass it true.
    pub unsafe fn are_you_sure(app_ui: &Rc<Self>, is_delete_my_mod: bool, is_full_close: bool) -> bool {
        are_you_sure(app_ui.main_window.as_mut_raw_ptr(), is_delete_my_mod, is_full_close)
    }

    /// This function pops up a modal asking you if you're sure you want to do an action that may result in loss of data.
    ///
    /// This one is for custom actions, not for closing window actions.
    pub unsafe fn are_you_sure_edition(app_ui: &Rc<AppUI>, message: &str) -> bool {

        // Create the dialog and run it (Yes => 3, No => 4).
        QMessageBox::from_2_q_string_icon3_int_q_widget(
            &qtr("rpfm_title"),
            &qtr(message),
            q_message_box::Icon::Warning,
            65536, // No
            16384, // Yes
            1, // By default, select yes.
            &app_ui.main_window,
        ).exec() == 3
    }

    /// This function updates the backend of all open PackedFiles with their view's data.
    #[must_use = "If one of those mysterious save errors happen here and we don't use the result, we may be losing the new changes to a file."]
    pub unsafe fn back_to_back_end_all(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
    ) -> Result<()> {

        for file_view in UI_STATE.get_open_packedfiles().iter() {
            file_view.save(app_ui, pack_file_contents_ui)?;
        }
        Ok(())
    }

    /// This function deletes all the widgets corresponding to opened PackedFiles.
    #[must_use = "If one of those mysterious save errors happen here and we don't use the result, we may be losing the new changes to a file."]
    pub unsafe fn purge_them_all(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        save_before_deleting: bool,
    ) -> Result<()> {

        for file_view in UI_STATE.get_open_packedfiles().iter() {
            if save_before_deleting && file_view.path_copy() != RESERVED_NAME_EXTRA_PACKFILE {
                file_view.save(app_ui, pack_file_contents_ui)?;
            }
            let widget = file_view.main_widget();
            if let Some(pane) = app_ui.pane_of(widget) {
                let tab_widget = app_ui.tab_widget(pane);
                let index = tab_widget.index_of(widget);
                if index != -1 {
                    tab_widget.remove_tab(index);
                }
            }
        }

        // Remove all open PackedFiles and their slots. This drops the Arc<QBox<QWidget>>
        // for each view, which triggers the actual widget deletion via QBox::drop.
        UI_STATE.set_open_packedfiles().clear();

        // Just in case what was open before this was a DB Table, make sure the "Game Selected" menu is re-enabled.
        app_ui.game_selected_group.set_enabled(true);

        // Just in case what was open before was the `Add From PackFile` TreeView, unlock it.
        UI_STATE.set_packfile_contents_read_only(false);

        // Update the background icon.
        GameSelectedIcons::set_game_selected_icon(app_ui);

        Ok(())
    }

    /// This function deletes all the widgets corresponding to opened PackedFiles from the local Pack.
    #[must_use = "If one of those mysterious save errors happen here and we don't use the result, we may be losing the new changes to a file."]
    pub unsafe fn purge_the_local_ones(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        save_before_deleting: bool,
    ) -> Result<()> {

        let mut delete_indexes = vec![];
        for (file_index, file_view) in UI_STATE.get_open_packedfiles().iter().enumerate() {
            if file_view.data_source() == DataSource::PackFile {
                if save_before_deleting && file_view.path_copy() != RESERVED_NAME_EXTRA_PACKFILE {
                    file_view.save(app_ui, pack_file_contents_ui)?;
                }
                let widget = file_view.main_widget();
                if let Some(pane) = app_ui.pane_of(widget) {
                    let tab_widget = app_ui.tab_widget(pane);
                    let index = tab_widget.index_of(widget);
                    if index != -1 {
                        tab_widget.remove_tab(index);
                    }
                }

                delete_indexes.push(file_index);
            }
        }

        // Remove all open PackedFiles and their slots. This drops the Arc<QBox<QWidget>>
        // for each view, which triggers the actual widget deletion via QBox::drop.
        delete_indexes.reverse();
        for index in &delete_indexes {
            UI_STATE.set_open_packedfiles().remove(*index);
        }

        // Just in case what was open before this was a DB Table, make sure the "Game Selected" menu is re-enabled.
        app_ui.game_selected_group.set_enabled(true);

        // Just in case what was open before was the `Add From PackFile` TreeView, unlock it.
        UI_STATE.set_packfile_contents_read_only(false);

        // Update the background icon.
        GameSelectedIcons::set_game_selected_icon(app_ui);

        Ok(())
    }

    /// This function deletes all the widgets corresponding to the specified PackedFile, if exists.
    ///
    /// `pack_key` is only used for files of packs, to pick the view of the right pack.
    #[must_use = "If one of those mysterious save errors happen here and we don't use the result, we may be losing the new changes to a file."]
    pub unsafe fn purge_that_one_specifically(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        path: &str,
        data_source: DataSource,
        pack_key: &str,
        save_before_deleting: bool
    ) -> Result<()> {

        if path.is_empty() {
            info!("purging empty path? this is a bug.");
        }

        let mut did_it_worked = Ok(());

        // Black magic to remove widgets.
        let position = UI_STATE.get_open_packedfiles().iter().position(|x| x.is_view_of(path, data_source, pack_key));
        if let Some(position) = position {
            if let Some(file_view) = UI_STATE.get_open_packedfiles().get(position) {

                // Do not try saving PackFiles.
                if save_before_deleting && !path.starts_with(RESERVED_NAME_EXTRA_PACKFILE) {
                    did_it_worked = file_view.save(app_ui, pack_file_contents_ui);
                }
                let widget = file_view.main_widget();
                if let Some(pane) = app_ui.pane_of(widget) {
                    let tab_widget = app_ui.tab_widget(pane);
                    let index = tab_widget.index_of(widget);
                    if index != -1 {
                        tab_widget.remove_tab(index);
                    }
                }
            }

            if !path.is_empty() {
                UI_STATE.set_open_packedfiles().remove(position);
                if !path.starts_with(RESERVED_NAME_EXTRA_PACKFILE) {

                    // We check if there are more tables open. This is because we cannot change the GameSelected
                    // when there is a PackedFile using his Schema.
                    let mut enable_game_selected_menu = true;
                    for path in UI_STATE.get_open_packedfiles().iter().map(|x| x.path_read()) {
                        let path = path.to_lowercase();
                        if path.starts_with("db") {
                            enable_game_selected_menu = false;
                            break;
                        }

                        else if path.ends_with(".loc") {
                            enable_game_selected_menu = false;
                            break;
                        }
                    }

                    if enable_game_selected_menu {
                        app_ui.game_selected_group.set_enabled(true);
                    }
                }
            }
        }

        // Update the background icon.
        GameSelectedIcons::set_game_selected_icon(app_ui);

        did_it_worked
    }

    /// This function opens the PackFile(s) at the provided Path, and sets all the stuff needed, depending on the situation.
    ///
    /// NOTE: The `game_folder` is for when using this function with *MyMods*. If you're opening a normal mod, pass it empty.
    /// NOTE: When `additive` is true, packs are added alongside any already-open packs instead of replacing them.
    /// When additive and no packs are currently open, game selection logic is still applied.
    pub unsafe fn open_packfile(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        global_search_ui: &Rc<GlobalSearchUI>,
        dependencies_ui: &Rc<DependenciesUI>,
        pack_file_paths: &[PathBuf],
        game_folder: &str,
        additive: bool,
    ) -> Result<()> {

        // In single-pack mode the app keeps only one Pack open at a time, so any open pack is
        // closed before opening a new one. This overrides the caller's additive request.
        let additive = additive && !settings_bool(SINGLE_PACK_MODE);

        // Refuse to (re)open a pack that's already open. In non-additive mode the server-side
        // check would be bypassed by the CloseAllPacks call below, so check up-front here.
        let open_packs = open_packs();
        for path in pack_file_paths {
            let pack_key = path.to_string_lossy().to_string();
            let normalized = pack_key.replace('\\', "/");
            if open_packs.iter().any(|pack| pack.path.as_deref() == Some(normalized.as_str())) {
                return Err(anyhow!("Pack '{}' is already open. Close it first if you want to reopen it.", pack_key));
            }
        }

        // Destroy whatever it's in the PackedFile's view, to avoid data corruption. We don't care about this result.
        // Only needed when replacing packs, not when adding alongside existing ones.
        if !additive {
            let _ = Self::purge_them_all(app_ui, pack_file_contents_ui, false);
        }

        app_ui.toggle_main_window(false);

        // Track all opened files in the recent file list.
        for pack_file_path in pack_file_paths {
            if let Some(path_str) = pack_file_path.to_str() {
                Self::add_path_to_recent_files(path_str);
            }
        }

        // Open the packs and update the tree view.
        // In additive mode, each pack is opened individually and added to the tree.
        // In non-additive mode, close all existing packs on the backend first, then open the new ones.
        if !additive {
            if let Err(error) = call_api(&CloseAllPacks {}) {
                app_ui.toggle_main_window(true);
                return Err(error);
            }
        }

        let mut last_pack_key = String::new();
        if additive {
            for pack_file_path in pack_file_paths {
                let pack_key = match call_api_async(&OpenPack { paths: vec![pack_file_path.clone()], lazy_loading: None, temporary: false }) {
                    Ok(pack) => pack.key,
                    Err(error) => {
                        app_ui.toggle_main_window(true);
                        return Err(error);
                    }
                };
                let mut build_data = BuildData::new();
                build_data.editable = true;
                build_data.is_mymod = !game_folder.is_empty();
                build_data.pack_key = Some(pack_key.clone());
                pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::AddPack(build_data), DataSource::PackFile, &pack_key);
                last_pack_key = pack_key;
            }
        } else {
            let pack_key = match call_api_async(&OpenPack { paths: pack_file_paths.to_vec(), lazy_loading: None, temporary: false }) {
                Ok(pack) => pack.key,
                Err(error) => {
                    app_ui.toggle_main_window(true);
                    return Err(error);
                }
            };
            let mut build_data = BuildData::new();
            build_data.editable = true;
            build_data.is_mymod = !game_folder.is_empty();
            build_data.pack_key = Some(pack_key.clone());
            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Build(build_data), DataSource::PackFile, &pack_key);
            last_pack_key = pack_key;
        }

        Self::enable_packfile_actions(app_ui, true);

        // Close the Global Search stuff and reset the filter's history.
        GlobalSearchUI::clear(global_search_ui);
        global_search_ui.update_pack_sources(pack_file_contents_ui);

        // Operational mode logic: mark the pack as MyMod on the server when opened from the MyMod menu.
        if !game_folder.is_empty() && pack_file_paths.len() == 1 {
            let path = &pack_file_paths[0];
            let mod_name = path.file_name().unwrap().to_string_lossy().to_string();
            let game_folder_name = path.parent().and_then(|p| p.file_name()).map(|f| f.to_string_lossy().to_string()).unwrap_or_default();

            let request = UpdatePack { pack: last_pack_key, operational_mode: Some(OperationalMode::MyMod(game_folder_name, mod_name)), ..Default::default() };
            if let Err(error) = call_api(&request) {
                show_dialog(&app_ui.main_window, error, false);
            }
        }

        // Rebuild parent packs in the dependencies so they reflect the newly opened pack.
        Self::rebuild_parent_packs(app_ui, pack_file_contents_ui, dependencies_ui);

        // Opening a pack isn't an edit, so don't flag the session as modified for it. The only
        // exception is adding a pack *alongside* already-open ones, which changes the open set;
        // opening the first pack (nothing was open before) is a plain open and stays pristine.
        if additive && !open_packs.is_empty() {
            UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
        } else {
            UI_STATE.set_is_modified(false, app_ui, pack_file_contents_ui);
            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Clean, DataSource::PackFile, "");
        }

        // Re-enable the Main Window.
        app_ui.toggle_main_window(true);

        // Return success.
        Ok(())
    }

    /// Enqueues a deferred open-pack request and arms the dispatch timer.
    ///
    /// Slots that previously called `open_packfile` directly should call this instead.
    /// The slot returns immediately; the actual work runs from the dispatcher slot
    /// (see `AppUISlots::new`) on the next event-loop iteration, by which point the
    /// requesting slot has fully unwound. This is what prevents `open_packfile`'s
    /// nested `process_events` from re-entering another open-pack slot.
    ///
    /// # Arguments
    /// * `paths` — pack file paths to open.
    /// * `game_folder` — MyMod game folder, or empty string for a regular open.
    /// * `additive` — open alongside existing packs instead of replacing them.
    /// * `trigger_diagnostics` — run a diagnostics check after the open succeeds,
    ///   gated on the `DIAGNOSTICS_TRIGGER_ON_OPEN` setting.
    pub unsafe fn request_open_packfile(
        app_ui: &Rc<Self>,
        paths: Vec<PathBuf>,
        game_folder: &str,
        additive: bool,
        trigger_diagnostics: bool,
    ) {
        app_ui.pending_open_requests.borrow_mut().push_back(PendingOpenRequest {
            paths,
            game_folder: game_folder.to_owned(),
            additive,
            trigger_diagnostics,
        });
        app_ui.timer_open_pack_dispatch.start_0a();
    }

    /// This function is used to save the currently open `PackFile` to disk.
    ///
    /// If the PackFile doesn't exist or we pass `save_as = true`,
    /// it opens a dialog asking for a path.
    pub unsafe fn save_packfile(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        save_as: bool,
    ) -> Result<()> {
        Self::save_packfile_by_key(app_ui, pack_file_contents_ui, None, save_as)
    }

    /// This function is used to save a specific `PackFile` to disk, identified by pack key.
    ///
    /// If `target_pack_key` is `None`, it uses the pack of the dock tree's current selection.
    /// If the PackFile doesn't exist or we pass `save_as = true`,
    /// it opens a dialog asking for a path.
    pub unsafe fn save_packfile_by_key(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        target_pack_key: Option<String>,
        save_as: bool,
    ) -> Result<()> {

        let mut result: Result<()> = Ok(());
        let mut saved = false;
        app_ui.toggle_main_window(false);

        // Resolve the pack key once, up front.
        let pack_key = match target_pack_key.or_else(|| pack_file_contents_ui.pack_key_from_selection()) {
            Some(key) => key,
            None => {
                app_ui.toggle_main_window(true);
                return Err(anyhow!("No pack is open."));
            }
        };

        // Locates the tree root node for the pack we're saving. Never blindly use item 0: that's
        // just the first open pack, so Save As would relabel the wrong pack's node.
        let root_item_for_pack = |key: &str| {
            let model = pack_file_contents_ui.packfile_contents_tree_model();
            for row in 0..model.row_count_0a() {
                let item = model.item_1a(row);
                let variant = item.data_1a(rpfm_ui_common::ITEM_PACK_KEY);
                if variant.is_valid() && !variant.is_null() && variant.to_string().to_std_string() == key {
                    return item;
                }
            }
            model.item_1a(0)
        };

        // First, we need to save all open `PackedFiles` to the backend. If one fails, we want to know what one.
        AppUI::back_to_back_end_all(app_ui, pack_file_contents_ui)?;

        let (path, name) = match pack_details(&pack_key).map(|details| (details.summary.path.map(PathBuf::from), details.summary.name)) {
            Ok(path_and_name) => path_and_name,
            Err(error) => {
                app_ui.toggle_main_window(true);
                return Err(error);
            }
        };

        let exists_on_disk = path.as_ref().is_some_and(|path| path.is_file());
        if !exists_on_disk || save_as {

            // Create the FileDialog to save the PackFile and configure it.
            let file_dialog = QFileDialog::from_q_widget_q_string(
                &app_ui.main_window,
                &qtr("save_pack_as_menu"),
            );
            file_dialog.set_accept_mode(qt_widgets::q_file_dialog::AcceptMode::AcceptSave);
            file_dialog.set_name_filter(&QString::from_std_str("PackFiles (*.pack)"));
            file_dialog.set_default_suffix(&QString::from_std_str("pack"));
            file_dialog.select_file(&QString::from_std_str(&name));

            // If we are saving an existing PackFile with another name, we start in his current path.
            if let Some(folder) = path.as_ref().filter(|_| exists_on_disk).and_then(|path| path.parent()) {
                file_dialog.set_directory_q_string(&QString::from_std_str(folder.to_string_lossy().as_ref()));
            }

            // In case we have a default path for the Game Selected and that path is valid,
            // we use his data folder as base path for saving our PackFile.
            else if let Ok(ref path) = GAME_SELECTED.read().unwrap().local_mods_path(&settings_path_buf(GAME_SELECTED.read().unwrap().key())) {
                if path.is_dir() { file_dialog.set_directory_q_string(&QString::from_std_str(path.to_string_lossy().as_ref())); }
            }

            // Run it and act depending on the response we get (1 => Accept, 0 => Cancel).
            if file_dialog.exec() == 1 {
                let recent_path = file_dialog.selected_files().at(0).to_std_string();
                let path = PathBuf::from(&recent_path);
                let file_name = path.file_name().unwrap().to_string_lossy().as_ref().to_owned();
                match save_pack(&pack_key, Some(path), false) {
                    Ok(pack_file_info) => {
                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Clean, DataSource::PackFile, &pack_key);
                        let packfile_item = root_item_for_pack(&pack_key);
                        packfile_item.set_tool_tip(&QString::from_std_str(new_pack_file_tooltip(&pack_file_info)));
                        packfile_item.set_text(&QString::from_std_str(file_name));

                        // The pack's display name changed; refresh the open tabs' titles so their
                        // pack-name prefixes reflect the new name without needing a reopen.
                        app_ui.update_views_names();

                        // Register the new path in the recent file list.
                        Self::add_path_to_recent_files(&recent_path);

                        UI_STATE.set_is_modified(false, app_ui, pack_file_contents_ui);
                        saved = true;
                    }
                    Err(error) => result = Err(error),
                }
            }
        }

        else {
            match save_pack(&pack_key, None, false) {
                Ok(pack_file_info) => {
                    pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Clean, DataSource::PackFile, &pack_key);
                    let packfile_item = root_item_for_pack(&pack_key);
                    packfile_item.set_tool_tip(&QString::from_std_str(new_pack_file_tooltip(&pack_file_info)));
                    UI_STATE.set_is_modified(false, app_ui, pack_file_contents_ui);
                    saved = true;
                }
                Err(error) => result = Err(error),
            }
        }

        // Only clear the modified markers if the pack was actually written to disk.
        if saved {
            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Clean, DataSource::PackFile, &pack_key);

            for file_view in UI_STATE.get_open_packedfiles().iter() {
                if file_view.pack_key_copy() == pack_key {
                    file_view.clean();
                }
            }
        }

        // Then we re-enable the main Window and return whatever we've received.
        app_ui.toggle_main_window(true);
        result
    }

    /// This function closes a pack identified by `pack_key`, removing it from the backend,
    /// the tree view, any open file tabs, and the global search sources.
    pub unsafe fn close_pack(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        global_search_ui: &Rc<GlobalSearchUI>,
        dependencies_ui: &Rc<DependenciesUI>,
        pack_key: &str,
    ) {
        if let Err(error) = call_api(&ClosePack { pack: pack_key.to_owned() }) {
            show_dialog(&app_ui.main_window, error, false);
        }

        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::RemovePack(pack_key.to_string()), DataSource::PackFile, pack_key);
        global_search_ui.update_pack_sources(pack_file_contents_ui);

        // Close any open file views belonging to this pack, in whichever pane they're in.
        let mut tabs_to_close = vec![];
        {
            let open_packedfiles = UI_STATE.get_open_packedfiles();
            for file_view in open_packedfiles.iter() {
                if file_view.pack_key_copy() == pack_key {
                    let widget = file_view.main_widget();
                    if let Some(pane) = app_ui.pane_of(widget) {
                        let index = app_ui.tab_widget(pane).index_of(widget);
                        tabs_to_close.push((pane, index));
                    }
                }
            }
        }

        AppUI::file_view_hide(app_ui, pack_file_contents_ui, &tabs_to_close);

        // Also remove them from the open file views list.
        UI_STATE.set_open_packedfiles().retain(|v| v.pack_key_copy() != pack_key);

        // If no packs remain, disable pack-dependent actions.
        if open_packs().is_empty() {
            Self::enable_packfile_actions(app_ui, false);
        }

        // Mirror the open path: rebuild the dependency parent packs and refresh the window title so
        // they reflect the packs that are still open after this one is gone.
        Self::rebuild_parent_packs(app_ui, pack_file_contents_ui, dependencies_ui);
        Self::update_window_title(app_ui, pack_file_contents_ui);

        GameSelectedIcons::set_game_selected_icon(app_ui);
    }

    /// This function enables/disables the actions on the main window, depending on the current state of the Application.
    ///
    /// You have to pass `enable = true` if you are trying to enable actions, and `false` to disable them.
    pub unsafe fn enable_packfile_actions(app_ui: &Rc<Self>, enable: bool) {

        // If the game is Arena, no matter what we're doing, these ones ALWAYS have to be disabled.
        let game_selected = GAME_SELECTED.read().unwrap().clone();
        if game_selected.key() == KEY_ARENA {

            // Disable the actions that allow to create and save PackFiles.
            app_ui.packfile_new_packfile.set_enabled(false);
            app_ui.packfile_close_pack_menu.set_enabled(true);
            app_ui.packfile_save_pack_menu.set_enabled(false);
            app_ui.packfile_save_pack_as_menu.set_enabled(false);
            app_ui.packfile_save_all.set_enabled(false);

            // This one too, though we had to deal with it specially later on.
            app_ui.mymod_new.set_enabled(false);
            app_ui.mymod_import_all.set_enabled(false);
            app_ui.mymod_export_all.set_enabled(false);
        }

        // Otherwise...
        else {

            // Enable or disable the actions from "PackFile" Submenu.
            app_ui.packfile_new_packfile.set_enabled(true);
            app_ui.packfile_close_pack_menu.set_enabled(enable);
            app_ui.packfile_save_pack_menu.set_enabled(enable);
            app_ui.packfile_save_pack_as_menu.set_enabled(enable);
            app_ui.packfile_save_all.set_enabled(enable);

            // If there is a "MyMod" path set in the settings...
            let path = settings_path_buf(MYMOD_BASE_PATH);
            let mymod_path_ok = path.is_dir();
            app_ui.mymod_new.set_enabled(mymod_path_ok);
            app_ui.mymod_import_all.set_enabled(enable && mymod_path_ok);
            app_ui.mymod_export_all.set_enabled(enable && mymod_path_ok);
        }

        // If we are disabling...
        if !enable {
            app_ui.game_selected_generate_dependencies_cache.set_enabled(false);
        }

        // Dependencies generation should be enabled for the current game.
        app_ui.game_selected_generate_dependencies_cache.set_enabled(true);

        // The assembly kit thing should only be available for Rome 2 and later games.
        match game_selected.key() {
            KEY_PHARAOH_DYNASTIES |
            KEY_PHARAOH |
            KEY_WARHAMMER_3 |
            KEY_TROY |
            KEY_THREE_KINGDOMS |
            KEY_WARHAMMER_2 |
            KEY_WARHAMMER |
            KEY_THRONES_OF_BRITANNIA |
            KEY_ATTILA |
            KEY_ROME_2 => {
                app_ui.game_selected_open_game_assembly_kit_folder.set_enabled(true);
            },
            _ => {
                app_ui.game_selected_open_game_assembly_kit_folder.set_enabled(false);
            },
        }
    }

    /// This function takes care of recreating the dynamic submenus under `PackFile` menu.
    pub unsafe fn build_pack_submenus(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        global_search_ui: &Rc<GlobalSearchUI>,
        dependencies_ui: &Rc<DependenciesUI>,
    ) {

        // First, we clear both menus, so we can rebuild them properly.
        app_ui.packfile_open_recent.clear();
        app_ui.packfile_open_from_content.clear();
        app_ui.packfile_open_from_secondary.clear();
        app_ui.packfile_open_from_data.clear();
        app_ui.packfile_open_from_autosave.clear();
        app_ui.packfile_close_pack_menu.clear();
        app_ui.packfile_save_pack_menu.clear();
        app_ui.packfile_save_pack_as_menu.clear();

        //---------------------------------------------------------------------------------------//
        // Build the menus...
        //---------------------------------------------------------------------------------------//

        // Recent PackFiles.
        let recent_file_paths = settings_vec_string(RECENT_FILE_LIST);
        if !recent_file_paths.is_empty() {

            for path_str in recent_file_paths {

                // That means our file is a valid PackFile and it needs to be added to the menu.
                let path = PathBuf::from(&path_str);
                if path.is_file() {
                    let mod_name = path.file_name().unwrap().to_string_lossy().as_ref().to_owned();
                    let open_mod_action = app_ui.packfile_open_recent.add_action_q_string(&QString::from_std_str(mod_name));

                    // Create the slot for that action.
                    let slot_open_mod = SlotOfBool::new(&open_mod_action, clone!(
                        app_ui,
                        path => move |_| {
                        Self::request_open_packfile(&app_ui, vec![path.to_path_buf()], "", true, true);
                    }));

                    // Connect the slot and store it.
                    open_mod_action.triggered().connect(&slot_open_mod);
                }
            }
        }

        // Get the path of every PackFile in the content folder (if the game's path it's configured) and make an action for each one of them.
        let mut content_paths = GAME_SELECTED.read().unwrap().content_packs_paths(&settings_path_buf(GAME_SELECTED.read().unwrap().key()));
        if let Some(ref mut paths) = content_paths {
            paths.sort_unstable_by_key(|x| x.file_name().unwrap().to_string_lossy().as_ref().to_owned());
            for path in paths {

                // That means our file is a valid PackFile and it needs to be added to the menu.
                let mod_name = path.file_name().unwrap().to_string_lossy().as_ref().to_owned();
                let open_mod_action = app_ui.packfile_open_from_content.add_action_q_string(&QString::from_std_str(mod_name));

                // Create the slot for that action.
                let slot_open_mod = SlotOfBool::new(&open_mod_action, clone!(
                    app_ui,
                    path => move |_| {
                    if Self::are_you_sure(&app_ui, false, false) {
                        Self::request_open_packfile(&app_ui, vec![path.to_path_buf()], "", false, true);
                    }
                }));

                // Connect the slot and store it.
                open_mod_action.triggered().connect(&slot_open_mod);
            }
        }

        // Get the path of every PackFile in the secondary folder (if it's configured) and make an action for each one of them.
        let mut secondary_paths = GAME_SELECTED.read().unwrap().secondary_packs_paths(&settings_path_buf(SECONDARY_PATH));
        if let Some(ref mut paths) = secondary_paths {
            paths.sort_unstable_by_key(|x| x.file_name().unwrap().to_string_lossy().as_ref().to_owned());
            for path in paths {

                // That means our file is a valid PackFile and it needs to be added to the menu.
                let mod_name = path.file_name().unwrap().to_string_lossy().as_ref().to_owned();
                let open_mod_action = app_ui.packfile_open_from_secondary.add_action_q_string(&QString::from_std_str(mod_name));

                // Create the slot for that action.
                let slot_open_mod = SlotOfBool::new(&open_mod_action, clone!(
                    app_ui,
                    path => move |_| {
                    if Self::are_you_sure(&app_ui, false, false) {
                        Self::request_open_packfile(&app_ui, vec![path.to_path_buf()], "", false, true);
                    }
                }));

                // Connect the slot and store it.
                open_mod_action.triggered().connect(&slot_open_mod);
            }
        }

        // Get the path of every PackFile in the data folder (if the game's path it's configured) and make an action for each one of them.
        let mut data_paths = GAME_SELECTED.read().unwrap().data_packs_paths(&settings_path_buf(GAME_SELECTED.read().unwrap().key()));
        if let Some(ref mut paths) = data_paths {
            paths.sort_unstable_by_key(|x| x.file_name().unwrap().to_string_lossy().as_ref().to_owned());
            for path in paths {

                // That means our file is a valid PackFile and it needs to be added to the menu.
                let mod_name = path.file_name().unwrap().to_string_lossy().as_ref().to_owned();
                let open_mod_action = app_ui.packfile_open_from_data.add_action_q_string(&QString::from_std_str(mod_name));

                // Create the slot for that action.
                let slot_open_mod = SlotOfBool::new(&open_mod_action, clone!(
                    app_ui,
                    path => move |_| {
                    if Self::are_you_sure(&app_ui, false, false) {
                        Self::request_open_packfile(&app_ui, vec![path.to_path_buf()], "", false, true);
                    }
                }));

                // Connect the slot and store it.
                open_mod_action.triggered().connect(&slot_open_mod);
            }
        }

        // Get the path of every PackFile in the autosave folder, sorted by modification date, and make an action for each one of them.
        if let Ok(autosave_paths) = backup_autosave_path() {
            if pack_file_contents_ui.packfile_contents_tree_model().row_count_0a() > 0 {
                let pack_name = pack_file_contents_ui.packfile_contents_tree_model().index_2a(0, 0).data_0a().to_string().to_std_string();
                let pack_autosave_paths = autosave_paths.join(pack_name);
                if pack_autosave_paths.is_dir() {
                    let autosave_paths = files_in_folder_from_newest_to_oldest(&pack_autosave_paths);
                    if let Ok(ref paths) = autosave_paths {
                        for path in paths {

                            // That means our file is a valid PackFile and it needs to be added to the menu.
                            let mod_name = path.file_name().unwrap().to_string_lossy().as_ref().to_owned();
                            let mod_name_no_pack = mod_name.replace(".pack", "");
                            if let Ok(date_numeric) = mod_name_no_pack.parse::<i64>() {
                                if let Ok(date_formatted) = OffsetDateTime::from_unix_timestamp(date_numeric) {
                                    let date_formatted = date_formatted.format(&FULL_DATE_FORMAT).unwrap();
                                    let open_mod_action = app_ui.packfile_open_from_autosave.add_action_q_string(&QString::from_std_str(date_formatted));

                                    // Create the slot for that action.
                                    let slot_open_mod = SlotOfBool::new(&open_mod_action, clone!(
                                        app_ui,
                                        path => move |_| {
                                        if Self::are_you_sure(&app_ui, false, false) {
                                            Self::request_open_packfile(&app_ui, vec![path.to_path_buf()], "", false, true);
                                        }
                                    }));

                                    // Connect the slot and store it.
                                    open_mod_action.triggered().connect(&slot_open_mod);
                                }
                            }
                        }
                    }
                }
            }
        }

        // Query the server for all open packs.
        let pack_list = open_packs();
        for pack in &pack_list {
            let pack_key = pack.key.clone();

            // The action label tracks the pack's *current* file name so renames via Save As
            // are reflected on the next menu redraw. The slot still captures `pack_key`,
            // which is the stable backend identifier (a HashMap key that survives renames).
            let label = QString::from_std_str(&pack.name);

            // Close Pack action.
            let close_action = app_ui.packfile_close_pack_menu.add_action_q_string(&label);
            let slot_close = SlotOfBool::new(&close_action, clone!(
                app_ui,
                pack_file_contents_ui,
                global_search_ui,
                dependencies_ui,
                pack_key => move |_| {
                    Self::close_pack(&app_ui, &pack_file_contents_ui, &global_search_ui, &dependencies_ui, &pack_key);
                }
            ));
            close_action.triggered().connect(&slot_close);

            // Save Pack action (per-pack).
            let save_action = app_ui.packfile_save_pack_menu.add_action_q_string(&label);
            let slot_save = SlotOfBool::new(&save_action, clone!(
                app_ui,
                pack_file_contents_ui,
                pack_key => move |_| {
                    if let Err(error) = Self::save_packfile_by_key(&app_ui, &pack_file_contents_ui, Some(pack_key.clone()), false) {
                        show_dialog(&app_ui.main_window, error, false);
                    }
                }
            ));
            save_action.triggered().connect(&slot_save);

            // Save Pack As action (per-pack).
            let save_as_action = app_ui.packfile_save_pack_as_menu.add_action_q_string(&label);
            let slot_save_as = SlotOfBool::new(&save_as_action, clone!(
                app_ui,
                pack_file_contents_ui,
                pack_key => move |_| {
                    if let Err(error) = Self::save_packfile_by_key(&app_ui, &pack_file_contents_ui, Some(pack_key.clone()), true) {
                        show_dialog(&app_ui.main_window, error, false);
                    }
                }
            ));
            save_as_action.triggered().connect(&slot_save_as);
        }

        app_ui.packfile_open_recent.menu_action().set_visible(!app_ui.packfile_open_recent.actions().is_empty());
        app_ui.packfile_open_from_content.menu_action().set_visible(!app_ui.packfile_open_from_content.actions().is_empty());
        app_ui.packfile_open_from_secondary.menu_action().set_visible(!app_ui.packfile_open_from_secondary.actions().is_empty());
        app_ui.packfile_open_from_data.menu_action().set_visible(!app_ui.packfile_open_from_data.actions().is_empty());
        app_ui.packfile_open_from_autosave.menu_action().set_visible(!app_ui.packfile_open_from_autosave.actions().is_empty());

        let has_packs = !pack_list.is_empty();
        app_ui.packfile_close_pack_menu.set_enabled(has_packs);
        app_ui.packfile_save_pack_menu.set_enabled(has_packs);
        app_ui.packfile_save_pack_as_menu.set_enabled(has_packs);

        // Keep the welcome page's recent files list in sync with the recent PackFiles menu.
        WelcomePageUI::build_recent_files(app_ui);
    }

    /// This function takes care of the re-creation of the `MyMod` list for each game.
    pub unsafe fn build_open_mymod_submenus(
        app_ui: &Rc<Self>,
    ) {

        // First, we need to reset the menu, which basically means deleting all the game submenus and hiding them.
        app_ui.mymod_open_pharaoh_dynasties.menu_action().set_visible(false);
        app_ui.mymod_open_pharaoh.menu_action().set_visible(false);
        app_ui.mymod_open_warhammer_3.menu_action().set_visible(false);
        app_ui.mymod_open_troy.menu_action().set_visible(false);
        app_ui.mymod_open_three_kingdoms.menu_action().set_visible(false);
        app_ui.mymod_open_warhammer_2.menu_action().set_visible(false);
        app_ui.mymod_open_warhammer.menu_action().set_visible(false);
        app_ui.mymod_open_thrones_of_britannia.menu_action().set_visible(false);
        app_ui.mymod_open_attila.menu_action().set_visible(false);
        app_ui.mymod_open_rome_2.menu_action().set_visible(false);
        app_ui.mymod_open_shogun_2_complete_edition.menu_action().set_visible(false);
        app_ui.mymod_open_shogun_2.menu_action().set_visible(false);
        app_ui.mymod_open_napoleon.menu_action().set_visible(false);
        app_ui.mymod_open_empire.menu_action().set_visible(false);

        app_ui.mymod_open_pharaoh_dynasties.clear();
        app_ui.mymod_open_pharaoh.clear();
        app_ui.mymod_open_warhammer_3.clear();
        app_ui.mymod_open_troy.clear();
        app_ui.mymod_open_three_kingdoms.clear();
        app_ui.mymod_open_warhammer_2.clear();
        app_ui.mymod_open_warhammer.clear();
        app_ui.mymod_open_thrones_of_britannia.clear();
        app_ui.mymod_open_attila.clear();
        app_ui.mymod_open_rome_2.clear();
        app_ui.mymod_open_shogun_2_complete_edition.clear();
        app_ui.mymod_open_shogun_2.clear();
        app_ui.mymod_open_napoleon.clear();
        app_ui.mymod_open_empire.clear();

        // If we have the "MyMod" path configured, get all the packfiles under the `MyMod` folder, separated by supported game.
        let mymod_base_path = settings_path_buf(MYMOD_BASE_PATH);
        if mymod_base_path.is_dir() {
            if let Ok(game_folder_list) = mymod_base_path.read_dir() {
                for game_folder in game_folder_list.flatten() {

                    // If it's a valid folder, and it's in our supported games list, get all the PackFiles inside it and create an open action for them.
                    let game_folder_name = game_folder.file_name().to_string_lossy().as_ref().to_owned();
                    let is_supported = SUPPORTED_GAMES.games().iter().filter_map(|x| if *x.supports_editing() { Some(x.key()) } else { None }).any(|x| x == game_folder_name);
                    if game_folder.path().is_dir() && is_supported {
                        let game_submenu = match &*game_folder_name {
                            KEY_PHARAOH_DYNASTIES => &app_ui.mymod_open_pharaoh_dynasties,
                            KEY_PHARAOH => &app_ui.mymod_open_pharaoh,
                            KEY_WARHAMMER_3 => &app_ui.mymod_open_warhammer_3,
                            KEY_TROY => &app_ui.mymod_open_troy,
                            KEY_THREE_KINGDOMS => &app_ui.mymod_open_three_kingdoms,
                            KEY_WARHAMMER_2 => &app_ui.mymod_open_warhammer_2,
                            KEY_WARHAMMER => &app_ui.mymod_open_warhammer,
                            KEY_THRONES_OF_BRITANNIA => &app_ui.mymod_open_thrones_of_britannia,
                            KEY_ATTILA => &app_ui.mymod_open_attila,
                            KEY_ROME_2 => &app_ui.mymod_open_rome_2,
                            KEY_SHOGUN_2_COMPLETE_EDITION => &app_ui.mymod_open_shogun_2_complete_edition,
                            KEY_SHOGUN_2 => &app_ui.mymod_open_shogun_2,
                            KEY_NAPOLEON => &app_ui.mymod_open_napoleon,
                            KEY_EMPIRE => &app_ui.mymod_open_empire,
                            _ => unimplemented!()
                        };

                        if let Ok(game_folder_files) = game_folder.path().read_dir() {
                            let mut game_folder_files_sorted: Vec<_> = game_folder_files.map(|x| x.unwrap().path()).collect();
                            game_folder_files_sorted.sort();

                            for pack_file in &game_folder_files_sorted {
                                if pack_file.is_file() && pack_file.extension().unwrap_or_else(||OsStr::new("invalid")).to_string_lossy() == "pack" {
                                    let pack_file = pack_file.clone();
                                    let mod_name = pack_file.file_name().unwrap().to_string_lossy();
                                    let open_mod_action = game_submenu.add_action_q_string(&QString::from_std_str(mod_name));

                                    // Create the slot for that action.
                                    let slot_open_mod = SlotOfBool::new(&open_mod_action, clone!(
                                        app_ui,
                                        game_folder_name => move |_| {
                                        if Self::are_you_sure(&app_ui, false, false) {
                                            Self::request_open_packfile(&app_ui, vec![pack_file.to_path_buf()], &game_folder_name, true, true);
                                        }
                                    }));

                                    open_mod_action.triggered().connect(&slot_open_mod);
                                }
                            }
                        }

                        // Only if the submenu has items, we show it to the big menu.
                        if game_submenu.actions().count() > 0 {
                            game_submenu.menu_action().set_visible(true);
                        }
                    }
                }
            }
        }
    }

    /// This function is used to open ANY supported PackedFiles in a DockWidget, docked in the Main Window.
    pub unsafe fn open_packedfile(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        global_search_ui: &Rc<GlobalSearchUI>,
        diagnostics_ui: &Rc<DiagnosticsUI>,
        dependencies_ui: &Rc<DependenciesUI>,
        references_ui: &Rc<ReferencesUI>,
        packed_file_path: Option<String>,
        is_preview: bool,
        is_external: bool,
        mut data_source: DataSource,
        target_pane: Pane,
    ) {

        // Conditions to open:
        // - Local PackedFile && the treeview not being locked.
        // - Remote PackedFile.
        let should_be_opened = if let DataSource::PackFile = data_source {
            !UI_STATE.get_packfile_contents_read_only()
        } else {
            true
        };

        if should_be_opened {
            let item_type = match packed_file_path {
                Some(packed_file_path) => ContainerPath::File(packed_file_path),

                // If none path has been provided, we have to do some magic to find out what we're opening.
                None => {
                    match data_source {
                        DataSource::PackFile => {
                            let selected_items = pack_file_contents_ui.packfile_contents_tree_view().get_item_types_from_selection(true);
                            if selected_items.len() == 1 { selected_items[0].clone() } else { return }
                        },
                        DataSource::ParentFiles |
                        DataSource::GameFiles |
                        DataSource::AssKitFiles => {
                            let selected_items = dependencies_ui.dependencies_tree_view().get_item_types_from_selection(true);
                            if selected_items.len() == 1 {
                                if let Some(data_source_tree) = dependencies_ui.dependencies_tree_view().get_root_source_type_from_selection(true) {
                                    data_source = data_source_tree;
                                    selected_items[0].clone()
                                } else { return }
                            } else { return }
                        }

                        DataSource::ExternalFile => unimplemented!(),
                    }
                }
            };

            if let ContainerPath::File(ref path) = item_type {

                // Resolve the pack the file belongs to up-front, so tab matching can disambiguate
                // the same path across multiple open packs. Pack key only matters for PackFile views;
                // for dependency views it's just whatever pack was selected when the tab was created.
                let target_pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
                let is_same_file = |fv: &FileView| -> bool { fv.is_view_of(path, data_source, &target_pack_key) };

                let target_tab_widget = app_ui.tab_widget(target_pane);

                // Close all preview views in the target pane except the file we're opening. Each
                // pane keeps its own independent preview tab, so this never touches the other pane.
                for file_view in UI_STATE.get_open_packedfiles().iter() {
                    let index = target_tab_widget.index_of(file_view.main_widget());
                    if !is_same_file(file_view) && file_view.is_preview() && index != -1 {

                        // If they're a rigid view, we need to pause their rendering.
                        #[cfg(feature = "support_model_renderer")] {
                            if let ViewType::Internal(View::RigidModel(view)) = file_view.view_type() {
                                crate::ffi::pause_rendering(&view.renderer().as_ptr());
                            } else if let ViewType::Internal(View::VMD(view)) = file_view.view_type() {
                                crate::ffi::pause_rendering(&view.renderer().as_ptr());
                            } else if let ViewType::Internal(View::WSModel(view)) = file_view.view_type() {
                                crate::ffi::pause_rendering(&view.renderer().as_ptr());
                            }

                        }

                        target_tab_widget.remove_tab(index);
                    }
                }

                // If the file we want to open is already open, or it's hidden, we show it/focus it, instead of opening it again.
                // If it was a preview, then we mark it as full. Index == -1 means it's not in a tab.
                if let Some(tab_widget) = UI_STATE.get_open_packedfiles().iter().find(|x| is_same_file(x)) {
                    if !is_external {

                        // Focus it in whichever pane it's already open in, if any, rather than the
                        // target pane, so re-opening a file never creates a second tab for it.
                        let owning_tab_widget = app_ui.pane_of(tab_widget.main_widget())
                            .map(|pane| app_ui.tab_widget(pane))
                            .unwrap_or(target_tab_widget);
                        let index = owning_tab_widget.index_of(tab_widget.main_widget());

                        // If we're trying to open as preview something already open as full, we don't do anything.
                        if !(index != -1 && is_preview && !tab_widget.is_preview()) {
                            tab_widget.set_is_preview(is_preview);
                        }

                        if index == -1 {
                            let icon_type = IconType::File(path.to_owned());
                            let icon = TREEVIEW_ICONS.icon(icon_type);
                            target_tab_widget.add_tab_3a(tab_widget.main_widget(), icon, &QString::from_std_str(""));
                        }

                        // If they're a rigid view, we need to pause their rendering.
                        #[cfg(feature = "support_model_renderer")] {
                            if let ViewType::Internal(View::RigidModel(view)) = tab_widget.view_type() {
                                crate::ffi::resume_rendering(&view.renderer().as_ptr());
                            } else if let ViewType::Internal(View::VMD(view)) = tab_widget.view_type() {
                                crate::ffi::resume_rendering(&view.renderer().as_ptr());
                            } else if let ViewType::Internal(View::WSModel(view)) = tab_widget.view_type() {
                                crate::ffi::resume_rendering(&view.renderer().as_ptr());
                            }
                        }

                        owning_tab_widget.set_current_widget(tab_widget.main_widget());

                        if !is_preview {
                            tab_widget.set_focus();
                        }

                        Self::update_views_names(app_ui);
                        return;
                    }
                }

                // If we have a PackedFile open, but we want to open it as a external file, close it here.
                if is_external && UI_STATE.get_open_packedfiles().iter().any(is_same_file) {
                    if let Err(error) = Self::purge_that_one_specifically(app_ui, pack_file_contents_ui, path, data_source, &target_pack_key, true) {
                        show_dialog(&app_ui.main_window, error, false);
                    }
                }

                let pack_key = target_pack_key.clone();
                let mut tab = FileView::new(path, &pack_key);
                tab.main_widget().set_parent(target_tab_widget);
                tab.main_widget().set_context_menu_policy(ContextMenuPolicy::CustomContextMenu);

                // Any table banned or from out of our PackFile should not be editable.
                if let DataSource::PackFile = data_source {
                    if GAME_SELECTED.read().unwrap().is_file_banned(path) {
                        tab.set_is_read_only(true);
                    } else {
                        tab.set_is_read_only(false);
                    }
                } else {
                    tab.set_is_read_only(true);
                }

                tab.set_data_source(data_source);

                if !is_external {
                    let file = FileRef { source: tab.data_source().file_source(&pack_key).unwrap_or(FileSource::GameFiles), path: path.to_string() };
                    let receiver = CENTRAL_COMMAND.read().unwrap().call(&GetViewData { file });

                    tab.set_is_preview(is_preview);
                    let icon_type = IconType::File(path.to_owned());
                    let icon = TREEVIEW_ICONS.icon(icon_type);

                    // If we're here, it's always a new file view. The line next to this one disables the variable.
                    NEW_FILE_VIEW_CREATED.store(true, std::sync::atomic::Ordering::SeqCst);
                    let tab_index = target_tab_widget.add_tab_3a(tab.main_widget(), icon, &QString::from_std_str(""));
                    let response = receiver.recv().map_err(|_| anyhow!("{THREADS_COMMUNICATION_ERROR}Disconnected")).and_then(api_result::<ViewData>);
                    let view_data = match response {
                        Ok(view_data) => view_data,
                        Err(error) => {
                            target_tab_widget.remove_tab(tab_index);
                            return show_dialog(&app_ui.main_window, error, false);
                        }
                    };

                    match view_data {

                        ViewData::Decoded(RFileDecoded::AnimFragmentBattle(data), ref file_info) => {
                            let file_info = file_info.clone();
                            match FileAnimFragmentBattleView::new_view(&mut tab, app_ui, global_search_ui, pack_file_contents_ui, diagnostics_ui, dependencies_ui, references_ui, data) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        },

                        ViewData::AnimPack(files_info, file_info) => {
                            match PackedFileAnimPackView::new_view(&mut tab, app_ui, pack_file_contents_ui, &file_info, &files_info) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },

                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        },

                        ViewData::Decoded(RFileDecoded::AnimsTable(data), ref file_info) => {
                            let file_info = file_info.clone();
                            match FileAnimsTableDebugView::new_view(&mut tab, data) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        },

                        ViewData::Decoded(decoded @ RFileDecoded::Atlas(_), file_info) => {
                            match PackedFileTableView::new_view(&mut tab, app_ui, global_search_ui, pack_file_contents_ui, diagnostics_ui, dependencies_ui, references_ui, decoded) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        ViewData::Decoded(RFileDecoded::Audio(data), file_info) => {
                            match FileAudioView::new_view(&mut tab, &data) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);

                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                }
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        ViewData::Decoded(RFileDecoded::BMD(data), file_info) => {
                            match FileBMDView::new_view(&mut tab, app_ui, pack_file_contents_ui, &data) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);

                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                }
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        // If the file is a DB PackedFile...
                        ViewData::Decoded(decoded @ RFileDecoded::DB(_), file_info) => {
                            match PackedFileTableView::new_view(&mut tab, app_ui, global_search_ui, pack_file_contents_ui, diagnostics_ui, dependencies_ui, references_ui, decoded) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog_decode_button(app_ui.main_window.static_upcast::<qt_widgets::QWidget>().as_ptr(), error);
                                },
                            }
                        }

                        ViewData::Decoded(RFileDecoded::ESF(data), file_info) => {
                            match PackedFileESFView::new_view(&mut tab, app_ui, global_search_ui, pack_file_contents_ui, diagnostics_ui, dependencies_ui, references_ui, data) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);

                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        ViewData::Decoded(RFileDecoded::GroupFormations(data), file_info) => {
                            let file_info = file_info.clone();
                            let result = if settings_bool(USE_DEBUG_VIEW_GROUP_FORMATIONS) {
                                FileGroupFormationsDebugView::new_view(&mut tab, data)
                            } else {
                                GroupFormationsView::new_view(&mut tab, data, app_ui, pack_file_contents_ui, diagnostics_ui)
                            };

                            match result {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        // If the file is a Image PackedFile, ignore failures while opening.
                        ViewData::Decoded(RFileDecoded::Image(data), file_info) => {
                            match PackedFileImageView::new_view(&mut tab, &data) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);

                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                }
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        // If the file is a Loc PackedFile...
                        ViewData::Decoded(decoded @ RFileDecoded::Loc(_), file_info) => {
                            match PackedFileTableView::new_view(&mut tab, app_ui, global_search_ui, pack_file_contents_ui, diagnostics_ui, dependencies_ui, references_ui, decoded) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        ViewData::Decoded(RFileDecoded::MatchedCombat(data), ref file_info) => {
                            let file_info = file_info.clone();
                            match FileMatchedCombatDebugView::new_view(&mut tab, data) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        ViewData::Decoded(RFileDecoded::PortraitSettings(mut data), file_info) => {
                            match PortraitSettingsView::new_view(&mut tab, &mut data, app_ui, pack_file_contents_ui) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        // If the file is a RigidModel PackedFile...
                        ViewData::Decoded(RFileDecoded::RigidModel(data), file_info) => {
                            match RigidModelView::new_view(&mut tab, &data, app_ui, pack_file_contents_ui, global_search_ui, diagnostics_ui, dependencies_ui, references_ui) {
                                Ok(_) => {

                                   // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);

                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        // If the file is a Text PackedFile...
                        ViewData::Decoded(RFileDecoded::Text(data), file_info) => {
                            PackedFileTextView::new_view(&mut tab, app_ui, pack_file_contents_ui, &data);

                            // Add the file to the 'Currently open' list and make it visible.
                            target_tab_widget.set_current_widget(tab.main_widget());

                            // Fix the quick notes view.
                            let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                            layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                            let mut open_list = UI_STATE.set_open_packedfiles();
                            open_list.push(tab);

                            if data_source == DataSource::PackFile {
                                pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                            }
                        }

                        // If the file is the notes...
                        ViewData::Notes(data) => {
                            PackedFileTextView::new_view(&mut tab, app_ui, pack_file_contents_ui, &data);

                            // Add the file to the 'Currently open' list and make it visible.
                            target_tab_widget.set_current_widget(tab.main_widget());

                            // Fix the quick notes view.
                            let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                            layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                            let mut open_list = UI_STATE.set_open_packedfiles();
                            open_list.push(tab);
                        }

                        ViewData::Decoded(RFileDecoded::UnitVariant(mut data), file_info) => {
                            if settings_bool(USE_DEBUG_VIEW_UNIT_VARIANT) {
                                match UnitVariantDebugView::new_view(&mut tab, data.clone()) {
                                    Ok(_) => {

                                        // Add the file to the 'Currently open' list and make it visible.
                                        target_tab_widget.set_current_widget(tab.main_widget());

                                        // Fix the quick notes view.
                                        let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                        layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                        let mut open_list = UI_STATE.set_open_packedfiles();
                                        open_list.push(tab);
                                        if data_source == DataSource::PackFile {
                                            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                        }
                                    },
                                    Err(error) => {
                                        target_tab_widget.remove_tab(tab_index);
                                        return show_dialog(&app_ui.main_window, error, false);
                                    }
                                }
                            } else {
                                match UnitVariantView::new_view(&mut tab, &mut data, app_ui, pack_file_contents_ui) {
                                    Ok(_) => {

                                        // Add the file to the 'Currently open' list and make it visible.
                                        target_tab_widget.set_current_widget(tab.main_widget());

                                        // Fix the quick notes view.
                                        let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                        layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                        let mut open_list = UI_STATE.set_open_packedfiles();
                                        open_list.push(tab);
                                        if data_source == DataSource::PackFile {
                                            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                        }
                                    },
                                    Err(error) => {
                                        target_tab_widget.remove_tab(tab_index);
                                        return show_dialog(&app_ui.main_window, error, false);
                                    }
                                }
                            }
                        }

                        #[cfg(feature = "support_uic")]
                        ViewData::Decoded(RFileDecoded::UIC(mut data), file_info) => {
                            match FileUICView::new_view(&mut tab, &mut data) {
                                Ok(_) => {

                                    // Add the file to the 'Currently open' list and make it visible.
                                    target_tab_widget.set_current_widget(tab.main_widget());

                                    // Fix the quick notes view.
                                    let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                                    layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                                    let mut open_list = UI_STATE.set_open_packedfiles();
                                    open_list.push(tab);
                                    if data_source == DataSource::PackFile {
                                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                                    }
                                },
                                Err(error) => {
                                    target_tab_widget.remove_tab(tab_index);
                                    return show_dialog(&app_ui.main_window, error, false);
                                }
                            }
                        }

                        // If the file is a CA_VP8 PackedFile...
                        ViewData::Video(data, file_info) => {
                            PackedFileVideoView::new_view(&mut tab, app_ui, pack_file_contents_ui, &data);

                            // Add the file to the 'Currently open' list and make it visible.
                            target_tab_widget.set_current_widget(tab.main_widget());

                            // Fix the quick notes view.
                            let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                            layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                            let mut open_list = UI_STATE.set_open_packedfiles();
                            open_list.push(tab);
                            if data_source == DataSource::PackFile {
                                pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                            }
                        }

                        ViewData::Decoded(RFileDecoded::VMD(data), file_info) => {
                            FileVMDView::new_view(&mut tab, app_ui, pack_file_contents_ui, &data, FileType::VMD);

                            // Add the file to the 'Currently open' list and make it visible.
                            target_tab_widget.set_current_widget(tab.main_widget());

                            // Fix the quick notes view.
                            let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                            layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                            let mut open_list = UI_STATE.set_open_packedfiles();
                            open_list.push(tab);

                            if data_source == DataSource::PackFile {
                                pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                            }
                        },

                        ViewData::Decoded(RFileDecoded::WSModel(data), file_info) => {
                            FileVMDView::new_view(&mut tab, app_ui, pack_file_contents_ui, &data, FileType::WSModel);

                            // Add the file to the 'Currently open' list and make it visible.
                            target_tab_widget.set_current_widget(tab.main_widget());

                            // Fix the quick notes view.
                            let layout = tab.main_widget().layout().static_downcast::<QGridLayout>();
                            layout.add_widget_5a(tab.notes_widget(), 0, 99, layout.row_count(), 1);

                            let mut open_list = UI_STATE.set_open_packedfiles();
                            open_list.push(tab);

                            if data_source == DataSource::PackFile {
                                pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::UpdateTooltip(vec![file_info;1]), data_source, &pack_key);
                            }
                        },

                        ViewData::Unsupported | ViewData::Decoded(..) => target_tab_widget.remove_tab(tab_index),
                    };
                }

                // If it's external, we just create a view with just one button: "Stop Watching External File".
                else {
                    let icon_type = IconType::File(path.to_owned());
                    let icon = TREEVIEW_ICONS.icon(icon_type);

                    let external_path = match call_api(&OpenInExternalProgram { pack: pack_key, path: path.to_owned() }) {
                        Ok(external) => external.path,
                        Err(error) => return show_dialog(&app_ui.main_window, error, false),
                    };

                    let path = Rc::new(RefCell::new(path.to_owned()));

                    PackedFileExternalView::new_view(&path, app_ui, &mut tab, pack_file_contents_ui, &external_path);

                    // Add the file to the 'Currently open' list and make it visible.
                    target_tab_widget.add_tab_3a(tab.main_widget(), icon, &QString::from_std_str(""));
                    target_tab_widget.set_current_widget(tab.main_widget());
                    let mut open_list = UI_STATE.set_open_packedfiles();
                    open_list.push(tab);
                }

                if !is_preview {
                    if let Some(file_view) = UI_STATE.get_open_packedfiles().iter().find(|x| is_same_file(x)) {
                        file_view.set_focus();
                    }
                }
            }
        }

        Self::update_views_names(app_ui);

        // Try to paint the diagnostics results, if any.
        for diagnostic_type in UI_STATE.get_diagnostics().results() {
            DiagnosticsUI::paint_diagnostics_to_view(app_ui, diagnostic_type);
        }

        // This forces the UI to process the events related to making the file view's visible before returning,
        // so stuff that opens a file and scrolls its view actually works.
        let event_loop = QEventLoop::new_0a();
        event_loop.process_events();
    }

    /// This function is used to open views that cannot be open with the normal open_file_view function.
    pub unsafe fn open_special_view(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        global_search_ui: &Rc<GlobalSearchUI>,
        diagnostics_ui: &Rc<DiagnosticsUI>,
        dependencies_ui: &Rc<DependenciesUI>,
        references_ui: &Rc<ReferencesUI>,
        view_type: SpecialView,
    ) {

        // Before anything else, we need to check if the TreeView is unlocked. Otherwise we don't do anything from here on.
        if !UI_STATE.get_packfile_contents_read_only() {

            let (path, name) = match view_type {
                SpecialView::Decoder(ref path) => {

                    // If we don't have an schema, don't even try it.
                    if !is_schema_loaded() {
                        return show_dialog(&app_ui.main_window, "No schema found. You need one to open the decoder.", false);
                    }

                    let mut fake_path = path.to_owned();
                    fake_path.push_str(DECODER_EXTENSION);
                    (fake_path, qtr("decoder_title"))
                },
                SpecialView::Pack(ref path) => (RESERVED_NAME_EXTRA_PACKFILE.to_owned() + "/" + path, QString::from_std_str(path)),
                SpecialView::PackSettings => (RESERVED_NAME_SETTINGS.to_owned(), qtr("settings")),
                SpecialView::PackDependencies => (RESERVED_NAME_DEPENDENCIES_MANAGER_V2.to_owned(), qtr("table_dependency_manager_title")),
            };

            // Close all preview views except the file we're opening. The path used for the manager is empty.
            for file_view in UI_STATE.get_open_packedfiles().iter() {
                let open_path = file_view.path_read();
                let index = app_ui.tab_bar_packed_file.index_of(file_view.main_widget());
                if !open_path.is_empty() && file_view.is_preview() && index != -1 {
                    app_ui.tab_bar_packed_file.remove_tab(index);
                }
            }

            let target_pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();

            // If the manager is already open, or it's hidden, we show it/focus it, instead of opening it again.
            // The match must include the pack key so each open pack has its own special view tab.
            if let Some(tab_widget) = UI_STATE.get_open_packedfiles().iter()
                .filter(|x| x.data_source() == DataSource::PackFile)
                .find(|x| *x.path_read() == path && x.pack_key_copy() == target_pack_key) {

                // Focus it in whichever pane it's already open in (e.g. it may have been moved
                // there via "Move to Other Pane"), rather than always the primary one.
                let owning_tab_widget = app_ui.pane_of(tab_widget.main_widget())
                    .map(|pane| app_ui.tab_widget(pane))
                    .unwrap_or(&app_ui.tab_bar_packed_file);
                let index = owning_tab_widget.index_of(tab_widget.main_widget());

                if index == -1 {
                    let icon_type = IconType::Pack(true);
                    let icon = TREEVIEW_ICONS.icon(icon_type);
                    app_ui.tab_bar_packed_file.add_tab_3a(tab_widget.main_widget(), icon, &name);
                }

                owning_tab_widget.set_current_widget(tab_widget.main_widget());
                return;
            }

            // If it's not already open/hidden, we create it and add it as a new tab.
            let pack_key = target_pack_key;
            let mut tab = FileView::new(&path, &pack_key);
            tab.main_widget().set_parent(&app_ui.tab_bar_packed_file);
            tab.set_is_preview(false);
            let icon_type = IconType::Pack(true);
            let icon = TREEVIEW_ICONS.icon(icon_type);

            match view_type {
                SpecialView::Decoder(ref path) => {
                    match PackedFileDecoderView::new_view(&mut tab, path, app_ui, pack_file_contents_ui) {
                        Ok(_) => {

                            // Add the decoder to the 'Currently open' list and make it visible.
                            app_ui.tab_bar_packed_file.add_tab_3a(tab.main_widget(), icon, &name);
                            app_ui.tab_bar_packed_file.set_current_widget(tab.main_widget());
                            let mut open_list = UI_STATE.set_open_packedfiles();
                            open_list.push(tab);
                        },
                        Err(error) => return show_dialog(&app_ui.main_window, error, false),
                    }
                }
                SpecialView::Pack(ref path) => {
                    let pathbuf = PathBuf::from(path.to_owned());
                    match PackFileExtraView::new_view(&mut tab, app_ui, pack_file_contents_ui, pathbuf) {
                        Ok(_) => {
                            app_ui.tab_bar_packed_file.add_tab_3a(tab.main_widget(), icon, &name);
                            app_ui.tab_bar_packed_file.set_current_widget(tab.main_widget());
                            UI_STATE.set_open_packedfiles().push(tab);
                        }
                        Err(error) => show_dialog(&app_ui.main_window, error, false),
                    }
                },
                SpecialView::PackSettings => {
                    match PackFileSettingsView::new_view(&mut tab, app_ui, pack_file_contents_ui) {
                        Ok(_) => {
                            app_ui.tab_bar_packed_file.add_tab_3a(tab.main_widget(), icon, &name);
                            app_ui.tab_bar_packed_file.set_current_widget(tab.main_widget());
                            UI_STATE.set_open_packedfiles().push(tab);
                        },
                        Err(error) => return show_dialog(&app_ui.main_window, error, false),
                    }
                },
                SpecialView::PackDependencies => {
                    match DependenciesManagerView::new_view(&mut tab, app_ui, global_search_ui, pack_file_contents_ui, diagnostics_ui, dependencies_ui, references_ui) {
                        Ok(_) => {

                            // Add the manager to the 'Currently open' list and make it visible.
                            app_ui.tab_bar_packed_file.add_tab_3a(tab.main_widget(), icon, &name);
                            app_ui.tab_bar_packed_file.set_current_widget(tab.main_widget());
                            UI_STATE.set_open_packedfiles().push(tab);
                        },
                        Err(error) => return show_dialog(&app_ui.main_window, error, false),
                    }
                }
            }
        }

        Self::update_views_names(app_ui);
    }

    /// This function is the one that takes care of the creation of different Files, including making sure we can create them,
    /// and triggering the relevant dialogs for each file type.
    pub unsafe fn new_file(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>, file_type: FileType) {

        // DB Files require the dependencies cache to be generated, and the schemas to be downloaded.
        if file_type == FileType::DB {

            if !is_schema_loaded() {
                return show_dialog(&app_ui.main_window, "There is no Schema for the Game Selected.", false);
            }

            let it_is = is_dependency_database_loaded(false);
            if !it_is { return show_dialog(&app_ui.main_window, "The dependencies cache for the Game Selected is either missing, outdated, or it was generated without the Assembly Kit. Please, re-generate it and try again.", false); }
        }

        if file_type == FileType::PortraitSettings && GAME_SELECTED.read().unwrap().portrait_settings_version().is_none() {
            return show_dialog(&app_ui.main_window, "Creating PortraitSettings files is currently not supported for this game.", false);
        }

        // Create the "New File" dialog and wait for his data (or a cancellation). If we receive None, we do nothing. If we receive Some,
        // we still have to check if it has been any error during the creation of the File (for example, no definition for DB Tables).
        match Self::new_file_dialog(app_ui, pack_file_contents_ui, file_type) {
            Ok(new_file) => {
                if let Some(mut new_file) = new_file {

                    // Check for empty names.
                    match new_file {
                        NewFile::AnimPack(ref mut name) |
                        NewFile::Loc(ref mut name) |
                        NewFile::VMD(ref mut name) |
                        NewFile::WSModel(ref mut name) |
                        NewFile::Text(ref mut name, _) |
                        NewFile::PortraitSettings(ref mut name, _, _) |
                        NewFile::DB(ref mut name, _, _) => {

                            // If the name is_empty, stop.
                            if name.is_empty() {
                                return show_dialog(&app_ui.main_window, "Only my hearth can be empty.", false)
                            }
                        }
                    }

                    // If we reach this place, we get the full path of the file.
                    let selected_paths = pack_file_contents_ui.packfile_contents_tree_view().get_path_from_selection();
                    let full_path = match new_file {
                        NewFile::AnimPack(ref name) |
                        NewFile::Loc(ref name) |
                        NewFile::PortraitSettings(ref name, _, _) |
                        NewFile::VMD(ref name) |
                        NewFile::WSModel(ref name) |
                        NewFile::Text(ref name, _) => {

                            if selected_paths.len() == 1 {
                                let mut complete_path = selected_paths[0].to_owned();
                                if !complete_path.is_empty() && !complete_path.ends_with('/') {
                                    complete_path.push('/');
                                }
                                complete_path.push_str(name);
                                complete_path
                            }
                            else {
                                return show_dialog(&app_ui.main_window, "Multiple selected paths? This should never happen. Pls, report it, because its a bug.", false)
                            }
                        },
                        NewFile::DB(ref name, ref table, _) => {
                            format!("db/{table}/{name}")
                        }
                    };

                    // Check if the File already exists, and report it if so.
                    let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
                    let exists = file_exists(&pack_key, &full_path);
                    if exists {
                        return show_dialog(&app_ui.main_window, format!("A file with this path ({full_path})' already exists in the Pack."), false)
                    }

                    // Get the response, just in case it failed.
                    match call_api(&CreateFile { pack: pack_key.clone(), path: full_path.to_owned(), kind: NewFileKind::from(new_file) }) {
                        Ok(_) => {
                            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Add(vec![ContainerPath::File(full_path); 1]), DataSource::PackFile, &pack_key);
                            UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
                        }
                        Err(error) => show_dialog(&app_ui.main_window, error, false),
                    }
                }
            },
            Err(error) => show_dialog(&app_ui.main_window, error, false),
        }
    }

    /// This function creates a new PackedFile based on the current path selection, being:
    /// - `db/xxxx` -> DB Table.
    /// - `text/xxxx` -> Loc Table.
    /// - `script/xxxx` -> Lua PackedFile.
    /// - `variantmeshes/variantmeshdefinitions/xxxx` -> VMD PackedFile.
    ///
    /// The name used for each packfile is a generic one.
    pub unsafe fn new_queek_packed_file(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>) {

        // Get the currently selected path and, depending on the selected path, generate one packfile or another.
        let selected_items = <QPtr<QTreeView> as PackTree>::get_item_types_from_main_treeview_selection(pack_file_contents_ui);
        if selected_items.len() == 1 {
            let item = &selected_items[0];

            let path = match item {
                ContainerPath::File(_) => item.parent_path().to_lowercase(),
                ContainerPath::Folder(path) => path.to_owned().to_lowercase(),
            };
            let path_split = path.split('/').collect::<Vec<_>>();

            if let Some(mut name) = Self::new_packed_file_name_dialog(app_ui, pack_file_contents_ui) {

                // DB Check.
                let (new_path, new_packed_file) = if (path.starts_with("db/") || path.starts_with("ceo_db/")) && (path_split.len() == 2 || path_split.len() == 3) {
                    let new_path = format!("{path}/{name}");
                    let table = path_split[1];

                    let version = match dependency_table_version(table) {
                        Ok(data) => data,
                        Err(error) => return show_dialog(&app_ui.main_window, error, false),
                    };

                    let new_packed_file = NewFile::DB(name.to_owned(), table.to_owned(), version);
                    (new_path, new_packed_file)
                }

                // Loc Check.
                else if path.starts_with("text") && !path.is_empty() {
                    if !name.ends_with(".loc") { name.push_str(".loc"); }
                    let mut new_path = path.to_owned();

                    if !new_path.ends_with('/') {
                        new_path.push('/');
                    }
                    new_path.push_str(&name);

                    let new_packed_file = NewFile::Loc(name.to_owned());
                    (new_path, new_packed_file)
                }

                // Lua Check.
                else if path.starts_with("script") && !path.is_empty() {
                    if !name.ends_with(".lua") { name.push_str(".lua"); }
                    let mut new_path = path.to_owned();

                    if !new_path.ends_with('/') {
                        new_path.push('/');
                    }
                    new_path.push_str(&name);

                    let new_packed_file = NewFile::Text(name.to_owned(), TextFormat::Lua);
                    (new_path, new_packed_file)
                }

                // VMD Check.
                else if path.starts_with("variantmeshes/variantmeshdefinitions") && !path.is_empty() {
                    if !name.ends_with(".variantmeshdefinition") { name.push_str(".variantmeshdefinition"); }
                    let mut new_path = path.to_owned();

                    if !new_path.ends_with('/') {
                        new_path.push('/');
                    }
                    new_path.push_str(&name);

                    let new_packed_file = NewFile::VMD(name.to_owned());
                    (new_path, new_packed_file)
                }

                // Neutral Check, for folders without a predefined type.
                else {
                    return show_dialog(&app_ui.main_window, "I don't know what type of file goes in that folder, boi.", false);
                };

                // Check if the PackedFile already exists, and report it if so.
                let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
                let exists = file_exists(&pack_key, &new_path);
                if exists { return show_dialog(&app_ui.main_window, "The provided file/s already exists in the current path.", false)}

                // Create the PackFile.
                match call_api(&CreateFile { pack: pack_key.clone(), path: new_path.to_owned(), kind: NewFileKind::from(new_packed_file) }) {
                    Ok(_) => {
                        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Add(vec![ContainerPath::File(new_path); 1]), DataSource::PackFile, &pack_key);
                        UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
                    }
                    Err(error) => show_dialog(&app_ui.main_window, error, false),
                }
            }
        }
    }

    /// This function creates the entire "New Folder" dialog.
    ///
    /// It returns the new name of the Folder, or None if the dialog is canceled or closed.
    pub unsafe fn new_folder_dialog(app_ui: &Rc<Self>) -> Option<String> {
        let dialog = QDialog::new_1a(&app_ui.main_window);
        dialog.set_window_title(&qtr("new_folder"));
        dialog.set_modal(true);
        dialog.resize_2a(600, 20);

        let main_grid = create_grid_layout(dialog.static_upcast());

        let new_folder_line_edit = QLineEdit::new();
        new_folder_line_edit.set_text(&qtr("new_folder_default"));
        let new_folder_button = QPushButton::from_q_string(&qtr("new_folder"));

        main_grid.add_widget_5a(& new_folder_line_edit, 0, 0, 1, 1);
        main_grid.add_widget_5a(& new_folder_button, 0, 1, 1, 1);
        new_folder_button.released().connect(dialog.slot_accept());

        if dialog.exec() == 1 { Some(new_folder_line_edit.text().to_std_string()) }
        else { None }
    }

    /// This function creates all the "New File" dialogs.
    ///
    /// It returns the type/name of the new file, or None if the dialog is canceled or closed.
    pub unsafe fn new_file_dialog(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>, file_type: FileType) -> Result<Option<NewFile>> {

        // Load the UI Template.
        let template_path = if cfg!(debug_assertions) { NEW_FILE_VIEW_DEBUG } else { NEW_FILE_VIEW_RELEASE };
        let main_widget = load_template(app_ui.main_window(), template_path)?;
        let dialog = main_widget.static_downcast::<QDialog>();

        // Create and configure the "New PackedFile" Dialog.
        match file_type {
            FileType::AnimPack => dialog.set_window_title(&qtr("new_animpack_file")),
            FileType::DB => dialog.set_window_title(&qtr("new_db_file")),
            FileType::Loc => dialog.set_window_title(&qtr("new_loc_file")),
            FileType::Text => dialog.set_window_title(&qtr("new_txt_file")),
            FileType::PortraitSettings => dialog.set_window_title(&qtr("new_portrait_settings_file")),
            _ => unimplemented!(),
        }

        // Common section.
        let name_line_edit: QPtr<QLineEdit> = find_widget(&main_widget.static_upcast(), "name_line_edit")?;
        let message_widget: QPtr<QWidget> = find_widget(&main_widget.static_upcast(), "message_widget")?;
        let button_box: QPtr<QDialogButtonBox> = find_widget(&main_widget.static_upcast(), "button_box")?;
        button_box.button(StandardButton::Ok).released().connect(dialog.slot_accept());
        kmessage_widget_close_safe(&message_widget.as_ptr());

        // DB section.
        let table_extra_widget: QPtr<QWidget> = find_widget(&main_widget.static_upcast(), "db_widget")?;
        let table_filter_line_edit: QPtr<QLineEdit> = find_widget(&main_widget.static_upcast(), "filter_line_edit")?;
        let table_dropdown: QPtr<QComboBox> = find_widget(&main_widget.static_upcast(), "table_combo_box")?;
        let table_filter = QSortFilterProxyModel::new_1a(&dialog);
        let table_model = QStandardItemModel::new_1a(&dialog);
        table_filter.set_source_model(&table_model);
        table_dropdown.set_model(&table_filter);
        table_filter_line_edit.set_placeholder_text(&qtr("packedfile_filter"));
        table_filter_line_edit.set_focus_0a();
        table_filter_line_edit.text_changed().connect(&SlotNoArgs::new(&dialog, move || {
            table_filter.set_filter_regular_expression_q_regular_expression(&QRegularExpression::new_1a(&table_filter_line_edit.text()));
        }));

        // Portrait Settings section.
        let portrait_settings_extra_widget: QPtr<QWidget> = find_widget(&main_widget.static_upcast(), "portrait_settings_widget")?;
        let portrait_settings_scroll_area: QPtr<QScrollArea> = find_widget(&main_widget.static_upcast(), "portrait_settings_scroll_area")?;
        let portrait_settings_scroll_area_widget: QPtr<QWidget> = find_widget(&main_widget.static_upcast(), "portrait_settings_scroll_area_widget")?;
        let portrait_settings_art_set_id_model = QStandardItemModel::new_1a(&dialog);
        let portrait_settings_copy_column_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "copy_column_label")?;
        let portrait_settings_copy_from_column_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "copy_from_column_label")?;
        let portrait_settings_copy_to_column_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "copy_to_column_label")?;
        let mut portrait_settings_widgets = vec![];
        portrait_settings_copy_column_label.set_text(&qtr("new_portrait_settings_copy_column"));
        portrait_settings_copy_from_column_label.set_text(&qtr("new_portrait_settings_copy_from_column"));
        portrait_settings_copy_to_column_label.set_text(&qtr("new_portrait_settings_copy_to_column"));

        // Hide all extra widgets by default, and only make the ones we need visible.
        table_extra_widget.set_visible(false);
        portrait_settings_extra_widget.set_visible(false);

        // The default file name is the Pack name.
        //
        // That's because usually modders name many of the mod files like that.
        let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
        let pack_name = pack_details(&pack_key).map(|details| details.summary.name).unwrap_or_default();
        let pack_name = if pack_name.to_lowercase().ends_with(".pack") {
            let mut pack_name = pack_name;
            pack_name.pop();
            pack_name.pop();
            pack_name.pop();
            pack_name.pop();
            pack_name.pop();
            pack_name
        } else { pack_name };

        match file_type {
            FileType::AnimPack => name_line_edit.set_text(&QString::from_std_str(format!("{pack_name}.animpack"))),
            FileType::DB => {
                // The game tables, and the startpos and twad ones of the schema. They come sorted.
                let tables = call_api(&ListDependencyTables {}).map(|tables| tables.tables).unwrap_or_default();
                tables.keys().for_each(|x| table_model.append_row_q_standard_item(QStandardItem::from_q_string(&QString::from_std_str(x)).into_ptr()));

                name_line_edit.set_text(&QString::from_std_str(&pack_name));
                table_extra_widget.set_visible(true);
            },
            FileType::Loc => name_line_edit.set_text(&QString::from_std_str(format!("{pack_name}.loc"))),
            FileType::Text => name_line_edit.set_text(&QString::from_std_str(format!("{pack_name}.txt"))),
            FileType::PortraitSettings => {
                let art_set_ids = |include_packs, include_dependencies| {
                    let request = GetColumnValues {
                        table_name: "campaign_character_arts_tables".to_owned(),
                        column: "art_set_id".to_owned(),
                        include_packs,
                        include_dependencies,
                        prefix: String::new(),
                        offset: 0,
                        limit: Some(usize::MAX),
                    };

                    call_api(&request).map(|values| values.values).unwrap_or_default()
                };

                let local_art_set_ids = art_set_ids(true, false);
                let dependencies_art_set_ids = art_set_ids(false, true);

                for art_set_id in dependencies_art_set_ids.iter().sorted_unstable() {
                    let item = QStandardItem::from_q_string(&QString::from_std_str(art_set_id));
                    portrait_settings_art_set_id_model.append_row_q_standard_item(item.into_ptr());
                }

                // We need one row for each art set id we need an entry for.
                let base_layout = portrait_settings_scroll_area_widget.layout().static_downcast::<QGridLayout>();
                for (index, art_set_id) in local_art_set_ids.iter().sorted_unstable().enumerate() {
                    let use_check_box = QCheckBox::from_q_widget(&portrait_settings_scroll_area);
                    let art_set_id_to_copy_combo_box = QComboBox::new_1a(&portrait_settings_scroll_area);
                    let arrow_label = QLabel::from_q_string_q_widget(&QString::from_std_str("<html><head/><body><p>→</p></body></html>"), &portrait_settings_scroll_area);
                    let art_set_id_new_line_edit = QLineEdit::from_q_string_q_widget(&QString::from_std_str(art_set_id), &portrait_settings_scroll_area);

                    use_check_box.set_checked(true);
                    art_set_id_to_copy_combo_box.set_model(&portrait_settings_art_set_id_model);
                    art_set_id_new_line_edit.set_read_only(true);

                    base_layout.add_widget_5a(&use_check_box, index as i32 + 2, 0, 1, 1);
                    base_layout.add_widget_5a(&art_set_id_to_copy_combo_box, index as i32 + 2, 1, 1, 1);
                    base_layout.add_widget_5a(&arrow_label, index as i32 + 2, 2, 1, 1);
                    base_layout.add_widget_5a(&art_set_id_new_line_edit, index as i32 + 2, 3, 1, 1);

                    portrait_settings_widgets.push((use_check_box, art_set_id_to_copy_combo_box, art_set_id_new_line_edit));
                }

                name_line_edit.set_text(&QString::from_std_str(format!("portrait_settings_{pack_name}.bin")));
                name_line_edit.set_focus_0a();
                portrait_settings_extra_widget.set_visible(true);
            },
            _ => unimplemented!(),
        }

        // Force resize down to fix issues with certain modes.
        dialog.resize_2a(500, 100);

        // Show the Dialog and, if we hit the "Ok" button, return the corresponding NewPackedFileType.
        if dialog.exec() == 1 {
            let mut file_name = name_line_edit.text().to_std_string();
            match file_type {
                FileType::AnimPack => {
                    if !file_name.ends_with(animpack::EXTENSION) {
                        file_name.push_str(animpack::EXTENSION);
                    }
                    Ok(Some(NewFile::AnimPack(file_name)))
                }

                FileType::DB => {
                    let table = table_dropdown.current_text().to_std_string();
                    let version = dependency_table_version(&table)?;
                    Ok(Some(NewFile::DB(file_name, table, version)))
                },
                FileType::Loc => {
                    if !file_name.ends_with(loc::EXTENSION) {
                        file_name.push_str(loc::EXTENSION);
                    }
                    Ok(Some(NewFile::Loc(file_name)))
                },
                FileType::Text => {
                    if !text::EXTENSIONS.iter().any(|(x, _)| file_name.ends_with(x)) && !file_name.ends_with(text::EXTENSION_VMD.0) && !file_name.ends_with(text::EXTENSION_WSMODEL.0) {
                        file_name.push_str(".txt");
                    }

                    if let Some((_, text_format)) = text::EXTENSIONS.iter().find(|(x, _)| file_name.ends_with(x)) {
                        Ok(Some(NewFile::Text(file_name, *text_format)))
                    } else if file_name.ends_with(text::EXTENSION_VMD.0) {
                        Ok(Some(NewFile::VMD(file_name)))
                    } else if file_name.ends_with(text::EXTENSION_WSMODEL.0) {
                        Ok(Some(NewFile::WSModel(file_name)))
                    } else {
                        Ok(Some(NewFile::Text(file_name, TextFormat::Plain)))
                    }
                },
                FileType::PortraitSettings => {
                    if !file_name.ends_with(portrait_settings::EXTENSION) {
                        file_name.push_str(portrait_settings::EXTENSION);
                    }

                    if !file_name.starts_with("portrait_settings_") {
                        file_name = format!("portrait_settings_{file_name}");
                    }

                    let mut import_entries = vec![];
                    for (checkbox, source_combo, dest_line_edit) in &portrait_settings_widgets {
                        if checkbox.is_checked() {
                            import_entries.push((source_combo.current_text().to_std_string(), dest_line_edit.text().to_std_string()));
                        }
                    }

                    // Unwrap because we already check it's valid before calling this function. If it crashes here, it's a bug in the caller.
                    Ok(Some(NewFile::PortraitSettings(file_name, GAME_SELECTED.read().unwrap().portrait_settings_version().unwrap(), import_entries)))
                },
                _ => unimplemented!(),
            }
        }

        // Otherwise, return None.
        else { Ok(None) }
    }

    /// This function creates the "New PackedFile's Name" dialog when creating a new QueeK PackedFile.
    ///
    /// It returns the new name of the PackedFile, or `None` if the dialog is canceled or closed.
    unsafe fn new_packed_file_name_dialog(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>) -> Option<String> {

        // Create and configure the dialog.
        let dialog = QDialog::new_1a(&app_ui.main_window);
        dialog.set_window_title(&qtr("new_packedfile_name"));
        dialog.set_modal(true);
        dialog.resize_2a(400, 50);

        let main_grid = create_grid_layout(dialog.static_upcast());
        let name_line_edit = QLineEdit::new();
        let accept_button = QPushButton::from_q_string(&qtr("gen_loc_accept"));

        let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
        let packfile_name = pack_details(&pack_key).map(|details| details.summary.name).unwrap_or_default();
        let packfile_name = if packfile_name.to_lowercase().ends_with(".pack") {
            let mut packfile_name = packfile_name;
            packfile_name.pop();
            packfile_name.pop();
            packfile_name.pop();
            packfile_name.pop();
            packfile_name.pop();
            packfile_name
        } else { packfile_name };

        name_line_edit.set_text(&QString::from_std_str(packfile_name));

        main_grid.add_widget_5a(&name_line_edit, 1, 0, 1, 1);
        main_grid.add_widget_5a(&accept_button, 1, 1, 1, 1);

        accept_button.released().connect(dialog.slot_accept());

        if dialog.exec() == 1 {
            let new_text = name_line_edit.text().to_std_string();
            if new_text.is_empty() { None } else { Some(name_line_edit.text().to_std_string()) }
        } else { None }
    }

    /// This function creates the entire "Merge Tables" dialog. It returns the stuff set in it.
    pub unsafe fn merge_tables_dialog(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>) -> Option<(String, bool, bool)> {

        let dialog = QDialog::new_1a(&app_ui.main_window);
        dialog.set_window_title(&qtr("merge_tables"));
        dialog.set_modal(true);

        // Create the main Grid.
        let main_grid = create_grid_layout(dialog.static_upcast());
        let name_line_edit = QLineEdit::new();

        let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
        let packfile_name = pack_details(&pack_key).map(|details| details.summary.name).unwrap_or_default();
        let packfile_name = if packfile_name.to_lowercase().ends_with(".pack") {
            let mut packfile_name = packfile_name;
            packfile_name.pop();
            packfile_name.pop();
            packfile_name.pop();
            packfile_name.pop();
            packfile_name.pop();
            packfile_name
        } else { packfile_name };

        name_line_edit.set_text(&QString::from_std_str(packfile_name));

        let delete_source_tables = QCheckBox::from_q_string(&qtr("merge_tables_delete_option"));
        let delta_merge = QCheckBox::from_q_string(&qtr("merge_tables_delta_merge"));

        let accept_button = QPushButton::from_q_string(&qtr("gen_loc_accept"));
        main_grid.add_widget_5a(&name_line_edit, 0, 0, 1, 1);
        main_grid.add_widget_5a(&delete_source_tables, 1, 0, 1, 1);
        main_grid.add_widget_5a(&delta_merge, 2, 0, 1, 1);
        main_grid.add_widget_5a(&accept_button, 3, 0, 1, 1);

        // What happens when we hit the "Search" button.
        accept_button.released().connect(dialog.slot_accept());

        // Execute the dialog.
        if dialog.exec() == 1 {
            let text = name_line_edit.text().to_std_string();
            let delete_source_tables = delete_source_tables.is_checked();
            let delta_merge = delta_merge.is_checked();
            if !text.is_empty() { Some((text, delete_source_tables, delta_merge)) }
            else { None }
        }

        // Otherwise, return None.
        else { None }
    }

    /// This function creates the "Merge Conflicts" dialog, letting the user pick which source's value
    /// to keep for each delta-merge conflict.
    ///
    /// Returns the chosen resolutions, or `None` if the dialog was canceled (aborting the whole merge).
    pub unsafe fn merge_conflicts_dialog(app_ui: &Rc<Self>, conflicts: &[MergeConflict]) -> Option<Vec<MergeResolution>> {

        let template_path = if cfg!(debug_assertions) { MERGE_CONFLICTS_VIEW_DEBUG } else { MERGE_CONFLICTS_VIEW_RELEASE };
        let main_widget = load_template(app_ui.main_window(), template_path).ok()?;
        let dialog = main_widget.static_downcast::<QDialog>();

        let info_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "info_label").ok()?;
        let bulk_actions_widget: QPtr<QWidget> = find_widget(&main_widget.static_upcast(), "bulk_actions_widget").ok()?;
        let conflicts_table: QPtr<QTableWidget> = find_widget(&main_widget.static_upcast(), "conflicts_table").ok()?;
        let button_box: QPtr<QDialogButtonBox> = find_widget(&main_widget.static_upcast(), "button_box").ok()?;

        dialog.set_window_title(&qtr("merge_conflicts_title"));
        info_label.set_text(&qtr("merge_conflicts_info"));

        let headers = QListOfQString::new_0a();
        for key in ["gen_loc_row", "merge_conflicts_field", "merge_conflicts_resolution"] {
            headers.append_q_string(&qtr(key));
        }
        conflicts_table.set_horizontal_header_labels(&headers);

        // One row and one candidate combo box per conflict, the combo listing each candidate value
        // tagged with the source(s) that proposed it.
        conflicts_table.set_row_count(conflicts.len() as i32);
        let combos = conflicts.iter().enumerate().map(|(row, conflict)| {
            let row_item = QTableWidgetItem::from_q_string(&QString::from_std_str(conflict.row_key.join(", ")));
            let field_item = QTableWidgetItem::from_q_string(&QString::from_std_str(&conflict.field_name));
            conflicts_table.set_item(row as i32, 0, row_item.into_ptr());
            conflicts_table.set_item(row as i32, 1, field_item.into_ptr());

            let combo = QComboBox::new_1a(&conflicts_table);
            for candidate in &conflict.candidates {
                let sources = candidate.source_paths.iter().map(|path| path.rsplit('/').next().unwrap_or(path)).join(", ");
                combo.add_item_q_string(&QString::from_std_str(format!("{} ({sources})", candidate.value)));
            }

            conflicts_table.set_cell_widget(row as i32, 2, &combo);
            combo
        }).collect::<Vec<_>>();

        // One "keep all from <source>" button per distinct source path, to bulk-fill every row that
        // has a candidate from that source.
        let mut source_paths = conflicts.iter()
            .flat_map(|conflict| conflict.candidates.iter().flat_map(|candidate| candidate.source_paths.iter().cloned()))
            .collect::<Vec<_>>();
        source_paths.sort();
        source_paths.dedup();

        let conflicts = conflicts.to_vec();
        let _bulk_slots = source_paths.iter().map(|source_path| {
            let source_name = source_path.rsplit('/').next().unwrap_or(source_path);
            let button = QPushButton::from_q_string(&qtre("merge_conflicts_keep_all_from", &[source_name]));
            bulk_actions_widget.layout().add_widget(&button);

            let combo_ptrs = combos.iter().map(|combo| combo.as_ptr()).collect::<Vec<_>>();
            let conflicts = conflicts.clone();
            let source_path = source_path.clone();
            let slot = SlotNoArgs::new(&dialog, move || {
                for (index, conflict) in conflicts.iter().enumerate() {
                    if let Some(candidate_index) = conflict.candidates.iter().position(|candidate| candidate.source_paths.contains(&source_path)) {
                        combo_ptrs[index].set_current_index(candidate_index as i32);
                    }
                }
            });

            button.released().connect(&slot);
            (button, slot)
        }).collect::<Vec<_>>();

        let ok_button = button_box.button(StandardButton::Ok);
        ok_button.set_text(&qtr("ok"));
        button_box.button(StandardButton::Cancel).set_text(&qtr("cancel"));
        ok_button.released().connect(dialog.slot_accept());

        if dialog.exec() == 1 {
            Some(conflicts.iter().zip(combos.iter()).map(|(conflict, combo)| {
                let candidate = &conflict.candidates[combo.current_index() as usize];
                MergeResolution { row_key: conflict.row_key.clone(), field_name: conflict.field_name.clone(), chosen_value: candidate.value.clone() }
            }).collect())
        } else {
            None
        }
    }

    /// This function creates the "Pack Map" dialog.
    ///
    /// It returns the tile maps and tiles to add, or `None` if the dialog is canceled or closed.
    pub unsafe fn pack_map_dialog(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>) -> Result<Option<(Vec<PathBuf>, Vec<(PathBuf, String)>)>> {

        // Load the UI Template.
        let template_path = if cfg!(debug_assertions) { PACK_MAP_VIEW_DEBUG } else { PACK_MAP_VIEW_RELEASE };
        let main_widget = load_template(app_ui.main_window(), template_path)?;
        let dialog = main_widget.static_downcast::<QDialog>();

        // Create and configure the dialog.
        let tile_maps_groupbox: QPtr<QGroupBox> = find_widget(&main_widget.static_upcast(), "tile_maps_groupbox")?;
        let tile_maps_add_selected: QPtr<QToolButton> = find_widget(&main_widget.static_upcast(), "tile_maps_add_selected")?;
        let tile_maps_remove_selected: QPtr<QToolButton> = find_widget(&main_widget.static_upcast(), "tile_maps_remove_selected")?;
        let tile_maps_available: QPtr<QListView> = find_widget(&main_widget.static_upcast(), "tile_maps_available")?;
        let tile_maps_to_add: QPtr<QListView> = find_widget(&main_widget.static_upcast(), "tile_maps_to_add")?;

        let tiles_groupbox: QPtr<QGroupBox> = find_widget(&main_widget.static_upcast(), "tiles_groupbox")?;
        let tiles_add_selected: QPtr<QToolButton> = find_widget(&main_widget.static_upcast(), "tiles_add_selected")?;
        let tiles_remove_selected: QPtr<QToolButton> = find_widget(&main_widget.static_upcast(), "tiles_remove_selected")?;
        let tiles_available: QPtr<QListView> = find_widget(&main_widget.static_upcast(), "tiles_available")?;
        let tiles_to_add: QPtr<QListView> = find_widget(&main_widget.static_upcast(), "tiles_to_add")?;

        let button_box: QPtr<QDialogButtonBox> = find_widget(&main_widget.static_upcast(), "button_box")?;

        let tile_maps_available_model = QStandardItemModel::new_1a(&tile_maps_available);
        let tile_maps_to_add_model = QStandardItemModel::new_1a(&tile_maps_to_add);
        let tiles_available_model = QStandardItemModel::new_1a(&tiles_available);
        let tiles_to_add_model = QStandardItemModel::new_1a(&tiles_to_add);

        let tile_maps_available_filter = QSortFilterProxyModel::new_1a(&tile_maps_available_model);
        let tile_maps_to_add_filter = QSortFilterProxyModel::new_1a(&tile_maps_to_add_model);
        let tiles_available_filter = QSortFilterProxyModel::new_1a(&tiles_available_model);
        let tiles_to_add_filter = QSortFilterProxyModel::new_1a(&tiles_to_add_model);
        tile_maps_available_filter.set_source_model(&tile_maps_available_model);
        tile_maps_to_add_filter.set_source_model(&tile_maps_to_add_model);
        tiles_available_filter.set_source_model(&tiles_available_model);
        tiles_to_add_filter.set_source_model(&tiles_to_add_model);
        tile_maps_available.set_model(&tile_maps_available_filter);
        tile_maps_to_add.set_model(&tile_maps_to_add_filter);
        tiles_available.set_model(&tiles_available_filter);
        tiles_to_add.set_model(&tiles_to_add_filter);

        tile_maps_available_filter.sort_2a(0, SortOrder::AscendingOrder);
        tile_maps_to_add_filter.sort_2a(0, SortOrder::AscendingOrder);
        tiles_available_filter.sort_2a(0, SortOrder::AscendingOrder);
        tiles_to_add_filter.sort_2a(0, SortOrder::AscendingOrder);

        dialog.set_window_title(&qtr("pack_map"));
        tile_maps_groupbox.set_title(&qtr("tile_maps"));
        tiles_groupbox.set_title(&qtr("tiles"));

        // Populate the lists with the available tile maps and tiles from the assembly kit.
        let game_key = GAME_SELECTED.read().unwrap().key();
        let ak_path = settings_path_buf(&format!("{game_key}_assembly_kit"));

        let tile_maps_path = ak_path.join("working_data/terrain/battles");
        let tile_maps = final_folders_from_subdir(&tile_maps_path, true)?;
        let tile_maps_strip_name = tile_maps.iter().flat_map(|tile_map| tile_map.strip_prefix(&tile_maps_path)).collect::<Vec<_>>();


        let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
        for (index, tile_map) in tile_maps.iter().enumerate() {
            let tile_map_name = tile_maps_strip_name[index].to_string_lossy().replace('\\', "/");
            let item = QStandardItem::from_q_string(&QString::from_std_str(&tile_map_name));
            item.set_data_2a(&QVariant::from_q_string(&QString::from_std_str(tile_map.to_string_lossy())), 20);
            item.set_editable(false);

            let exists = folder_exists(&pack_key, &format!("terrain/battles/{tile_map_name}"));
            if exists {
                tile_maps_to_add_model.append_row_q_standard_item(item.into_ptr());
            } else {
                tile_maps_available_model.append_row_q_standard_item(item.into_ptr());
            }
        }

        let tiles_path = ak_path.join("working_data/terrain/tiles/battle");
        let tiles = final_folders_from_subdir(&tiles_path, true)?;
        let tiles_strip_name = tiles.iter().flat_map(|tile| tile.strip_prefix(&tiles_path)).collect::<Vec<_>>();
        for (index, tile) in tiles.iter().enumerate() {
            let tile_name = tiles_strip_name[index].to_string_lossy().replace('\\', "/");

            // Ignore the database folder, as it's not a tile itself.
            if tile_name != "_tile_database/TILES" {

                let item = QStandardItem::from_q_string(&QString::from_std_str(&tile_name));
                item.set_data_2a(&QVariant::from_q_string(&QString::from_std_str(tile.to_string_lossy())), 20);
                item.set_editable(false);

                let exists = folder_exists(&pack_key, &format!("terrain/tiles/battle/{tile_name}"));
                if exists {
                    tiles_to_add_model.append_row_q_standard_item(item.into_ptr());
                } else {
                    tiles_available_model.append_row_q_standard_item(item.into_ptr());
                }
            }
        }

        // Actions
        let tile_maps_available_ptr = tile_maps_available.as_ptr();
        let tile_maps_available_filter_ptr = tile_maps_available_filter.as_ptr();
        let tile_maps_available_model_ptr = tile_maps_available_model.as_ptr();
        let tile_maps_to_add_ptr = tile_maps_to_add.as_ptr();
        let tile_maps_to_add_filter_ptr = tile_maps_to_add_filter.as_ptr();
        let tile_maps_to_add_model_ptr = tile_maps_to_add_model.as_ptr();
        let tile_maps_add_selected_slot = SlotNoArgs::new(&dialog, move || {
            let selected = tile_maps_available_ptr.selection_model().selected_indexes();
            let mut indexes = (0..selected.count()).map(|row| tile_maps_available_filter_ptr.map_to_source(selected.at(row))).collect::<Vec<_>>();
            indexes.sort_by_key(|index| index.row());
            indexes.reverse();

            for index in &indexes {
                let new_item = QStandardItem::from_q_string(&index.data_0a().to_string());
                new_item.set_data_2a(&index.data_1a(20), 20);
                new_item.set_editable(false);
                tile_maps_to_add_model_ptr.append_row_q_standard_item(new_item.into_ptr());

                tile_maps_available_model_ptr.remove_row_1a(index.row());
            }
        });

        let tile_maps_remove_selected_slot = SlotNoArgs::new(&dialog, move || {
            let selected = tile_maps_to_add_ptr.selection_model().selected_indexes();
            let mut indexes = (0..selected.count()).map(|row| tile_maps_to_add_filter_ptr.map_to_source(selected.at(row))).collect::<Vec<_>>();
            indexes.sort_by_key(|index| index.row());
            indexes.reverse();

            for index in &indexes {
                let new_item = QStandardItem::from_q_string(&index.data_0a().to_string());
                new_item.set_data_2a(&index.data_1a(20), 20);
                new_item.set_editable(false);
                tile_maps_available_model_ptr.append_row_q_standard_item(new_item.into_ptr());

                tile_maps_to_add_model_ptr.remove_row_1a(index.row());
            }
        });

        tile_maps_add_selected.released().connect(&tile_maps_add_selected_slot);
        tile_maps_available.double_clicked().connect(&tile_maps_add_selected_slot);

        tile_maps_remove_selected.released().connect(&tile_maps_remove_selected_slot);
        tile_maps_to_add.double_clicked().connect(&tile_maps_remove_selected_slot);

        let tiles_available_ptr = tiles_available.as_ptr();
        let tiles_available_filter_ptr = tiles_available_filter.as_ptr();
        let tiles_available_model_ptr = tiles_available_model.as_ptr();
        let tiles_to_add_ptr = tiles_to_add.as_ptr();
        let tiles_to_add_filter_ptr = tiles_to_add_filter.as_ptr();
        let tiles_to_add_model_ptr = tiles_to_add_model.as_ptr();
        let tiles_add_selected_slot = SlotNoArgs::new(&dialog, move || {
            let selected = tiles_available_ptr.selection_model().selected_indexes();
            let mut indexes = (0..selected.count()).map(|row| tiles_available_filter_ptr.map_to_source(selected.at(row))).collect::<Vec<_>>();
            indexes.sort_by_key(|index| index.row());
            indexes.reverse();

            for index in &indexes {
                let new_item = QStandardItem::from_q_string(&index.data_0a().to_string());
                new_item.set_data_2a(&index.data_1a(20), 20);
                new_item.set_editable(false);
                tiles_to_add_model_ptr.append_row_q_standard_item(new_item.into_ptr());

                tiles_available_model_ptr.remove_row_1a(index.row());
            }
        });

        let tiles_remove_selected_slot = SlotNoArgs::new(&dialog, move || {
            let selected = tiles_to_add_ptr.selection_model().selected_indexes();
            let mut indexes = (0..selected.count()).map(|row| tiles_to_add_filter_ptr.map_to_source(selected.at(row))).collect::<Vec<_>>();
            indexes.sort_by_key(|index| index.row());
            indexes.reverse();

            for index in &indexes {
                let new_item = QStandardItem::from_q_string(&index.data_0a().to_string());
                new_item.set_data_2a(&index.data_1a(20), 20);
                new_item.set_editable(false);
                tiles_available_model_ptr.append_row_q_standard_item(new_item.into_ptr());

                tiles_to_add_model_ptr.remove_row_1a(index.row());
            }
        });

        tiles_add_selected.released().connect(&tiles_add_selected_slot);
        tiles_available.double_clicked().connect(&tiles_add_selected_slot);

        tiles_remove_selected.released().connect(&tiles_remove_selected_slot);
        tiles_to_add.double_clicked().connect(&tiles_remove_selected_slot);

        button_box.button(StandardButton::Ok).released().connect(dialog.slot_accept());

        if dialog.exec() == 1 {
            let tile_maps = (0..tile_maps_to_add.model().row_count_0a())
                .map(|row| PathBuf::from(tile_maps_to_add.model().index_2a(row, 0).data_1a(20).to_string().to_std_string()))
                .collect::<Vec<_>>();

            let tiles = (0..tiles_to_add.model().row_count_0a())
                .map(|row| {
                    let tile = tiles_to_add.model().index_2a(row, 0).data_1a(20).to_string().to_std_string();
                    let tile_subpath = tiles_to_add.model().index_2a(row, 0).data_0a().to_string().to_std_string().replace('\\', "/");
                    let mut tile_subpath = tile_subpath.split('/').collect::<Vec<_>>();
                    tile_subpath.pop();

                    (PathBuf::from(&tile), tile_subpath.join("/"))
                }).collect::<Vec<_>>();

            if !tile_maps.is_empty() || !tiles.is_empty() {
                Ok(Some((tile_maps, tiles)))
            } else {
                Ok(None)
            }
        } else { Ok(None) }
    }

    pub unsafe fn optimizer_dialog(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        global_search_ui: &Rc<GlobalSearchUI>,
        target_pack_key: Option<String>,
    ) -> Result<Option<()>> {

        // Load the UI Template.
        let template_path = if cfg!(debug_assertions) { OPTIMIZER_VIEW_DEBUG } else { OPTIMIZER_VIEW_RELEASE };
        let main_widget = load_template(app_ui.main_window(), template_path)?;
        let dialog = main_widget.static_downcast::<QDialog>();
        dialog.set_window_title(&qtr("optimizer_title"));

        // Create and configure the dialog.
        let instructions_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "instructions_label")?;
        let options_groupbox: QPtr<QGroupBox> = find_widget(&main_widget.static_upcast(), "options_groupbox")?;
        let pack_groupbox: QPtr<QGroupBox> = find_widget(&main_widget.static_upcast(), "pack_groupbox")?;
        let table_groupbox: QPtr<QGroupBox> = find_widget(&main_widget.static_upcast(), "table_groupbox")?;
        let text_groupbox: QPtr<QGroupBox> = find_widget(&main_widget.static_upcast(), "text_groupbox")?;
        let pts_groupbox: QPtr<QGroupBox> = find_widget(&main_widget.static_upcast(), "pts_groupbox")?;

        let pack_remove_itm_files_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "pack_remove_itm_files_checkbox")?;
        let pack_apply_compression_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "pack_apply_compression_checkbox")?;
        let pack_apply_encryption_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "pack_apply_encryption_checkbox")?;
        let pack_remove_duplicated_files_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "pack_remove_duplicated_files_checkbox")?;
        let db_import_datacores_into_twad_key_deletes_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "db_import_datacores_into_twad_key_deletes_checkbox")?;
        let db_optimize_datacored_tables_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "db_optimize_datacored_tables_checkbox")?;
        let table_remove_duplicated_entries_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "table_remove_duplicated_entries_checkbox")?;
        let table_remove_itm_entries_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "table_remove_itm_entries_checkbox")?;
        let table_remove_itnr_entries_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "table_remove_itnr_entries_checkbox")?;
        let table_remove_empty_file_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "table_remove_empty_file_checkbox")?;
        let text_remove_unused_xml_map_folders_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "text_remove_unused_xml_map_folders_checkbox")?;
        let text_remove_unused_xml_prefab_folder_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "text_remove_unused_xml_prefab_folder_checkbox")?;
        let text_remove_agf_files_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "text_remove_agf_files_checkbox")?;
        let text_remove_model_statistics_files_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "text_remove_model_statistics_files_checkbox")?;
        let pts_remove_unused_art_sets_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "pts_remove_unused_art_sets_checkbox")?;
        let pts_remove_unused_variants_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "pts_remove_unused_variants_checkbox")?;
        let pts_remove_empty_masks_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "pts_remove_empty_masks_checkbox")?;
        let pts_remove_empty_file_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "pts_remove_empty_file_checkbox")?;

        let pack_remove_itm_files_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "pack_remove_itm_files_label")?;
        let pack_apply_compression_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "pack_apply_compression_label")?;
        let pack_apply_encryption_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "pack_apply_encryption_label")?;
        let pack_remove_duplicated_files_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "pack_remove_duplicated_files_label")?;
        let db_import_datacores_into_twad_key_deletes_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "db_import_datacores_into_twad_key_deletes_label")?;
        let db_optimize_datacored_tables_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "db_optimize_datacored_tables_label")?;
        let table_remove_duplicated_entries_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "table_remove_duplicated_entries_label")?;
        let table_remove_itm_entries_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "table_remove_itm_entries_label")?;
        let table_remove_itnr_entries_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "table_remove_itnr_entries_label")?;
        let table_remove_empty_file_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "table_remove_empty_file_label")?;
        let text_remove_unused_xml_map_folders_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "text_remove_unused_xml_map_folders_label")?;
        let text_remove_unused_xml_prefab_folder_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "text_remove_unused_xml_prefab_folder_label")?;
        let text_remove_agf_files_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "text_remove_agf_files_label")?;
        let text_remove_model_statistics_files_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "text_remove_model_statistics_files_label")?;
        let pts_remove_unused_art_sets_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "pts_remove_unused_art_sets_label")?;
        let pts_remove_unused_variants_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "pts_remove_unused_variants_label")?;
        let pts_remove_empty_masks_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "pts_remove_empty_masks_label")?;
        let pts_remove_empty_file_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "pts_remove_empty_file_label")?;

        let button_box: QPtr<QDialogButtonBox> = find_widget(&main_widget.static_upcast(), "button_box")?;

        instructions_label.set_text(&qtr("optimizer_instructions_label"));
        options_groupbox.set_title(&qtr("optimizer_options_title"));
        pack_groupbox.set_title(&qtr("optimizer_pack_title"));
        table_groupbox.set_title(&qtr("optimizer_table_title"));
        text_groupbox.set_title(&qtr("optimizer_text_title"));
        pts_groupbox.set_title(&qtr("optimizer_pts_title"));

        pack_remove_itm_files_label.set_text(&qtr("optimizer_pack_remove_itm_files"));
        pack_apply_compression_label.set_text(&qtr("optimizer_pack_apply_compression"));
        pack_apply_encryption_label.set_text(&qtr("optimizer_pack_apply_encryption"));
        pack_remove_duplicated_files_label.set_text(&qtr("optimizer_pack_remove_duplicated_files"));
        db_import_datacores_into_twad_key_deletes_label.set_text(&qtr("optimizer_db_import_datacores_into_twad_key_deletes"));
        db_optimize_datacored_tables_label.set_text(&qtr("optimizer_db_optimize_datacored_tables"));
        table_remove_duplicated_entries_label.set_text(&qtr("optimizer_table_remove_duplicated_entries"));
        table_remove_itm_entries_label.set_text(&qtr("optimizer_table_remove_itm_entries"));
        table_remove_itnr_entries_label.set_text(&qtr("optimizer_table_remove_itnr_entries"));
        table_remove_empty_file_label.set_text(&qtr("optimizer_table_remove_empty_file"));
        text_remove_unused_xml_map_folders_label.set_text(&qtr("optimizer_text_remove_unused_xml_map_folders"));
        text_remove_unused_xml_prefab_folder_label.set_text(&qtr("optimizer_text_remove_unused_xml_prefab_folder"));
        text_remove_agf_files_label.set_text(&qtr("optimizer_text_remove_agf_files"));
        text_remove_model_statistics_files_label.set_text(&qtr("optimizer_text_remove_model_statistics_files"));
        pts_remove_unused_art_sets_label.set_text(&qtr("optimizer_pts_remove_unused_art_sets"));
        pts_remove_unused_variants_label.set_text(&qtr("optimizer_pts_remove_unused_variants"));
        pts_remove_empty_masks_label.set_text(&qtr("optimizer_pts_remove_empty_masks"));
        pts_remove_empty_file_label.set_text(&qtr("optimizer_pts_remove_empty_file"));

        {
            pack_remove_itm_files_checkbox.set_checked(settings_bool(PACK_REMOVE_ITM_FILES));
            pack_apply_compression_checkbox.set_checked(settings_bool(PACK_APPLY_COMPRESSION));
            pack_apply_encryption_checkbox.set_checked(settings_bool(PACK_APPLY_ENCRYPTION));
            pack_remove_duplicated_files_checkbox.set_checked(settings_bool(PACK_REMOVE_DUPLICATED_FILES));
            db_import_datacores_into_twad_key_deletes_checkbox.set_checked(settings_bool(DB_IMPORT_DATACORES_INTO_TWAD_KEY_DELETES));
            db_optimize_datacored_tables_checkbox.set_checked(settings_bool(DB_OPTIMIZE_DATACORED_TABLES));
            table_remove_duplicated_entries_checkbox.set_checked(settings_bool(TABLE_REMOVE_DUPLICATED_ENTRIES));
            table_remove_itm_entries_checkbox.set_checked(settings_bool(TABLE_REMOVE_ITM_ENTRIES));
            table_remove_itnr_entries_checkbox.set_checked(settings_bool(TABLE_REMOVE_ITNR_ENTRIES));
            table_remove_empty_file_checkbox.set_checked(settings_bool(TABLE_REMOVE_EMPTY_FILE));
            text_remove_unused_xml_map_folders_checkbox.set_checked(settings_bool(TEXT_REMOVE_UNUSED_XML_MAP_FOLDERS));
            text_remove_unused_xml_prefab_folder_checkbox.set_checked(settings_bool(TEXT_REMOVE_UNUSED_XML_PREFAB_FOLDER));
            text_remove_agf_files_checkbox.set_checked(settings_bool(TEXT_REMOVE_AGF_FILES));
            text_remove_model_statistics_files_checkbox.set_checked(settings_bool(TEXT_REMOVE_MODEL_STATISTICS_FILES));
            pts_remove_unused_art_sets_checkbox.set_checked(settings_bool(PTS_REMOVE_UNUSED_ART_SETS));
            pts_remove_unused_variants_checkbox.set_checked(settings_bool(PTS_REMOVE_UNUSED_VARIANTS));
            pts_remove_empty_masks_checkbox.set_checked(settings_bool(PTS_REMOVE_EMPTY_MASKS));
            pts_remove_empty_file_checkbox.set_checked(settings_bool(PTS_REMOVE_EMPTY_FILE));
        }

        db_optimize_datacored_tables_checkbox.set_visible(false);
        db_optimize_datacored_tables_label.set_visible(false);

        // Disable the compression checkbox if the active game doesn't support any compression format.
        if GAME_SELECTED.read().unwrap().compression_formats_supported().is_empty() {
            pack_apply_compression_checkbox.set_checked(false);
            pack_apply_compression_checkbox.set_enabled(false);
            pack_apply_compression_label.set_enabled(false);
        }

        // Disable the encryption checkbox if the active game's Packs don't support encryption.
        if !GAME_SELECTED.read().unwrap().pfh_version_by_file_type(PFHFileType::Mod).supports_encryption() {
            pack_apply_encryption_checkbox.set_checked(false);
            pack_apply_encryption_checkbox.set_enabled(false);
            pack_apply_encryption_label.set_enabled(false);
        }

        button_box.button(StandardButton::Ok).released().connect(dialog.slot_accept());

        if dialog.exec() == 1 {
            let _ = settings_set_bool(PACK_REMOVE_ITM_FILES, pack_remove_itm_files_checkbox.is_checked());
            let _ = settings_set_bool(PACK_APPLY_COMPRESSION, pack_apply_compression_checkbox.is_checked());
            let _ = settings_set_bool(PACK_APPLY_ENCRYPTION, pack_apply_encryption_checkbox.is_checked());
            let _ = settings_set_bool(PACK_REMOVE_DUPLICATED_FILES, pack_remove_duplicated_files_checkbox.is_checked());
            let _ = settings_set_bool(DB_IMPORT_DATACORES_INTO_TWAD_KEY_DELETES, db_import_datacores_into_twad_key_deletes_checkbox.is_checked());
            let _ = settings_set_bool(DB_OPTIMIZE_DATACORED_TABLES, db_optimize_datacored_tables_checkbox.is_checked());
            let _ = settings_set_bool(TABLE_REMOVE_DUPLICATED_ENTRIES, table_remove_duplicated_entries_checkbox.is_checked());
            let _ = settings_set_bool(TABLE_REMOVE_ITM_ENTRIES, table_remove_itm_entries_checkbox.is_checked());
            let _ = settings_set_bool(TABLE_REMOVE_ITNR_ENTRIES, table_remove_itnr_entries_checkbox.is_checked());
            let _ = settings_set_bool(TABLE_REMOVE_EMPTY_FILE, table_remove_empty_file_checkbox.is_checked());
            let _ = settings_set_bool(TEXT_REMOVE_UNUSED_XML_MAP_FOLDERS, text_remove_unused_xml_map_folders_checkbox.is_checked());
            let _ = settings_set_bool(TEXT_REMOVE_UNUSED_XML_PREFAB_FOLDER, text_remove_unused_xml_prefab_folder_checkbox.is_checked());
            let _ = settings_set_bool(TEXT_REMOVE_AGF_FILES, text_remove_agf_files_checkbox.is_checked());
            let _ = settings_set_bool(TEXT_REMOVE_MODEL_STATISTICS_FILES, text_remove_model_statistics_files_checkbox.is_checked());
            let _ = settings_set_bool(PTS_REMOVE_UNUSED_ART_SETS, pts_remove_unused_art_sets_checkbox.is_checked());
            let _ = settings_set_bool(PTS_REMOVE_UNUSED_VARIANTS, pts_remove_unused_variants_checkbox.is_checked());
            let _ = settings_set_bool(PTS_REMOVE_EMPTY_MASKS, pts_remove_empty_masks_checkbox.is_checked());
            let _ = settings_set_bool(PTS_REMOVE_EMPTY_FILE, pts_remove_empty_file_checkbox.is_checked());

            AppUI::purge_them_all(app_ui, pack_file_contents_ui, true)?;
            GlobalSearchUI::clear(global_search_ui);

            let pack_key = target_pack_key
                .or_else(|| pack_file_contents_ui.pack_key_from_selection())
                .unwrap_or_default();
            let request = OptimizePack { pack: pack_key.clone(), options: optimizer_option_values(&optimizer_options()) };
            let changed = run_job(&request)?;

            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Delete(file_paths(changed.deleted), true), DataSource::PackFile, &pack_key);
            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Add(file_paths(changed.added)), DataSource::PackFile, &pack_key);
            Ok(Some(()))
        } else {
            let _ = settings_set_bool(PACK_REMOVE_ITM_FILES, pack_remove_itm_files_checkbox.is_checked());
            let _ = settings_set_bool(PACK_APPLY_COMPRESSION, pack_apply_compression_checkbox.is_checked());
            let _ = settings_set_bool(PACK_APPLY_ENCRYPTION, pack_apply_encryption_checkbox.is_checked());
            let _ = settings_set_bool(PACK_REMOVE_DUPLICATED_FILES, pack_remove_duplicated_files_checkbox.is_checked());
            let _ = settings_set_bool(DB_IMPORT_DATACORES_INTO_TWAD_KEY_DELETES, db_import_datacores_into_twad_key_deletes_checkbox.is_checked());
            let _ = settings_set_bool(DB_OPTIMIZE_DATACORED_TABLES, db_optimize_datacored_tables_checkbox.is_checked());
            let _ = settings_set_bool(TABLE_REMOVE_DUPLICATED_ENTRIES, table_remove_duplicated_entries_checkbox.is_checked());
            let _ = settings_set_bool(TABLE_REMOVE_ITM_ENTRIES, table_remove_itm_entries_checkbox.is_checked());
            let _ = settings_set_bool(TABLE_REMOVE_ITNR_ENTRIES, table_remove_itnr_entries_checkbox.is_checked());
            let _ = settings_set_bool(TABLE_REMOVE_EMPTY_FILE, table_remove_empty_file_checkbox.is_checked());
            let _ = settings_set_bool(TEXT_REMOVE_UNUSED_XML_MAP_FOLDERS, text_remove_unused_xml_map_folders_checkbox.is_checked());
            let _ = settings_set_bool(TEXT_REMOVE_UNUSED_XML_PREFAB_FOLDER, text_remove_unused_xml_prefab_folder_checkbox.is_checked());
            let _ = settings_set_bool(TEXT_REMOVE_AGF_FILES, text_remove_agf_files_checkbox.is_checked());
            let _ = settings_set_bool(TEXT_REMOVE_MODEL_STATISTICS_FILES, text_remove_model_statistics_files_checkbox.is_checked());
            let _ = settings_set_bool(PTS_REMOVE_UNUSED_ART_SETS, pts_remove_unused_art_sets_checkbox.is_checked());
            let _ = settings_set_bool(PTS_REMOVE_UNUSED_VARIANTS, pts_remove_unused_variants_checkbox.is_checked());
            let _ = settings_set_bool(PTS_REMOVE_EMPTY_MASKS, pts_remove_empty_masks_checkbox.is_checked());
            let _ = settings_set_bool(PTS_REMOVE_EMPTY_FILE, pts_remove_empty_file_checkbox.is_checked());

            Ok(None)
        }
    }

    /// Update the FileView names, to ensure we have no collisions.
    pub unsafe fn update_views_names(&self) {

        // We also have to check for colliding packedfile names, so we can use their full path instead.
        let mut names = HashMap::new();
        let open_packedfiles = UI_STATE.get_open_packedfiles();

        // Resolve each pack's current display name from the backend, keyed by its (stable) pack key.
        let pack_name_by_key: HashMap<String, String> = open_packs()
            .into_iter()
            .map(|pack| (pack.key, pack.name))
            .collect();

        // Collect distinct pack keys among PackFile-sourced open tabs. When more than one pack
        // contributes a tab the user can't tell tabs apart by filename alone, so we prefix the
        // pack file name (e.g. `pack_a.pack: my_table`) to disambiguate them.
        let mut distinct_packs: std::collections::HashSet<String> = std::collections::HashSet::new();
        for file_view in open_packedfiles.iter() {
            if file_view.data_source() == DataSource::PackFile
                && self.pane_of(file_view.main_widget()).is_some() {
                let pack_key = file_view.pack_key_copy();
                if !pack_key.is_empty() {
                    distinct_packs.insert(pack_key);
                }
            }
        }
        let show_pack_prefix = distinct_packs.len() > 1;

        for file_view in open_packedfiles.iter() {
            let widget = file_view.main_widget();
            if self.pane_of(widget).is_some() {

                // Reserved PackedFiles should have special names.
                let path = file_view.path_read();
                let path_split = path.split('/').collect::<Vec<_>>();
                if *path == RESERVED_NAME_NOTES {
                    names.insert("Notes".to_owned(), 1);
                } else if let Some(name) = path_split.last() {
                    match names.get_mut(*name) {
                        Some(name) => *name += 1,
                        None => { names.insert(name.to_string(), 1); },
                    }
                }
            }
        }

        for file_view in open_packedfiles.iter() {
            let widget = file_view.main_widget();
            let pane = match self.pane_of(widget) {
                Some(pane) => pane,
                None => continue,
            };
            let path = file_view.path_read();
            let path_split = path.split('/').collect::<Vec<_>>();
            let widget_name = if *path == RESERVED_NAME_NOTES {
                "Notes".to_owned()
            } else if let Some(widget_name) = path_split.last() {
                widget_name.to_string()
            } else {
                "".to_owned()
            };

            if let Some(count) = names.get(&widget_name) {
                let mut name = String::new();

                // Prefix PackFile-sourced tabs with their pack file name when multiple packs are open.
                if show_pack_prefix && file_view.data_source() == DataSource::PackFile {
                    let pack_key = file_view.pack_key_copy();
                    if !pack_key.is_empty() {
                        // Prefer the pack's live display name; fall back to its key.
                        let pack_name = pack_name_by_key.get(&pack_key).cloned().unwrap_or(pack_key);
                        name.push_str(&pack_name);
                        name.push_str(": ");
                    }
                }

                match file_view.data_source() {
                    DataSource::PackFile => {},
                    DataSource::ParentFiles => name.push_str("Parent"),
                    DataSource::GameFiles => name.push_str("Game"),
                    DataSource::AssKitFiles => name.push_str("AssKit"),
                    DataSource::ExternalFile => name.push_str("External"),
                }

                if matches!(file_view.data_source(),
                    DataSource::ParentFiles | DataSource::GameFiles | DataSource::AssKitFiles | DataSource::ExternalFile)
                {
                    if file_view.is_read_only() {
                        name.push_str("-RO:");
                    } else  {
                        name.push(':');
                    }
                }

                if count > &1 {
                    name.push_str(&path);
                } else {
                    name.push_str(&widget_name.to_owned());
                };

                if file_view.is_preview() {
                    name.push_str(" (Preview)");
                }

                let tab_widget = self.tab_widget(pane);
                let index = tab_widget.index_of(widget);
                tab_widget.set_tab_text(index, &QString::from_std_str(&name));
            }
        }
    }

    /// This function hides all the provided packedfile views.
    pub unsafe fn file_view_hide(
        app_ui: &Rc<AppUI>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        indexes: &[(Pane, i32)]
    ) {

        let mut indexes_primary = indexes.iter().filter(|(pane, _)| *pane == Pane::Primary).map(|(_, index)| *index).collect::<Vec<i32>>();
        let mut indexes_secondary = indexes.iter().filter(|(pane, _)| *pane == Pane::Secondary).map(|(_, index)| *index).collect::<Vec<i32>>();
        for indexes in [&mut indexes_primary, &mut indexes_secondary] {
            indexes.sort_unstable();
            indexes.dedup();
            indexes.reverse();
        }

        // PackFile and Decoder Views must be deleted on close, so get them apart if we find one.
        let mut purge_on_delete = vec![];

        for file_view in UI_STATE.get_open_packedfiles().iter() {
            let widget = file_view.main_widget();
            let is_targeted = match app_ui.pane_of(widget) {
                Some(Pane::Primary) => indexes_primary.contains(&app_ui.tab_bar_packed_file.index_of(widget)),
                Some(Pane::Secondary) => indexes_secondary.contains(&app_ui.tab_bar_packed_file_2.index_of(widget)),
                None => false,
            };

            if is_targeted {
                let path = file_view.path_read();
                if !path.is_empty() {
                    if path.starts_with(RESERVED_NAME_EXTRA_PACKFILE) {
                        purge_on_delete.push((path.to_owned(), file_view.pack_key_copy()));

                        // Close the temporary source Pack so we don't leak it.
                        if let ViewType::Internal(View::PackFile(view)) = file_view.view_type() {
                            let _ = call_api(&ClosePack { pack: view.pack_key().to_owned() });
                        }
                    }
                    else if path.ends_with(DECODER_EXTENSION) {
                        purge_on_delete.push((path.to_owned(), file_view.pack_key_copy()));
                    }
                }
            }
        }

        indexes_primary.iter().for_each(|x| app_ui.tab_bar_packed_file.remove_tab(*x));
        indexes_secondary.iter().for_each(|x| app_ui.tab_bar_packed_file_2.remove_tab(*x));

        // This is for cleaning up open PackFiles.
        purge_on_delete.iter().for_each(|(path, pack_key)| { let _ = Self::purge_that_one_specifically(app_ui, pack_file_contents_ui, path, DataSource::ExternalFile, pack_key, false); });

        // And this is for cleaning decoders.
        purge_on_delete.iter().for_each(|(path, pack_key)| { let _ = Self::purge_that_one_specifically(app_ui, pack_file_contents_ui, path, DataSource::PackFile, pack_key, false); });

        // Update the background icon.
        GameSelectedIcons::set_game_selected_icon(app_ui);
    }

    /// Function to change the game selected, changing schemas, dependencies, and all related stuff as needed.
    /// This function rebuilds the parent packs in the dependencies UI.
    ///
    /// It's shared between `open_packfile` (to reload parents when a new pack is opened)
    /// and `change_game_selected` (to reload parents when the game didn't change but dependencies need rebuilding).
    pub unsafe fn rebuild_parent_packs(
        app_ui: &Rc<Self>,
        _pack_file_contents_ui: &Rc<PackFileContentsUI>,
        dependencies_ui: &Rc<DependenciesUI>,
    ) {
        match run_job(&RebuildDependencies { only_parent_packs: true, hard_dependencies_only: None }).and_then(|_| call_api_async(&GetDependenciesInfo {})) {
            Ok(dep_info) => {
                let mut parent_build_data = BuildData::new();
                parent_build_data.data = Some((ContainerInfo::default(), dep_info.parent_packed_files().to_vec()));
                dependencies_ui.dependencies_tree_view().update_treeview(true, TreeViewOperation::Build(parent_build_data), DataSource::ParentFiles, "");
            }
            Err(error) => show_dialog(&app_ui.main_window, error, false),
        }
    }

    pub unsafe fn change_game_selected(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        dependencies_ui: &Rc<DependenciesUI>,
        rebuild_dependencies: bool,
        force_full_dependency_reload: bool
    ) {

        // Get the new `Game Selected` and clean his name up, so it ends up like "x_y".
        let mut new_game_selected = app_ui.game_selected_group.checked_action().text().to_std_string();
        if let Some(index) = new_game_selected.find('&') { new_game_selected.remove(index); }
        let new_game_selected = new_game_selected.replace(' ', "_").to_lowercase();
        let mut game_changed = false;
        let mut dep_info = None;

        // Due to how the backend is optimized, we need to back our files before triggering the proper game change.
        let _ = AppUI::purge_them_all(app_ui, pack_file_contents_ui, true);

        // If the game changed or we're initializing the program, change the game selected.
        if new_game_selected != GAME_SELECTED.read().unwrap().key() || !FIRST_GAME_CHANGE_DONE.load(Ordering::SeqCst) {

            // Disable the main window if it's not yet disabled so we can avoid certain issues.
            app_ui.toggle_main_window(false);

            // Set the new `Game Selected` in the backend, and get the dependencies if they were rebuilt.
            let request = SetGame { game: new_game_selected.to_owned(), rebuild_dependencies };
            match run_job(&request) {
                Ok(_) => if rebuild_dependencies {
                    match call_api_async(&GetDependenciesInfo {}) {
                        Ok(info) => dep_info = Some(info),
                        Err(error) => show_dialog(&app_ui.main_window, error, false),
                    }
                },
                Err(error) => show_dialog(&app_ui.main_window, error, false),
            }

            *GAME_SELECTED.write().unwrap() = SUPPORTED_GAMES.game(&new_game_selected).unwrap();

            // Mark all open packs as modified after a game change.
            if pack_file_contents_ui.packfile_contents_tree_model().row_count_0a() > 0 {
                let tree_model = pack_file_contents_ui.packfile_contents_tree_model();
                for row in 0..tree_model.row_count_0a() {
                    let root = tree_model.item_1a(row);
                    let variant = root.data_1a(rpfm_ui_common::ITEM_PACK_KEY);
                    let key = if variant.is_valid() && !variant.is_null() { variant.to_string().to_std_string() } else { String::new() };
                    pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::MarkAlwaysModified(vec![ContainerPath::Folder(String::new())]), DataSource::PackFile, &key);
                }
                UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
            }

            // Change the GameSelected Icon.
            GameSelectedIcons::set_game_selected_icon(app_ui);

            // Set this at the end, because the backend need to check if it's our first initialization or not first.
            FIRST_GAME_CHANGE_DONE.store(true, Ordering::SeqCst);
            game_changed = true;
        }

        // Reenable the main window once everything is reloaded, regardless of if we disabled it here or not.
        if game_changed {
            app_ui.toggle_main_window(true);
        }

        // Rebuild dependencies if requested.
        if rebuild_dependencies {

            // If the game changed, the SetGameSelected command already returned dep_info with everything.
            // Use it to update parent, game, and asskit tree views.
            if let Some(dep_info) = dep_info {

                if force_full_dependency_reload {
                    app_ui.toggle_main_window(false);
                }

                let mut parent_build_data = BuildData::new();
                parent_build_data.data = Some((ContainerInfo::default(), dep_info.parent_packed_files().to_vec()));
                dependencies_ui.dependencies_tree_view().update_treeview(true, TreeViewOperation::Build(parent_build_data), DataSource::ParentFiles, "");

                // Game and asskit data only change on game change, so we don't need to rebuild them if the game didn't change.
                if game_changed || force_full_dependency_reload {

                    // NOTE: We're MOVING, not copying nor referencing the RFileInfo. This info is big and moving it makes it faster.
                    let mut game_build_data = BuildData::new();
                    game_build_data.data = Some((ContainerInfo::default(), dep_info.vanilla_packed_files));

                    let mut asskit_build_data = BuildData::new();
                    asskit_build_data.data = Some((ContainerInfo::default(), dep_info.asskit_tables));
                    dependencies_ui.dependencies_tree_view().update_treeview(true, TreeViewOperation::Build(game_build_data), DataSource::GameFiles, "");
                    dependencies_ui.dependencies_tree_view().update_treeview(true, TreeViewOperation::Build(asskit_build_data), DataSource::AssKitFiles, "");
                }

                if force_full_dependency_reload {
                    app_ui.toggle_main_window(true);
                }
            }

            // If the game didn't change, just rebuild parent packs using the shared function.
            else {
                Self::rebuild_parent_packs(app_ui, pack_file_contents_ui, dependencies_ui);
            }
        }

        // Disable the pack-related actions and, if we have a pack open, re-enable them.
        AppUI::enable_packfile_actions(app_ui, false);
        if pack_file_contents_ui.packfile_contents_tree_model().row_count_0a() != 0 {
            AppUI::enable_packfile_actions(app_ui, true);
        }

        // If we have the setting enabled, ask the backend to generate the missing definition list.
        if settings_bool(CHECK_FOR_MISSING_TABLE_DEFINITIONS) {
            let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
            match call_api(&GetMissingDefinitions { pack: pack_key }) {
                Ok(missing) => {
                    let list = missing.paths.iter().enumerate().map(|(index, path)| format!("{}, {path:?}\n", index + 1)).collect::<String>();
                    if let Err(error) = std::fs::write(PROGRAM_PATH.join("missing_table_definitions.txt"), list) {
                        warn!("Failed to write the list of missing table definitions: {error}");
                    }
                }
                Err(error) => warn!("Failed to get the missing table definitions: {error}"),
            }
        }
    }

    /// This function creates a new PackFile and setups the UI for it.
    pub unsafe fn new_packfile(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        global_search_ui: &Rc<GlobalSearchUI>,
        dependencies_ui: &Rc<DependenciesUI>
    ) {

        // Tell the Background Thread to create a new PackFile and get the pack key.
        let pack_key = match call_api_async(&NewPack { name: None }) {
            Ok(pack) => pack.key,
            Err(error) => return show_dialog(&app_ui.main_window, error, false),
        };

        // Disable the main window, so the user can't interrupt the process or interfere with it.
        let window_was_disabled = app_ui.main_window.is_enabled();
        if !window_was_disabled {
            app_ui.toggle_main_window(false);
        }

        // Update the TreeView, adding the new pack without closing existing ones.
        let mut build_data = BuildData::new();
        build_data.editable = true;
        build_data.pack_key = Some(pack_key.clone());
        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::AddPack(build_data), DataSource::PackFile, &pack_key);
        global_search_ui.update_pack_sources(pack_file_contents_ui);

        // Enable the actions available for the PackFile from the `MenuBar`.
        AppUI::enable_packfile_actions(app_ui, true);

        UI_STATE.set_is_modified(false, app_ui, pack_file_contents_ui);

        // Force a dependency rebuild.
        match run_job(&RebuildDependencies { only_parent_packs: true, hard_dependencies_only: None }).and_then(|_| call_api_async(&GetDependenciesInfo {})) {
            Ok(response) => {
                let mut parent_build_data = BuildData::new();
                parent_build_data.data = Some((ContainerInfo::default(), response.parent_packed_files().to_vec()));
                dependencies_ui.dependencies_tree_view().update_treeview(true, TreeViewOperation::Build(parent_build_data), DataSource::ParentFiles, "");
            }
            Err(error) => show_dialog(&app_ui.main_window, error, false),
        }

        // Re-enable the Main Window.
        if !window_was_disabled {
            app_ui.toggle_main_window(true);
        }
    }

    /// This function is used to perform MyḾod imports.
    pub unsafe fn import_mymod(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        pack_key: &str,
    ) {
        app_ui.toggle_main_window(false);

        let mode = pack_operational_mode(pack_key);

        match mode {

            // If we have a "MyMod" selected...
            OperationalMode::MyMod(ref game_folder_name, ref mod_name) => {
                let mymods_base_path = settings_path_buf("mymods_base_path");
                if mymods_base_path.is_dir() {

                    // We get the assets folder of our mod (without .pack extension). This mess removes the .pack.
                    let mut mod_name = mod_name.to_owned();
                    mod_name.pop();
                    mod_name.pop();
                    mod_name.pop();
                    mod_name.pop();
                    mod_name.pop();

                    let mut assets_folder = mymods_base_path;
                    assets_folder.push(game_folder_name);
                    assets_folder.push(&mod_name);

                    // Get the Paths of the files inside the folders we want to add.
                    let paths: Vec<PathBuf> = match files_from_subdir(&assets_folder, true) {
                        Ok(paths) => paths,
                        Err(error) => {
                            app_ui.toggle_main_window(true);
                            return show_dialog(&app_ui.main_window, error, false);
                        }
                    };

                    // Check if the files are in the Assets Folder. All are in the same folder, so we can just check the first one.
                    let mut paths_packedfile: Vec<ContainerPath> = vec![];
                    for path in &paths {
                        let filtered_path = path.strip_prefix(&assets_folder).unwrap();
                        paths_packedfile.push(ContainerPath::File(filtered_path.to_string_lossy().to_string()));
                    }

                    let settings = call_api(&GetPackSettings { pack: pack_key.to_string() }).unwrap_or_default();

                    let files_to_ignore = settings.text.get("import_files_to_ignore").map(|files_to_ignore| {
                        if files_to_ignore.is_empty() { vec![] } else {
                            files_to_ignore.split('\n')
                                .filter(|x| !x.is_empty())
                                .map(|x| assets_folder.to_path_buf().join(x))
                                .collect::<Vec<PathBuf>>()
                        }
                    });

                    PackFileContentsUI::add_files(app_ui, pack_file_contents_ui, &paths, &paths_packedfile, files_to_ignore, Some(pack_key));
                }

                // If there is no MyMod path configured, report it.
                else { show_dialog(&app_ui.main_window, "MyMod path not configured. Go to <i>'PackFile/Settings'</i> and configure it.", false) }
            }
            OperationalMode::Normal => show_dialog(&app_ui.main_window, "This action is only available for MyMods.", false),
        }

        app_ui.toggle_main_window(true);
    }

    /// This function is used to perform MyḾod exports.
    pub unsafe fn export_mymod(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
        paths_to_extract: Option<Vec<ContainerPath>>,
        target_pack_key: Option<&str>,
    ) {
        PackFileContentsUI::extract_packed_files(app_ui, pack_file_contents_ui, paths_to_extract, true, target_pack_key)
    }

    /// This function runs MyMod imports for every open MyMod pack.
    pub unsafe fn import_all_mymod(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
    ) {
        let mymod_keys = AppUI::open_mymod_pack_keys(pack_file_contents_ui);
        if mymod_keys.is_empty() {
            return show_dialog(&app_ui.main_window, "There are no open MyMod packs to import.", false);
        }

        for pack_key in &mymod_keys {
            AppUI::import_mymod(app_ui, pack_file_contents_ui, pack_key);
        }
    }

    /// This function runs MyMod exports for every open MyMod pack.
    pub unsafe fn export_all_mymod(
        app_ui: &Rc<Self>,
        pack_file_contents_ui: &Rc<PackFileContentsUI>,
    ) {
        let mymod_keys = AppUI::open_mymod_pack_keys(pack_file_contents_ui);
        if mymod_keys.is_empty() {
            return show_dialog(&app_ui.main_window, "There are no open MyMod packs to export.", false);
        }

        for pack_key in &mymod_keys {
            AppUI::export_mymod(app_ui, pack_file_contents_ui, Some(vec![ContainerPath::Folder("".to_owned())]), Some(pack_key));
        }
    }

    /// Collect the pack keys of every open pack that is in MyMod operational mode.
    pub unsafe fn open_mymod_pack_keys(pack_file_contents_ui: &Rc<PackFileContentsUI>) -> Vec<String> {
        let model = pack_file_contents_ui.packfile_contents_tree_model();
        let mut keys = Vec::new();
        for row in 0..model.row_count_0a() {
            let item = model.item_1a(row);
            let root_type = item.data_1a(rpfm_ui_common::ROOT_NODE_TYPE).to_int_0a();
            if root_type != rpfm_ui_common::ROOT_NODE_TYPE_EDITABLE_PACKFILE && root_type != rpfm_ui_common::ROOT_NODE_TYPE_MYMOD_PACKFILE {
                continue;
            }

            let variant = item.data_1a(rpfm_ui_common::ITEM_PACK_KEY);
            if !variant.is_valid() || variant.is_null() {
                continue;
            }

            let key = variant.to_string().to_std_string();
            if key.is_empty() {
                continue;
            }

            let mode = pack_operational_mode(&key);
            if matches!(mode, OperationalMode::MyMod(..)) {
                keys.push(key);
            }
        }

        keys
    }

    /// This function is used to build a snowman.
    pub unsafe fn build_starpos(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>) -> Result<()> {
        let template_path = if cfg!(debug_assertions) { BUILD_STARPOS_VIEW_DEBUG } else { BUILD_STARPOS_VIEW_RELEASE };
        let main_widget = load_template(app_ui.main_window(), template_path)?;
        let dialog = main_widget.static_downcast::<QDialog>();
        dialog.set_minimum_height(800);

        // Create and configure the dialog.
        let instructions_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "instructions_label")?;
        let campaign_id_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "campaign_id_label")?;
        let campaign_id_combobox: QPtr<QComboBox> = find_widget(&main_widget.static_upcast(), "campaign_id_combobox")?;
        let process_hlp_spd_data_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "process_hlp_spd_data_label")?;
        let process_hlp_spd_data_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "process_hlp_spd_data_checkbox")?;
        let generate_starpos_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "generate_starpos_label")?;
        let generate_starpos_checkbox: QPtr<QCheckBox> = find_widget(&main_widget.static_upcast(), "generate_starpos_checkbox")?;
        let button_box: QPtr<QDialogButtonBox> = find_widget(&main_widget.static_upcast(), "button_box")?;
        let build_starpos_button = button_box.add_button_q_string_button_role(&qtr("build_starpos"), ButtonRole::ActionRole);
        let games_closed_button = button_box.add_button_q_string_button_role(&qtr("games_closed"), ButtonRole::YesRole);
        let campaign_id_model: QBox<QStandardItemModel> = QStandardItemModel::new_1a(&campaign_id_combobox);
        campaign_id_combobox.set_model(&campaign_id_model);
        games_closed_button.set_enabled(false);

        dialog.set_window_title(&qtr("build_starpos"));
        instructions_label.set_text(&qtr("build_starpos_instructions"));
        campaign_id_label.set_text(&qtr("campaign_id"));
        generate_starpos_label.set_text(&qtr("generate_starpos"));

        // SPD files are only available since Warhammer 1.
        let game = GAME_SELECTED.read().unwrap();
        if *game.raw_db_version() >= 2 &&
            game.key() != KEY_THRONES_OF_BRITANNIA &&
            game.key() != KEY_ATTILA &&
            game.key() != KEY_ROME_2 {
            process_hlp_spd_data_label.set_text(&qtr("process_hlp_spd_data"));
        } else {
            process_hlp_spd_data_label.set_text(&qtr("process_hlp_data"));
        }

        // HLP files seem to be available only since Rome 2.
        if *game.raw_db_version() < 2 {
            process_hlp_spd_data_checkbox.set_enabled(false);
        }

        let can_generate = STARTPOS_GENERATOR_GAMES.contains(&game.key());
        generate_starpos_label.set_visible(can_generate);
        generate_starpos_checkbox.set_visible(can_generate);

        let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();

        let campaigns = call_api_async(&GetStartposCampaigns { pack: pack_key.clone() })?;
        if campaigns.campaigns.is_empty() {
            return Err(anyhow!("Campaigns table either not found or found without campaign entries. Fix it, then try again."));
        }

        for campaign in &campaigns.campaigns {
            campaign_id_combobox.add_item_q_string(&QString::from_std_str(campaign));
        }

        // Restore the last selected campaign.
        if let Some(last_campaign) = campaigns.last_used {
            let index = campaign_id_combobox.find_text_1a(&QString::from_std_str(last_campaign));
            if index >= 0 {
                campaign_id_combobox.set_current_index(index);
            }
        }

        // Actions
        let dialog_ptr = dialog.as_ptr();
        let build_starpos_button_ptr = build_starpos_button.as_ptr();
        let games_closed_button_ptr = games_closed_button.as_ptr();
        let campaign_id_combobox_ptr = campaign_id_combobox.as_ptr();
        let process_hlp_spd_data_checkbox_ptr = process_hlp_spd_data_checkbox.as_ptr();
        let generate_starpos_checkbox_ptr = generate_starpos_checkbox.as_ptr();
        let pack_key_for_closure = pack_key.clone();
        let start_build_process = SlotNoArgs::new(&dialog, move || {

            // Generating doesn't need the game, so it runs once the dialog is closed.
            if generate_starpos_checkbox_ptr.is_checked() {
                dialog_ptr.done(STARTPOS_GENERATE);
                return;
            }

            build_starpos_button_ptr.set_enabled(false);
            let campaign = campaign_id_combobox_ptr.current_text().to_std_string();
            match startpos_tables_are_valid(dialog_ptr.static_upcast(), &pack_key_for_closure, &campaign) {
                Ok(true) => {},
                Ok(false) => {
                    build_starpos_button_ptr.set_enabled(true);
                    return;
                },
                Err(error) => {
                    build_starpos_button_ptr.set_enabled(true);
                    show_dialog(dialog_ptr, error, false);
                    return;
                }
            }

            let request = StartStartpos {
                pack: pack_key_for_closure.clone(),
                campaign: campaign_id_combobox_ptr.current_text().to_std_string(),
                process_hlp_spd_data: process_hlp_spd_data_checkbox_ptr.is_checked(),
            };

            match call_api_async(&request) {
                Ok(_) => games_closed_button_ptr.set_enabled(true),
                Err(error) => {
                    build_starpos_button_ptr.set_enabled(true);
                    show_dialog(dialog_ptr, error, false);
                }
            }
        });

        // The HLP and SPD data are only built by the game.
        let toggle_generate = SlotOfBool::new(&dialog, move |generate| process_hlp_spd_data_checkbox_ptr.set_enabled(!generate));

        build_starpos_button.released().connect(&start_build_process);
        generate_starpos_checkbox.toggled().connect(&toggle_generate);
        games_closed_button.released().connect(dialog_ptr.slot_accept());

        let result = dialog.exec();
        if result == STARTPOS_GENERATE {
            let request = GenerateStartpos { pack: pack_key.clone(), campaign: campaign_id_combobox.current_text().to_std_string() };
            if !startpos_tables_are_valid(app_ui.main_window().static_upcast::<QWidget>().as_ptr(), &request.pack, &request.campaign)? {
                return Ok(());
            }

            // A range of 0 to 0 shows a busy bar, as the server doesn't report how far along it is. A null cancel text hides the cancel button.
            let wait_dialog = QProgressDialog::new_5a(&qtr("generate_starpos_in_progress_message"), &QString::new(), 0, 0, app_ui.main_window());
            wait_dialog.set_window_title(&qtr("rpfm_title"));
            wait_dialog.set_window_modality(WindowModality::WindowModal);
            wait_dialog.set_minimum_duration(0);
            wait_dialog.show();

            let result = run_job(&request);
            wait_dialog.close();
            let added = result?.edited;
            pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Add(file_paths(added)), DataSource::PackFile, &pack_key);
            UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
            Ok(())
        }

        // Once the game has been closed, we need to cleanup the userscript file, then add the starpos to the open pack.
        else if result == 1 {
            let added = call_api_async(&FinishStartpos { cancel: false })?.edited;
            if !added.is_empty() {
                pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Add(file_paths(added)), DataSource::PackFile, &pack_key);
                UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
            }

            Ok(())
        } else if games_closed_button.is_enabled() {

            // If the user did not properly followed the procedure, do a post-cleanup pass anyway to avoid the idiot's stupidity causing problems.
            call_api_async(&FinishStartpos { cancel: true })?;
            Ok(())
        } else {
            Ok(())
        }
    }

    /// Extracts the startpos tables and victory objectives of a campaign from its startpos in the selected pack, and
    /// adds them to the pack.
    pub unsafe fn extract_startpos_tables(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>, campaign: &str) -> Result<()> {
        AppUI::purge_the_local_ones(app_ui, pack_file_contents_ui, true)?;
        let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();

        // A range of 0 to 0 shows a busy bar, as the server doesn't report how far along it is. A null cancel text hides the cancel button.
        let wait_dialog = QProgressDialog::new_5a(&qtr("extract_startpos_in_progress_message"), &QString::new(), 0, 0, app_ui.main_window());
        wait_dialog.set_window_title(&qtr("rpfm_title"));
        wait_dialog.set_window_modality(WindowModality::WindowModal);
        wait_dialog.set_minimum_duration(0);
        wait_dialog.show();

        let result = run_job(&ExtractStartposTables { pack: pack_key.clone(), campaign: campaign.to_owned() });
        wait_dialog.close();
        let added = file_paths(result?.edited);
        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Add(added.to_vec()), DataSource::PackFile, &pack_key);
        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::MarkAlwaysModified(added), DataSource::PackFile, &pack_key);
        UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
        Ok(())
    }

    /// Removes the rows of the selected pack's startpos tables that don't belong to a campaign, after asking.
    pub unsafe fn keep_startpos_campaign(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>, campaign: &str) -> Result<()> {
        if !AppUI::are_you_sure_edition(app_ui, "are_you_sure_keep_startpos_campaign") {
            return Ok(());
        }
        AppUI::purge_the_local_ones(app_ui, pack_file_contents_ui, true)?;

        let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
        let changed = call_api_async(&KeepStartposCampaign { pack: pack_key.clone(), campaign: campaign.to_owned() })?;
        let (edited, deleted) = (file_paths(changed.added), file_paths(changed.deleted));
        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Modify(edited), DataSource::PackFile, &pack_key);
        pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Delete(deleted, true), DataSource::PackFile, &pack_key);
        UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
        Ok(())
    }

    /// This function is used to mass-update anim ids after an update.
    pub unsafe fn update_anim_ids(app_ui: &Rc<Self>, pack_file_contents_ui: &Rc<PackFileContentsUI>) -> Result<()> {

        // We need to close all anim files before doing this, or their view may get skew. It should really be only the AnimFragment files, but I'm too lazy right now to do it.
        let _ = AppUI::purge_the_local_ones(app_ui, pack_file_contents_ui, false);

        let template_path = if cfg!(debug_assertions) { UPDATE_ANIM_IDS_VIEW_DEBUG } else { UPDATE_ANIM_IDS_VIEW_RELEASE };
        let main_widget = load_template(app_ui.main_window(), template_path)?;
        let dialog = main_widget.static_downcast::<QDialog>();

        // Create and configure the dialog.
        let instructions_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "instructions_label")?;
        let starting_id_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "starting_id_label")?;
        let offset_label: QPtr<QLabel> = find_widget(&main_widget.static_upcast(), "offset_label")?;
        let instructions_groubox: QPtr<QGroupBox> = find_widget(&main_widget.static_upcast(), "instructions_groubox")?;
        let starting_id_spinbox: QPtr<QSpinBox> = find_widget(&main_widget.static_upcast(), "starting_id_spinbox")?;
        let offset_spinbox: QPtr<QSpinBox> = find_widget(&main_widget.static_upcast(), "offset_spinbox")?;
        let button_box: QPtr<QDialogButtonBox> = find_widget(&main_widget.static_upcast(), "button_box")?;

        dialog.set_window_title(&qtr("update_anim_ids"));
        instructions_groubox.set_title(&qtr("instructions"));
        instructions_label.set_word_wrap(true);
        instructions_label.set_text(&qtr("update_anim_ids_instructions"));
        starting_id_label.set_text(&qtr("starting_id"));
        offset_label.set_text(&qtr("offset"));

        button_box.button(StandardButton::Ok).released().connect(dialog.slot_accept());

        if dialog.exec() == 1 {
            let starting_id = starting_id_spinbox.value();
            let offset = offset_spinbox.value();
            let pack_key = pack_file_contents_ui.pack_key_from_selection_or_first().unwrap_or_default();
            let paths = file_paths(call_api_async(&UpdateAnimIds { pack: pack_key.clone(), starting_id, id_offset: offset })?.edited);
            if !paths.is_empty() {
                pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::Modify(paths.clone()), DataSource::PackFile, &pack_key);
                pack_file_contents_ui.packfile_contents_tree_view().update_treeview(true, TreeViewOperation::MarkAlwaysModified(paths), DataSource::PackFile, &pack_key);
                UI_STATE.set_is_modified(true, app_ui, pack_file_contents_ui);
            }

            Ok(())
        } else {
            Ok(())
        }
    }

    /// Inserts a path at the front of the recent file list, deduplicating and capping it at 10 entries.
    pub fn add_path_to_recent_files(path_str: &str) {
        let mut paths = settings_vec_string(RECENT_FILE_LIST);
        if let Some(pos) = paths.iter().position(|x| x == path_str) {
            paths.remove(pos);
        }
        paths.insert(0, path_str.to_owned());
        while paths.len() > 10 {
            paths.pop();
        }
        let _ = settings_set_vec_string(RECENT_FILE_LIST, &paths);
    }
}

/// Checks the tables a campaign's startpos is built from, with a busy dialog meanwhile, and reports what's wrong.
///
/// # Returns
///
/// If the build can go on: the tables have no errors, and the user accepts their warnings, if any.
unsafe fn startpos_tables_are_valid(parent: Ptr<QWidget>, pack: &str, campaign: &str) -> Result<bool> {

    // A range of 0 to 0 shows a busy bar, as the server doesn't report how far along it is. A null cancel text hides the cancel button.
    let wait_dialog = QProgressDialog::new_5a(&qtr("startpos_validation_in_progress_message"), &QString::new(), 0, 0, parent);
    wait_dialog.set_window_title(&qtr("rpfm_title"));
    wait_dialog.set_window_modality(WindowModality::WindowModal);
    wait_dialog.set_minimum_duration(0);
    wait_dialog.show();
    let result = run_job(&ValidateStartpos { pack: pack.to_owned(), campaign: campaign.to_owned() });
    wait_dialog.close();

    let issues = result?.issues;
    let list = |level: DiagnosticLevel| {
        let lines = issues.iter().filter(|issue| issue.level == level).map(startpos_issue_line).collect::<Vec<_>>();
        let hidden = lines.len().saturating_sub(MAX_LISTED_STARTPOS_ISSUES);
        let mut text = lines.into_iter().take(MAX_LISTED_STARTPOS_ISSUES).collect::<Vec<_>>().join("\n");
        if hidden > 0 {
            text.push_str(&format!("\n... and {hidden} more."));
        }
        text
    };

    let errors = list(DiagnosticLevel::Error);
    if !errors.is_empty() {
        show_dialog(parent, format!("{}\n\n{errors}", tr("startpos_validation_errors")), false);
        return Ok(false);
    }

    let warnings = list(DiagnosticLevel::Warning);
    if warnings.is_empty() {
        return Ok(true);
    }

    // Yes is 3, No is 4.
    let question = QMessageBox::from_2_q_string_icon3_int_q_widget(&qtr("rpfm_title"), &qtr("startpos_validation_warnings"), q_message_box::Icon::Warning, 65536, 16384, 1, parent);
    question.set_detailed_text(&QString::from_std_str(warnings));
    Ok(question.exec() == 3)
}

/// Returns a line describing a problem in the startpos tables.
fn startpos_issue_line(issue: &StartposIssue) -> String {
    match &issue.column {
        Some(column) => format!("{}, row {}, column {column}: {}", issue.table, issue.row, issue.message),
        None => format!("{}, row {}: {}", issue.table, issue.row, issue.message),
    }
}
