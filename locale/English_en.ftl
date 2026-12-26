### Localization for RPFM-UI - English

## These two need to be changed for special builds, so they go first.

title_only_for_the_brave_old = Only For The Brave
message_only_for_the_brave_old = <p>This version has been marked as "Only For The Brave". This means its a beta version containing certain highly unstable/untested features that may cause issues for people using it. But… you can check features before anyone else.</p>

    <p>If you don't want the risk, please change the update channel back to stable and check for updates. That should revert your RPFM installation back to the latest stable version. Also, you'll need to go to Preferences and clear the dependencies and schemas folders.</p>

    <p>So, in "Only For The Brave" versions, it's highly recommended that you make backups of your mods before using RPFM with them. Below are the list of unstable features of this version:</p>
    <ul>
        <li>Backend Rewrite: the whole backend has been rewritten/restructured, making it faster, more maintainable, and removing a lot of hurdles caused by legacy code.</li>
        <li>CLI Rewrite: the cli has been rewritten from scratch to ensure it actually works, unlike the old one.</li>
        <li>UI cleanup: While getting the UI working with the new backend, a lot of UI code has been cleanup/optimized, resulting in general faster operations all over the place, specially when opening the program, opening packs, and changing the game selected.</li>
    </ul>
    <p>Currently in this beta, you need to be aware that some parts of the UI have not been yet updated for the new backend and do not work/crash the program. Known broken stuff is:</p>
    <ul>
        <li>Tables/Rename References: works only for DB entries, not for Loc entries.</li>
        <li>Remember to clear up and update your schemas and regenerate the dependencies cache.</li>
    </ul>
    <p>Everything else should work... in theory.</p>

title_only_for_the_brave = Important Info
message_only_for_the_brave = <p>If you're coming from a 3.X version of RPFM, there are some things you must be wary about:</p>
    <ul>
        <li>"No Packs Provided" error on start: delete rpfm.exe, and use rpfm_ui.exe instead.</li>
        <li>Tables wont open/wont appear on searches: Go to Pack/Settings, hit Clear Scheam Folder, and then go to About/Check Schema Updates and update them. Restart RPFM after that.</li>
        <li>"Load All CA Packs" is not clickable: That's because you have the dependencies cache generated, which already loads all ca packs to the dependencies panel. Makes no sense to use load all CA packs when you already have them loaded.</li>
        <li>Settings are gone! 4.0 uses a different setting system. You'll to configure it again.</li>
        <li>Mass-export has been merged into the add/extract functions. If you want to mass-import/export tables, just add/extract them and they will be converted on the fly to/from tsv.</li>
    </ul>

## General Localization

gen_loc_accept = Accept
gen_loc_create = Create
gen_loc_packedfile = File
gen_loc_packfile = Pack
gen_loc_packfile_contents = Pack Contents

gen_loc_column = Column
gen_loc_row = Row
gen_loc_match = Match
gen_loc_length = Length

trololol = queek_headtaker_yes_yes

## mod.rs localization

## Menu Bar

menu_bar_packfile = PackFile
menu_bar_view = View
menu_bar_mymod = MyMod
menu_bar_game_selected = Game Selected
menu_bar_special_stuff = Special Stuff
menu_bar_templates = Templates
menu_bar_about = About
menu_bar_debug = Debug

## PackFile Menu

new_packfile = New Pack
open_packs = Open Packs
open_and_merge_packs = Open and Merge Packs
close_pack_menu = Close Pack...
save_pack_menu = Save Pack...
save_pack_as_menu = Save Pack As...
save_pack_for_release = Save Pack For Release...
save_all = Save All Packs
select_session = Select Session
context_menu_save_pack = Save Pack
context_menu_save_pack_as = Save Pack As…
context_menu_close_pack = Close Pack
packfile_install = Install
packfile_uninstall = Uninstall
load_all_ca_packfiles = Load All CA Packs
settings = Settings
quit = Quit
open_recent = Open Recent
open_from_content = Open From Content
open_from_data = Open From Data
change_packfile_type = Change PackFile Type

## Change Packfile Type Menu

packfile_type_boot = Boot
packfile_type_release = Release
packfile_type_patch = Patch
packfile_type_mod = Mod
packfile_type_movie = Movie
packfile_type_other = Other

change_packfile_type_header_is_extended = Header Is Extended
change_packfile_type_index_includes_timestamp = Index Includes Timestamp
change_packfile_type_index_is_encrypted = Index Is Encrypted
change_packfile_type_data_is_encrypted = Data Is Encrypted
change_packfile_type_data_is_compressed = Data Is Compressed

## MyMod Menu

mymod_new = New MyMod
mymod_delete_selected = Delete Selected MyMod
mymod_import = Import
mymod_export = Export
mymod_import_all = Import All Open MyMods
mymod_export_all = Export All Open MyMods

mymod_name = Name of the Mod:
mymod_name_default = For example: one_ring_for_me
mymod_game = Game of the Mod:

## View Menu

view_toggle_packfile_contents = Toggle PackFile Contents
view_toggle_global_search_panel = Toggle Global Search Window
view_toggle_diagnostics_panel = Toggle Diagnostics Window
view_toggle_dependencies_panel = Toggle Dependencies Window

## Game Selected Menu

game_selected_launch_game = Launch Game Selected
game_selected_open_game_data_folder = Open Game's Data Folder
game_selected_open_game_assembly_kit_folder = Open Game's Assembly Kit Folder
game_selected_open_config_folder = Open RPFM's Config Folder
game_selected_generate_dependencies_cache = Generate Dependencies Cache

## Special Stuff

special_stuff_optimize_packfile = Optimize PackFile
special_stuff_patch_siege_ai = Patch Siege AI
special_stuff_live_export = Live Export
special_stuff_select_ak_folder = Select Assembly Kit's Folder
special_stuff_select_raw_db_folder = Select Raw DB Folder

## Templates Menu
templates_open_custom_templates_folder = Open Custom Template Folder
templates_open_official_templates_folder = Open Official Template Folder
templates_save_packfile_to_template = Save PackFile to Template
templates_load_custom_template_to_packfile = Load Custom Templates to PackFile
templates_load_official_template_to_packfile = Load Official Templates to PackFile

## About Menu

about_about_qt = About Qt
about_about_rpfm = About RPFM
about_check_updates = Check Updates
about_check_schema_updates = Check Schema Updates

## Debug Menu

update_current_schema_from_asskit = Update currently loaded Schema with Assembly Kit
generate_schema_diff = Generate Schema Diff

## app_ui_extra.rs localisation

## Update Stuff

update_checker = Update Checker
update_schema_checker = Update Schema Checker
update_template_checker = Update Template Checker
update_searching = Searching for updates…
update_button = Update
update_in_prog = <p>Downloading updates, don't close this window…</p> <p>This may take a while.</p>
update_no_local_schema = <p>No local schemas found. Do you want to download the latest ones?</p><p><b>NOTE:</b> Schemas are needed for opening tables, locs and other PackedFiles. No schemas means you cannot edit tables.</p>
update_no_local_template = <p>No local templates found. Do you want to download the latest ones?</p><p><b>NOTE:</b> Templates are useful to bootstraps mods in a few clicks.</p>
update_no_local_lua_autogen = <p>No local TW Autogen data found. Do you want to download the latest one?</p><p><b>NOTE:</b> TW Autogen data can be used to (when creating a MyMod) automatically setup a Lua Development Environment within VSCode or Sublime Text for your mod.</p><p> For additional info and games supported, please check <a href='https://github.com/chadvandy/tw_autogen'>https://github.com/chadvandy/tw_autogen</a></p>

## Folder Dialogues

new_folder_default = new_folder
new_folder = New Folder

## PackedFile Dialogues

new_file_default = new_file
new_db_file = New DB PackedFile
new_loc_file = New Loc PackedFile
new_txt_file = New Text PackedFile
new_animpack_file = New AnimPack
new_packedfile_name = New PackedFile's Name

packedfile_filter = Type here to filter the tables of the list. Works with Regex too!
table_filter = Type here to filter the table. Works with Regex too!

merge_tables = Merge Tables
merge_tables_new_name = Write the name of the new file here.
merge_tables_delete_option = Delete original tables
merge_tables_delta_merge = Delta merge (combine changes by row key instead of concatenating rows)
merge_conflicts_title = Resolve Merge Conflicts
merge_conflicts_info = The following rows were changed differently by more than one of the tables you're merging. Pick which value to keep for each one.
merge_conflicts_keep_all_from = Keep all from {"{"}{"}"}
merge_conflicts_field = Field
merge_conflicts_resolution = Resolution

## External FileDialog

open_packfiles = Open PackFiles

### tips.rs

## PackFile menu tips

tt_packfile_new_packfile = Creates a new PackFile and open it. Remember to save it later if you want to keep it!
tt_packfile_open_packfile = Open an existing PackFile, or multiple existing PackFiles into one.
tt_packfile_save_packfile = Save the changes made in the currently open PackFile to disk.
tt_packfile_save_packfile_as = Save the currently open PackFile as a new PackFile, instead of overwriting the original one.
tt_packfile_save_packfile_for_release = Performs an automatic cleanup pass to the Pack, then saves it.
tt_packfile_install = Copy the currently selected PackFile into the data folder of the GameSelected.
tt_packfile_uninstall = Removes the currently selected PackFile from the data folder of the GameSelected.
tt_packfile_load_all_ca_packfiles = Try to load every PackedFile from every vanilla PackFile of the selected game into RPFM at the same time, using lazy-loading to load the PackedFiles. Keep in mind that if you try to save it, your PC may die.
tt_packfile_settings = Open the Settings dialog.
tt_packfile_quit = Exit the Program.

tt_change_packfile_type_boot = Changes the PackFile's Type to Boot. You should never use it.
tt_change_packfile_type_release = Changes the PackFile's Type to Release. You should never use it.
tt_change_packfile_type_patch = Changes the PackFile's Type to Patch. You should never use it.
tt_change_packfile_type_mod = Changes the PackFile's Type to Mod. You should use this for mods that should show up in the Mod Manager.
tt_change_packfile_type_movie = Changes the PackFile's Type to Movie. You should use this for mods that'll always be active, and will not show up in the Mod Manager.
tt_change_packfile_type_other = Changes the PackFile's Type to Other. This is for PackFiles without write support, so you should never use it.

tt_change_packfile_type_data_is_encrypted = If checked, the data of the PackedFiles in this PackFile is encrypted.
tt_change_packfile_type_index_includes_timestamp = If checked, the PackedFile Index of this PackFile includes the 'Last Modified' date of every PackedFile. Note that PackFiles with this enabled WILL NOT SHOW UP as mods in the official launcher.
tt_change_packfile_type_index_is_encrypted = If checked, the PackedFile Index of this PackFile is encrypted.
tt_change_packfile_type_header_is_extended = If checked, the header of this PackFile is extended by 20 bytes. Only seen in Arena PackFiles with encryption. Saving this kind of PackFiles is NOT SUPPORTED.
tt_change_packfile_type_data_is_compressed = If checked, the data of each PackedFile in the open PackFile will be compressed on save. If you want to decompress a PackFile, disable this, then save it.

## MyMod menu tips

tt_mymod_new = Open the dialog to create a new MyMod.
tt_mymod_delete_selected = Delete the currently selected MyMod.

tt_mymod_import = Move all of the contents of the MyMod folder into the .pack file. If any files have been removed in the MyMod folder, they will be deleted in the .pack file.
tt_mymod_export = Move all of the contents from the .pack file into the MyMod folder. If any files have been removed from the .pack, they will be deleted in the MyMod folder.
tt_mymod_import_all = Run <i>Import</i> on every open MyMod pack.
tt_mymod_export_all = Run <i>Export</i> on every open MyMod pack.

## GameSelected menu tips

tt_game_selected_launch_game = Tries to launch the currently selected game on steam.
tt_game_selected_open_game_data_folder = Tries to open the currently selected game's Data folder (if exists) in the default file manager.
tt_game_selected_open_game_assembly_kit_folder = Tries to open the currently selected game's Assembly Kit folder (if exists) in the default file manager.
tt_game_selected_open_config_folder = Tries to open RPFM's config folder, where the config/schemas/ctd reports are.

tt_game_selected_shogun_2_complete_edition = Sets 'TW:Shogun 2 Complete Edition' as 'Game Selected'.
tt_game_selected_pharaoh_dynasties = Sets 'TW:Pharaoh Dynasties' as 'Game Selected'.
tt_game_selected_pharaoh = Sets 'TW:Pharaoh' as 'Game Selected'.
tt_game_selected_warhammer_3 = Sets 'TW:Warhammer 3' as 'Game Selected'.
tt_game_selected_troy = Sets 'TW:Troy' as 'Game Selected'.
tt_game_selected_three_kingdoms = Sets 'TW:Three Kingdoms' as 'Game Selected'.
tt_game_selected_warhammer_2 = Sets 'TW:Warhammer 2' as 'Game Selected'.
tt_game_selected_warhammer = Sets 'TW:Warhammer' as 'Game Selected'.
tt_game_selected_thrones_of_britannia = Sets 'TW: Thrones of Britannia' as 'Game Selected'.
tt_game_selected_attila = Sets 'TW:Attila' as 'Game Selected'.
tt_game_selected_rome_2 = Sets 'TW:Rome 2' as 'Game Selected'.
tt_game_selected_shogun_2 = Sets 'TW:Shogun 2' as 'Game Selected'.
tt_game_selected_napoleon = Sets 'TW:Napoleon' as 'Game Selected'.
tt_game_selected_empire = Sets 'TW:Empire' as 'Game Selected'.
tt_game_selected_arena = Sets 'TW:Arena' as 'Game Selected'.

## Special Stuff menu tips

tt_optimize_packfile = Check and remove any data in DB Tables and Locs (Locs only for english users) that is unchanged from the base game. That means your mod will only contain the stuff you change, avoiding incompatibilities with other mods.
tt_patch_siege_ai = Patch & Clean an exported map's PackFile. It fixes the Siege AI (if it has it) and remove useless xml files that bloat the PackFile, reducing his size.

## About menu tips

tt_about_about_qt = Info about Qt, the UI Toolkit used to make this program.
tt_about_about_rpfm = Info about RPFM.
tt_about_open_manual = Open RPFM's Manual in a PDF Reader.
tt_about_patreon_link = Open RPFM's Patreon page. Even if you are not interested in becoming a Patron, check it out. I post info about the next updates and in-dev features from time to time.
tt_about_check_updates = Checks if there is any update available for RPFM.
tt_about_check_schema_updates = Checks if there is any update available for the schemas. This is what you have to use after a game's patch.

## global_search_ui/mod.rs

global_search = Global Search
global_search_info = Search Info
global_search_search = Search
global_search_replace = Replace
global_search_replace_all = Replace All
global_search_clear = Clear
global_search_case_sensitive = Case Sensitive
global_search_use_regex = Use Regex
global_search_search_on = Search On

global_search_all = All
global_search_anim = Anim
global_search_anim_fragment_battle = Anim Fragment Battle
global_search_anim_pack = Anim Pack
global_search_anims_table = Anims Table
global_search_audio = Audio
global_search_bmd = BMD
global_search_db = DB
global_search_esf = ESF
global_search_group_formations = Group Formations
global_search_image = Image
global_search_loc = Loc
global_search_matched_combat = Matched Combat
global_search_pack = Pack
global_search_portrait_settings = Portrait Settings
global_search_rigid_model = Rigid Model
global_search_schemas = Schemas
global_search_sound_bank = Sound Bank
global_search_text = Text
global_search_uic = UIC
global_search_unit_variant = Unit Variant
global_search_unknown = Unknown
global_search_video = Video

## Filter Dialogues

global_search_file_matches = File Matches
global_search_schema_matches = Schema Matches

global_search_match_packedfile_column = File Path/Match

global_search_table_name = Table Name
global_search_version = Version
global_search_column_name = Column Name
global_search_column = Column Index

## tips

tt_global_search_use_regex_checkbox = Enable search using Regex. Keep in mind that RPFM will fallback to a normal pattern search if the provided Regex is invalid.
tt_global_search_case_sensitive_checkbox = Enable case sensitive search. Pretty self-explanatory.
tt_global_search_search_on_all_checkbox = Include all searchable PackedFiles/Schemas on the search.
tt_global_search_search_on_dbs_checkbox = Include DB Tables on the search.
tt_global_search_search_on_locs_checkbox = Include LOC Tables on the search.
tt_global_search_search_on_texts_checkbox = Include any kind of Text PackedFile on the search.
tt_global_search_search_on_schemas_checkbox = Include the currently loaded Schema on the search.

## Open PackedFile Dialog

open_packedfile_dialog_1 = Are you sure?
open_packedfile_dialog_2 = One or more of the PackedFiles you want to replace/delete is open. Are you sure you want to close it?

## TreeView Text/Filter

treeview_aai = AaI
treeview_autoexpand = Auto-Expand Matches
treeview_expand_all = Expand All
treeview_collapse_all = Collapse All

## TreeView Tips

tt_context_menu_add_file = Add one or more files to the currently open PackFile. Existing files are not overwritten!
tt_context_menu_add_folder = Add a folder to the currently open PackFile. Existing files are not overwritten!
tt_context_menu_copy_to_pack = Copy the selected files/folders to another open PackFile.
tt_context_menu_check_tables = Check all the DB Tables of the currently open PackFile for dependency errors.
tt_context_menu_new_folder = Open the dialog to create an empty folder. Due to how the PackFiles are done, these are NOT KEPT ON SAVING if they stay empty.
tt_context_menu_new_packed_file_anim_pack = Open the dialog to create an AnimPack.
tt_context_menu_new_packed_file_db = Open the dialog to create a DB Table (used by the game for… most of the things).
tt_context_menu_new_packed_file_loc = Open the dialog to create a Loc File (used by the game to store the texts you see in game) in the selected folder.
tt_context_menu_new_packed_file_text = Open the dialog to create a Plain Text File. It accepts different extensions, like '.xml', '.lua', '.txt',….
tt_context_menu_new_queek_packed_file = Open the dialog to create a Packedfile based on the context. For example, if you launch this in /text, it'll create a loc PackedFile.
tt_context_menu_mass_import_tsv = Import a bunch of TSV files at the same time. It automatically checks if they are DB Tables, Locs or invalid TSVs, and imports them all at once. Existing files will be overwritten!
tt_context_menu_mass_export_tsv = Export every DB Table and Loc PackedFile from this PackFile as TSV files at the same time. Existing files will be overwritten!
tt_context_menu_merge_tables = Merge multiple DB Tables/Loc PackedFiles into one.
tt_context_menu_update_tables = Update a table to the last known working version of it for the Current game Selected.
tt_context_menu_delete = Delete the selected File/Folder.

tt_context_menu_extract = Extract the selected File/Folder from the PackFile.
tt_context_menu_rename = Rename the selected File/Folder. Remember, whitespace is NOT ALLOWED and duplicated names in the same folder will NOT BE RENAMED.
tt_context_menu_open_decoder = Open the selected table in the DB Decoder. To create/update schemas.
tt_context_menu_open_dependency_manager = Open the list of PackFiles referenced from this PackFile.
tt_context_menu_open_containing_folder = Open the currently open PackFile's location in your default file manager.
tt_context_menu_open_with_external_program = Open the PackedFile in an external program.
tt_context_menu_open_notes = Open the PackFile's Notes in a secondary view, without closing the currently open PackedFile in the Main View.
tt_filter_autoexpand_matches_button = Auto-Expand matches. NOTE: Filtering with all matches expanded in a big PackFile (+10k files, like data.pack) can hang the program for a while. You have been warned.
tt_filter_case_sensitive_button = Enable/Disable case sensitive filtering for the TreeView.

packedfile_editable_sequence = Editable Sequence

### Rename Dialogues

rename_move_selection = Rename/Move Selection
rename_move_selection_instructions = Instructions
rename_move_checkbox = Enable full-path move
rename_move_selection_placeholder = New path/name

### Mass-Import

mass_import_tsv = Mass-Import TSV Files
mass_import_num_to_import = Files to import: 0.
mass_import_use_original_filename = Use original filename:
mass_import_import = Import
mass_import_default_name = new_imported_file

mass_import_select = Select TSV Files to Import…

files_to_import = Files to import: {"{"}{"}"}.

### Table

decoder_title = PackedFile Decoder
table_dependency_manager_title = Dependency Manager
table_filter_case_sensitive = Case Sensitive
table_enable_lookups = Use Lookups

### Contextual Menu for TreeView

context_menu_add = Add…
context_menu_create = Create…
context_menu_open = Open…

context_menu_add_file = Add File
context_menu_add_files = Add File/s
context_menu_add_folder = Add Folder
context_menu_add_folders = Add Folder/s
context_menu_add_from_pack = Add from Pack…
context_menu_copy_to_pack = Copy To Pack
context_menu_copy_to_pack_no_packs = No other packs open
context_menu_run_script = Run Script
context_menu_run_script_no_scripts = No scripts found
context_menu_extract_packfile = Extract PackFile

context_menu_new_folder = Create Folder
context_menu_new_packed_file_anim_pack = Create AnimPack
context_menu_new_packed_file_db = Create DB
context_menu_new_packed_file_loc = Create Loc
context_menu_new_packed_file_portrait_settings = Create Portrait Settings
context_menu_new_packed_file_text = Create Text
context_menu_new_queek_packed_file = New Quick File

context_menu_mass_import_tsv = Mass-Import TSV
context_menu_mass_export_tsv = Mass-Export TSV
context_menu_mass_export_tsv_folder = Select destination folder
context_menu_move = Rename/Move
context_menu_delete = Delete
context_menu_extract = Extract

context_menu_open_decoder = Open with Decoder
context_menu_open_dependency_manager = Open Dependency Manager
context_menu_open_containing_folder = Open Containing Folder
context_menu_open_with_external_program = Open with External Program
context_menu_open_notes = Open Notes

context_menu_check_tables = Check Tables
context_menu_merge_tables = Merge Tables
context_menu_update_table = Update Table

### Shortcuts

menu_bar_packfile_section = PackFile Menu
menu_bar_mymod_section = MyMod Menu
menu_bar_view_section = View Menu
menu_bar_game_selected_section = Game Selected Menu
menu_bar_about_section = About Menu
packfile_contents_tree_view_section = PackFile Contents Contextual Menu
packed_file_table_section = Table PackedFile Contextual Menu
packed_file_decoder_section = PackedFile Decoder

shortcut_esc = Esc
shortcut_csp = Ctrl+Shift+P

shortcut_title = Shortcuts
shortcut_text = Shortcut
shortcut_section_action = Section/Action

### Settings

settings_title = Settings
settings_search_placeholder = Search settings...
settings_action_clear = Clear
settings_action_add = Add
settings_hint_restart = * Won't fully apply until the program restarts.
settings_hint_game_switch = ** Won't fully apply until you switch the game selected.

settings_game_paths_title = Game Paths
settings_game_paths_description = Set the installation folder for each Total War game and its Assembly Kit. These paths are usually autodetected and are used to locate game files, generate dependency caches, and enable game-specific features. The Assembly Kit path is optional and only needed for certain features.
settings_extra_paths_title = Extra Paths
settings_extra_paths_description = Set different folders used by different features of RPFM.
settings_paths_config = Config Folder*
settings_paths_config_ph = Custom folder for RPFM's config data. Leave empty to use the default OS config folder. Existing data is not moved automatically.
settings_paths_mymod = MyMod's Folder
settings_paths_mymod_ph = This is the folder where you want to store all MyMod related files.

settings_paths_zip = 7Zip Exe's Path
settings_paths_zip_ph = This is the full path to 7Zip's executable.

settings_game_label = Game Folder
settings_asskit_label = Assembly Kit Folder
settings_game_line_ph = This is the folder where you have {"{"}{"}"} installed, where the .exe is.
settings_asskit_line_ph = This is the folder where you have the Assembly kit for {"{"}{"}"} installed.

settings_ui_title = UI Settings
settings_table_title = Table Settings

settings_ui_language = Language*
settings_theme = Theme
settings_theme_os = OS Preferred
settings_theme_light = Light Theme
settings_theme_dark = Dark Theme
settings_ui_table_adjust_columns_to_content = Adjust Columns to Content
settings_ui_table_disable_combos = Disable ComboBoxes on Tables**
settings_ui_table_extend_last_column_label = Extend Last Column on Tables
settings_ui_table_tight_table_mode_label = Enable 'Tight Mode' on Tables**
settings_ui_table_remember_column_visual_order_label = Remember Column's Visual Order
settings_ui_table_remember_table_state_permanently_label = Remember Table State Across PackFiles
settings_ui_window_start_maximized_label = Start Maximized

settings_select_file = Select File
settings_select_folder = Select Folder

settings_extra_title = Extra Settings
settings_default_game = Default Game
settings_check_updates_on_start = Check Updates on Start
settings_check_schema_updates_on_start = Check Schema Updates on Start
settings_check_template_updates_on_start = Check Template Updates on Start
settings_allow_editing_of_ca_packfiles = Allow Editing of CA PackFiles
settings_optimize_not_renamed_packedfiles = Optimize Non-Renamed PackedFiles
settings_use_lazy_loading = Use Lazy-Loading for PackFiles
settings_disable_uuid_regeneration_tables = Disable UUID Regeneration on DB Tables
settings_packfile_treeview_resize_to_fit = Resize TreeView to content's size
settings_table_resize_on_edit = Resize tables on edits to content's size

settings_debug_title = Debug Settings
settings_debug_missing_table = Check for Missing Table Definitions
settings_debug_enable_debug_menu = Enable Debug Menu*

settings_diagnostics_title = Diagnostics Settings
settings_diagnostics_show_panel_on_boot = Enable Diagnostics Tool
settings_diagnostics_trigger_on_open = Trigger Diagnostics Check on Open PackFile
settings_diagnostics_trigger_on_edit = Trigger Diagnostics Check on Table Editing

settings_telemetry_title = Telemetry Settings
settings_enable_usage_telemetry = Enable Usage Telemetry
settings_enable_crash_reports = Enable Crash Reports

settings_text_title = Text Editor Settings

settings_warning_message = <p><b style="color:red;">WARNING: Most of these settings require you to restart the program in order to take effect!</b></p><p></p>

### Settings Tips

tt_ui_global_use_dark_theme_tip = <i>Ash nazg durbatulûk, ash nazg gimbatul, ash nazg thrakatulûk, agh burzum-ishi krimpatul</i>
tt_ui_table_adjust_columns_to_content_tip = If you enable this, when you open a DB Table or Loc File, all columns will be automatically resized depending on their content's size.
    Otherwise, columns will have a predefined size. Either way, you'll be able to resize them manually after the initial resize.
    NOTE: This can make very big tables take more time to load.
tt_ui_table_disable_combos_tip = If you disable this, no more combos will be shown in referenced columns in tables. This means no combos nor autocompletion on DB Tables.
    Now shut up Baldy.
tt_ui_table_extend_last_column_tip = If you enable this, the last column on DB Tables and Loc PackedFiles will extend itself to fill the empty space at his right, if there is any.
tt_ui_table_tight_table_mode_tip = If you enable this, the vertical useless space in tables will be reduced, so you can see more data at the same time.
tt_ui_table_remember_column_visual_order_tip = Enable this to make RPFM remember the visual order of the columns of a DB Table/LOC, when closing it and opening it again.
tt_ui_table_remember_table_state_permanently_tip = If you enable this, RPFM will remember the state of a DB Table or Loc PackedFile (filter data, columns moved, what column was sorting the Table, …) even when you close RPFM and open it again. If you don't want this behavior, leave this disabled.
tt_ui_window_start_maximized_tip = If you enable this, RPFM will start maximized.


tt_extra_network_check_updates_on_start_tip = If you enable this, RPFM will check for updates at the start of the program, and inform you if there is any update available.
    Whether download it or not is up to you.
tt_extra_network_check_schema_updates_on_start_tip = If you enable this, RPFM will check for schema updates at the start of the program,
    and allow you to automatically download it if there is any update available.
tt_extra_packfile_allow_editing_of_ca_packfiles_tip = By default, only PackFiles of Type 'Mod' and 'Movie' can be edited, as those are the only ones used for modding.
    If you enable this, you'll be able to edit 'Boot', 'Release' and 'Patch' PackFiles too. Just be careful of not writing over one of the game's original PackFiles!
tt_extra_packfile_optimize_not_renamed_packedfiles_tip = If you enable this, when running the 'Optimize PackFile' feature RPFM will optimize Tables and Locs that have the same name as their vanilla counterparts.
    Usually, those files are intended to fully override their vanilla counterparts, so by default (this setting off) they are ignored by the optimizer. But it can be useful sometimes to optimize them too (AssKit including too many files), so that's why this setting exists.
tt_extra_packfile_use_lazy_loading_tip = If you enable this, PackFiles will load their data on-demand from the disk instead of loading the entire PackFile to Ram. This reduces Ram usage by a lot, but if something else changes/deletes the PackFile while it's open, the PackFile will likely be unrecoverable and you'll lose whatever is in it.
    If you mainly mod in Warhammer 2's /data folder LEAVE THIS DISABLED, as a bug in the Assembly Kit causes PackFiles to become broken/be deleted when you have this enabled.
tt_extra_disable_uuid_regeneration_on_db_tables_label_tip = Check this if you plan to put your binary tables under Git/Svn/any kind of version control software.

tt_debug_check_for_missing_table_definitions_tip = If you enable this, RPFM will try to decode EVERY TABLE in the current PackFile when opening it or when changing the Game Selected, and it'll output all the tables without an schema to a "missing_table_definitions.txt" file.
    DEBUG FEATURE, VERY SLOW. DON'T ENABLE IT UNLESS YOU REALLY WANT TO USE IT.

tt_diagnostics_enable_diagnostics_tool_tip = Enable this to make the diagnostics panel appear on start.
tt_diagnostics_trigger_diagnostics_on_open_tip = Enable this to trigger a full PackFile Diagnostics check when opening a PackFile.
tt_diagnostics_trigger_diagnostics_on_table_edit_tip = Enable this to trigger a limited diagnostics check each time you edit a table.

tt_enable_usage_telemetry_tip = Enable this to send anonymous usage telemetry (which actions you use) to help improve RPFM. No personal data is collected.
tt_enable_crash_reports_tip = Enable this to automatically upload crash reports and error traces to Sentry when RPFM panics. Helps us find and fix bugs faster. No personal data is collected.

### CA_VP8 Videos

format = Format:
version = Version:
header_len = Header Length:
codec_four_cc = Codec Four CC:
width = Width:
height = Height:
ms_per_frame = Ms Per Frame:
num_frames = Number of Frames:
largest_frame = Largest Frame:
mystery_number = I don't know what this is:
offset_frame_table = Frame Table's Offset:
framerate = Framerate:
timebase = Timebase:
x2 = I don't know what this is:

convert_to_camv = Convert to CAMV
convert_to_ivf = Convert to IVF

notes = Notes

external_current_path = Current path for edition:
stop_watching = Stop watching the file
open_folder = Open folder in file manager


### Extra stuff I don't remember where it goes.

rpfm_title = Rusted PackFile Manager
delete_mymod_0 = <p>Are you sure you want to delete this <i>'MyMod'</i> from your disk?</p><p>There is no way to recover it after that.</p>
delete_mymod_1 = <p>There are some changes yet to be saved.</p><p>Are you sure you want to exit?</p>
close_tool = <p>Are you sure you want to close the tool?</p><p>Changes will be lost.</p>

api_response_success_new_stable_update = <h4>New major stable update found: {"{"}{"}"}</h4> <p>Please, make sure to save your work in progress before hitting 'Update', or you may lose it.</p>
api_response_success_new_beta_update = <h4>New beta update found: {"{"}{"}"}</h4><p>Please, make sure to save your work in progress before hitting 'Update', or you may lose it.</p>
api_response_success_new_update_hotfix = <h4>New minor update/hotfix found: {"{"}{"}"}</h4><p>Please, make sure to save your work in progress before hitting 'Update', or you may lose it.</p>
api_response_success_no_update = <h4>No new updates available</h4> <p>More luck next time :)</p>
api_response_success_unknown_version = <h4>Error while checking new updates</h4> <p>There has been a problem when getting the latest released version number, or the current version number. That means I fucked up the last release title. If you see this, please report it here:\n<a href=\"https://github.com/Frodo45127/rpfm/issues\">https://github.com/Frodo45127/rpfm/issues</a></p>
api_response_error = <h4>Error while checking new updates :(</h4> {"{"}{"}"}

schema_no_update = <h4>No new schema updates available</h4> <p>More luck next time :)</p>
schema_new_update = <h4>New schema update available</h4> <p>Do you want to update the schemas?</p>

template_no_update = <h4>No new template updates available</h4> <p>More luck next time :)</p>
template_new_update = <h4>New template update available</h4> <p>Do you want to update the templates?</p>

lua_autogen_no_update = <h4>No new TW Autogen updates available</h4> <p>More luck next time :)</p>
lua_autogen_new_update = <h4>New TW Autogen update available</h4> <p>Do you want to update the TW Autogen data?</p>

api_response_schema_error = <h4>Error while checking new updates :(</h4> <p>If you see this message, there has been a problem with your connection to the Github.com server. Please, make sure you can access to <a href=\"https://api.github.com\">https://api.github.com</a> and try again.</p>
schema_update_success = <h4>Schemas updated and reloaded</h4><p>You can continue using RPFM now.</p>
template_update_success = <h4>Templates updated and reloaded</h4><p>You can continue using RPFM now.</p>
lua_autogen_update_success = <h4>TW Autogen Data updated.</h4><p>You can continue using RPFM now.</p>


files_extracted_success = Files extracted successfully.
mymod_delete_success = MyMod successfully deleted: "{"{"}{"}"}"

game_selected_unsupported_operation = This operation is not supported for the Game Selected.

optimize_packfile_success = PackFile optimized.
update_current_schema_from_asskit_success = Currently loaded schema updated.
generate_schema_diff_success = Diff generated successfully.
settings_font_title = Font Settings

title_success = Success!
title_error = Error!
title_flatpak_permissions = Missing Flatpak Permissions

flatpak_permissions_missing = <p>RPFM is running as a Flatpak, and the following paths belong to another Flatpak app:</p>
    <ul>{"{"}{"}"}</ul>
    <p>Flatpak's <i>host</i> filesystem permission doesn't include the data folders of other Flatpak apps, so RPFM cannot read those paths, even if the file dialog let you select them.</p>
    <p>To grant RPFM access to them, close RPFM, run this on a terminal (or set the same paths with Flatseal), then start RPFM again:</p>
    <p><code>{"{"}{"}"}</code></p>
flatpak_permissions_copy = Copy Command

title_server_blocked = rpfm_server Not Responding
server_blocked_by_windows = <p>RPFM's backend (<b>rpfm_server.exe</b>) is taking too long to start.</p>
    <p>This usually means Windows security or your antivirus blocked it because it's not signed.</p>
    <p>To fix it, allow <b>rpfm_server.exe</b> (or RPFM's folder) in your security software, then restart RPFM.</p>

rename_move_instructions = <p>It's easy peasy:</p>
    <ul>
        <li>Modes of operation:</li>
        <ul>
            <li><b>Single file/folder selected, Full-Path move enabled</b>: You can replace any part of the path (including prefix/sufix), and the file/folder will be moved to the new path.</li>
            <li><b>Single file/folder selected, Full-Path move disabled</b>: You can replace the file/folder name (including prefix/sufix), and the file/folder will be renamed with the new name.</li>
            <li><b>Multiple file/folder selected within the same folder, Full-Path move enabled</b>: You can replace any part of the path (including prefixes/sufixes to the final names), and the files/folders will be moved to the new paths.</li>
            <li><b>Multiple file/folder selected within the same folder, Full-Path move disabled</b>: You can apply prefixes/sufixes to all the files/folders.</li>
            <li><b>Multiple file/folder selected from different folders, Full-Path move disabled</b>: You can replace any part of the path, and the files/folders will be moved to the new paths.</li>
        </ul>
        <li>Extra tips:</li>
        <ul>
            <li>Use '/' as path separators. You can't use '/' on file/folder names. Do not start paths with '/'.</li>
            <li>You can apply prefixes/sufixes to the file/folder name (useful for mass-renaming) by replacing the file/folder name with 'yourprefix{"{"}x{"}"}yoursuffix' ({"{"}{"}"} included).</li>
        </ul>
    </ul>

update_table_success = <p>Table updated from version '{"{"}{"}"}' to version '{"{"}{"}"}'.</p>
update_table_success_files_deleted = </br>Fields deleted: <ul>{"{"}{"}"}</ul>
update_table_success_files_added = </br>Fields added: <ul>{"{"}{"}"}</ul>

no_errors_detected = No errors detected.
original_data = Original Value: '{"{"}{"}"}'
vanilla_data = Vanilla/Parent Value: '{"{"}{"}"}'
column_tooltip_1 = This column is a reference to:
column_tooltip_2 = And many more. Exactly, {"{"}{"}"} more. Too many to show them here.
column_tooltip_3 = Fields that reference this column:
column_tooltip_4 = This field expects the path of a file.
column_tooltip_5 = This field expect the name of a file under the following path:

tsv_select_title = Select TSV File to Import…
tsv_export_title = Export TSV File…

rewrite_selection_title = Rewrite Selection
rewrite_selection_instructions_title = Instructions
rewrite_selection_instructions = <p>Legend says:</p>
    <ul>
        <li>{"{"}x{"}"} means current value.</li>
        <li>{"{"}y{"}"} means current column.</li>
        <li>{"{"}z{"}"} means current row.</li>
    </ul>
rewrite_selection_is_math = Is a math operation?
rewrite_selection_placeholder = Write here whatever you want.
rewrite_selection_accept = Accept

context_menu_apply_submenu = Apply…
context_menu_clone_submenu = Clone…
context_menu_copy_submenu = Copy…
context_menu_add_rows = Add Row
context_menu_insert_rows = Insert Row
context_menu_delete_rows = Delete Row
context_menu_rewrite_selection = Rewrite Selection
context_menu_clone_and_insert = Clone and Insert
context_menu_clone_and_append = Clone and Append
context_menu_copy = Copy
context_menu_copy_as_lua_table = Copy as LUA Table
context_menu_copy_to_filter_value = Copy to filter value
context_menu_paste = Paste
context_menu_search = Search
context_menu_sidebar = Sidebar
context_menu_import_tsv = Import TSV
context_menu_export_tsv = Export TSV
context_menu_invert_selection = Invert Selection
context_menu_reset_selection = Reset Selection
context_menu_resize_columns = Resize Columns
context_menu_undo = Undo
context_menu_redo = Redo
context_menu_cascade_edition = Rename References

header_column = <b><i>Column Name</i></b>
header_hidden = <b><i>Hidden</i></b>
header_frozen = <b><i>Frozen</i></b>
column_header_hide = Hide Column
column_header_freeze = Freeze Column

file_count = File Count:
file_paths = File Paths:
animpack_unpack = Unpack

special_stuff_repack_animtable = RePack AnimTable
tt_repack_animtable = This action repacks an animtable (if found) back into an AnimPack.

load_template = Load Template
load_templates_dialog_title = Load Template
load_templates_dialog_accept = Load Template

nested_table_title = Nested Table
nested_table_accept = Accept

about_check_template_updates = Check Template Updates
uodate_templates_success = Templates updated correctly.
tt_uodate_templates = This command attempts to update your templates.

integer_1 = Unknown integer 1:
integer_2 = Unknown integer 2:

settings_update_channel = Update Channel
update_success_main_program = <h4>RPFM updated correctly!</h4> <p>To check what changed in this update, check this link: <a href='file:///{"{"}{"}"}'>CHANGELOG.md</a>. If you're updating to a beta, the relevant changes are on the "Unreleased" section.</p> <p>Please, restart the program for the changes to apply.</p>

settings_autosave_interval = Autosave Interval (min 0)
autosaved = Autosaved
error_autosave_non_editable = This PackFile cannot be autosaved.

settings_ui_table_use_old_column_order_label = Show Key Columns First on Tables

context_menu_paste_as_new_row = Paste as New Row

gen_loc_diagnostics = Diagnostics
diagnostics_button_check_packfile = Check PackFile
diagnostics_check_progress = Diagnostics: %p%
diagnostics_button_check_current_packed_file = Check Open PackedFiles Only
diagnostics_button_error = Error
diagnostics_button_warning = Warning
diagnostics_button_info = Info
diagnostics_button_only_current_packed_file = Open PackedFiles Only

diagnostics_colum_level = Level
diagnostics_colum_diag = Diagnostic
diagnostics_colum_cells_affected = Cells Affected
diagnostics_colum_path = Path
diagnostics_colum_message = Message

context_menu_copy_path = Copy Path
context_menu_cut = Cut
context_menu_duplicate = Duplicate
copy_success = Files copied to clipboard.
cut_success = Files cut to clipboard.
mymod_open_mymod_folder = Open MyMod Folder
open_from_autosave = Open From Autosave

all = All
settings_expand_treeview_when_adding_items = Expand new TreeView items when added
settings_expand_treeview_when_adding_items_tip = Set this to true if you want folders to be expanded when added to the TreeView. Set it to false to not expand them.

label_outdated_table = Outdated table
label_invalid_reference = Invalid reference
label_empty_row = Empty row
label_empty_key_field = Empty key field
label_empty_key_fields = Empty key fields
label_duplicated_combined_keys = Duplicated combined keys
label_no_reference_table_found = No reference table found
label_no_reference_table_nor_column_found_pak = No reference Table/Column found
label_no_reference_table_nor_column_found_no_pak = No reference Table/Column/Dependencies found
label_invalid_escape = Invalid escape
label_duplicated_row = Duplicated row
label_invalid_dependency_packfile = Invalid dependency PackFile
label_dependencies_cache_not_generated = Dependencies Cache not generated

diagnostics_button_show_more_filters = Show more filters
diagnostics_colum_report_type = Report Type
diagnostics_colum_column_names = Column Names
diagnostics_colum_pack = Pack

diagnostic_type = Diagnostic Report Type
diagnostic_show = Show?

dependency_packfile_list_label = <p><b style="color:red;">WARNING: Checking the "Load Before Ingame?" checkbox will force-load that Pack before this one (possibly altering the load order) if present EVEN IF IT'S NOT SELECTED IN THE MOD MANAGER!</b></p><p></p>

context_menu_open_packfile_settings = Open PackFile Settings
pfs_diagnostics_files_to_ignore_label =
    <span>&nbsp;</span>
    <h3>PackedFiles to Ignore on Diagnostics Check</h3>
pfs_diagnostics_files_to_ignore_description_label =
    <span>&nbsp;</span>
    <p>The PackedFiles on this list will be ignored when doing a diagnostics check. They'll still be used as source data for other things (like providing reference data) but they will not be analyzed.</p><p><b>One path per line. Comment lines with #.</b> The following are valid examples:</p>
    <ul style="list-style-type: none">
        <li>
            <code>db/land_units_tables</code>
            <ul><li>All tables in that folder will be ignored.</li></ul>
        </li>
        <li>
            <code>db/land_units_tables/table1</code>
            <ul><li>That exact table will be ignored.</li></ul>
        </li>
        <li>
            <code>db/land_units_tables/table2;field1,field2</code>
            <ul><li>Only those two fields of that specific table will be ignored.</li></ul>
        </li>
        <li>
            <code>db/land_units_tables;field1,field2</code>
            <ul><li>Only those two fields of all tables in that folder will be ignored.</li></ul>
        </li>
        <li>
            <code>db/land_units_tables/table1;;DiagId1,DiagId2</code>
            <ul><li>Only those two diagnostics for that specific table will be ignored. Filter keys available in the manual.</li></ul>
        </li>
    </ul>
    <br>

pfs_import_files_to_ignore_label = <h3>Files to Ignore when Importing</h3>
pfs_import_files_to_ignore_description_label = <p>The files on this list will be ignored when importing from a MyMod folder. Only for MyMods. Paths are relative, the glory of the empire is absolute.</p>
pfs_disable_autosaves_label = <span>&nbsp;</span><h3>Disable Autosaves for this PackFile</h3>
pfs_disable_autosaves_description_label = <p>Checking this, autosave for only this specific Pack will be disabled.</p>
pfs_do_not_generate_existing_locs_label = <span>&nbsp;</span><h3>Do Not Generate Existing Locs</h3>
pfs_do_not_generate_existing_locs_description_label = <p>If you check this, "Generate Missing Locs" will not include Loc entries that already exist in vanilla or parent files.</p>
    <p>If you used this feature before, this means the loc file starting with "aaa_" will not be generated.</p>

instructions_ca_vp8 = It's simple, the video can have 2 formats: CAMV (used by the game) and IVF (reproducible on a media player with VP8 codecs).
  To export a video, convert it to IVF and extract it.
  To make it load in-game, convert it to CAMV and save the PackFile.

settings_debug_spoof_ca_authoring_tool = Spoof CA's Authoring Tool
tt_settings_debug_spoof_ca_authoring_tool = Checking this will make all PFH6 PackFiles saved with RPFM to be marked as "Saved with CA-TOOL". For testing purposes only.

template_name = Name:
template_description = Description:
template_author = Author:
template_post_message = Post Message:
save_template = Save PackFile to Template

new_template_sections = Sections
new_template_options = Options
new_template_params = Parameters
new_template_info = Basic Info

new_template_sections_description = <p>Sections or Steps this template will be split in.</p>
 <p>By default, all steps will show in the order they're here, but you can hide them to only appear if certain options are selected. The columns mean:
    <ul>
       <li>Key: Internal name of the section.</li>
       <li>Name: Text the user will see when using the Template.</li>
       <li>Required Options: Options required for this section to appear.</li>
    </ul>
 </p>

new_template_options_description = <p>These are options/flags/however you want to call them.</p>
 <p>They control what parts of the template can be enabled/disabled when loading it to a PackFile.
 For example, in a template for projectiles, an option can be "Has custom explosion?" or "Has custom display projectile?".</p>
 The columns mean:
 <ul>
    <li>The first column is the internal name of the option.</li>
    <li>The second column is the text the user will see when using the Template.</li>
 </ul>

new_template_params_description = <p>These are the parameters that can be applied to the Template by the user when loading it to a PackFile.</p>
 <p>They allow the user to personalize parts of the template for his use, like changing the name of the files, the value on cells,…</p>
 The columns mean:
 <ul>
    <li>The first column is the internal name of the parameter.</li>
    <li>The second column is the text the user will see when using the Template.</li>
 </ul>

new_template_info_description = <p>This is where you can set up some meta data of this .</p>

key = Key
name = Name
section = Section
required_options = Required Options
param_type = Param Type

load_template_info_section = Template's Info
load_template_options_section = Options
load_template_params_section = Parameters

close_tab = Close Tab
close_all_tabs = Close All Tabs
close_all_other_tabs = Close Other Tabs
close_tabs_to_left = Close Tabs to the Left
close_tabs_to_right = Close Tabs to the Right
prev_tab = Next Tab
next_tab = Previous Tab

settings_debug_clear_autosave_folder = Clear autosave folder
settings_debug_clear_schema_folder = Clear schema folder
settings_debug_clear_layout_settings = Clear layout settings
tt_settings_debug_clear_autosave_folder = Use this to clear the entire autosave folder, either to clear space on your disk, or to apply the changes to autosave amount, if any.
tt_settings_debug_clear_schema_folder = Use this to clear the entire schema folder. Just in case the updater fails.
tt_settings_debug_clear_layout_settings = Use this to clear the layout special settings and restore the UI to its initial state.

autosaves_cleared = Autosave folder deleted. It'll be regenerated the next time you start the program.
schemas_cleared = Schemas folder deleted. Please, remember to re-download the schemas to be able to open tables.
dependencies_cache_cleared = Dependencies folder deleted.

settings_autosave_amount = Autosave Amount (min 1)
tt_settings_autosave_amount = Sets the amount of autosaves RPFM is allowed to use. If you reduce this number, you need to hit "Clear Autosave Folder" to delete the extra autosaves. Keep in mind this resets the entire autosave folder.

restart_button = Restart
error_not_booted_from_launcher = This window of RPFM has not been launched from the "rpfm.exe" file, but directly from the "rpfm_ui.exe" file. Since version 2.3.102, you should launch it from "rpfm.exe" (or equivalent) to support certain features regarding the update system.

install_success = PackFile successfully installed.
uninstall_success = PackFile successfully uninstalled.

outdated_table_explanation = Tables have an internal version number that changes whenever CA does an update to said table that changes its structure.
    An outdated table means your table may have structural differences introduced in newer versions, like new/changed columns.

    This can have consequences ranging from inability to use certain new features to straight up crashes, depending on the table and changes.
    It's advised to always update your tables after a patch by opening your PackFile, right-clicking your table, and clicking in "Update Table".

    Keep in mind RPFM fills new columns with default data on update. After updating a table, make sure its data is still correct!
    Otherwise, you may find that you needed to put something in the new columns for the game not to crash…

invalid_reference_explanation = Some table columns reference another table's columns. "Invalid Reference" means the data present in a cell it's not present in any of the tables that cell references.
    This is usually due to a typo, a table update, a submod that doesn't reference the parent mod,…

    This is one of the most common causes of crashes on start, and you have to make sure to fix these when they popup if you want to avoid crashes.
    One special situation is if this mod is a submod of another mod. In that case, you have to open your PackFile, right-clicking it, and click in "Open/Open Dependency Manager".
    Then, add the full name of the parent mod to the list. For example, "Luccini.pack". That will make RPFM to take that mod into account when checking for these kind of errors.

empty_row_explanation = Empty rows on tables have no uses, and can cause all kind of issues in the long run.
    It's strongly advised to remove them.

empty_key_field_explanation = Tables may have one or more "key" columns that have (usually) to be unique in the entire table.
    Empty key fields can cause problems, ranging from effects not working to crashes. It's strongly advised to fix them.

empty_key_fields_explanation =  Tables may have one or more "key" columns that have (usually) to be unique in the entire table. This error means all the "key" columns in a row are empty.
    Empty key fields can cause problems, ranging from effects not working to crashes. It's strongly advised to fix them.

duplicated_combined_keys_explanation = Tables may have one or more "key" columns that have (usually) to be unique in the entire table. This error means you have two rows with the same key.
    Duplicated entries means only one will load, causing possible issues where you edit the value of one of them, and the other one overwrites it, rendering your change non-working.

    If this triggers due to a false positive, right-click this diagnostic and ignore it so it doesn't pop up again in this situation.

no_reference_table_found_explanation = Some table columns reference another table's columns. This means a column was found that referenced a table that RPFM couldn't find.
    This is either an issue with the schema, or just a table reference CA forgot to update.

    In any case, this message is only informative and you can ignore it.

no_reference_table_nor_column_found_pak_explanation = Some tables found in the Assembly Kit are not in data.pack or equivalent for different reasons. To be able to read those table quickly,
    RPFM stores them in a file generated by going into "Special Stuff" and clicking in "Generate Dependencies Cache".

    This message means that a table is referencing a column on another table, but that column couldn't be found in the referenced table. Not even in the tables stored in the cache.
    This message is harmless, and is only useful for internal debugging. You can ignore it.

no_reference_table_nor_column_found_no_pak_explanation = Some tables found in the Assembly Kit are not in data.pack or equivalent for different reasons. To be able to read those table quickly,
    RPFM stores them in a file generated by going into "Special Stuff" and clicking in "Generate Dependencies Cache".

    This message means that a table is referencing a column on another table, but that column couldn't be found in the referenced table,
    and RPFM didn't find a generated dependencies cache for the game, so it doesn't know if the problem is due to the missing cache file, or due to an error.

    If you see this message, generate the cache for your game by going into "Special Stuff" and clicking in "Generate Dependencies Cache".

invalid_escape_explanation = Certain characters, like \n (newline) and \t (tabulation) need to be escaped in a special way in order for the game to recognize them.
    This error means RPFM has detected one of these characters that's not escaped correctly, causing it to show incorrectly in game.

    To fix it, make sure you use \\n or \\t (with two slashes) instead.

duplicated_row_explanation = Table rows usually convey one specific data to the game. For example, one row may indicate X unit has X ability.
    This error means there are 2 or more rows in a table that are exactly the same.

    This can cause problems and it's advised to leave only one copy of each row in a table.

table_invalid_key_explanation = RPFM has detected that one row from one of your tables has a key with invalid characters in it. This can cause all sort of problems, including crashes, so it's better to fix it ASAP.

    To fix it, edit the reported cell and delete any invalid (and often invisible) characters on it.

invalid_dependency_pack_file_name_explanation = One of the PackFile Names in the Dependency Manager has an invalid format. Things that cause this error are:
    - Empty rows on the Dependency Manager.
    - A PackFile name not ended in ".pack".
    - A PackFile name containing an space.

pfs_button_apply = Apply Settings
cascade_edition_dialog = Rename References
template_load_final_message = And with that, the template is done. Make sure to follow the steps here in case the template needs them.
is_required = Is Required
context_menu_generate_ids = Generate Ids
generate_ids = Generate Ids
generate_ids_title = Generate Ids
generate_ids_instructions_title = Instructions
generate_ids_instructions = It's simple, write the initial id in the box below and hit accept.
generate_ids_accept = Accept

context_menu_delete_filtered_out_rows = Delete Filtered-out Rows
are_you_sure_delete_filtered_out_rows = Are you sure you want to delete all filtered-out rows?

context_menu_go_to = Go To…
context_menu_go_to_definition = Go To Definition
context_menu_go_to_file = Go To File
source_data_for_field_not_found = The source of the selected data could not be found.
file_for_field_not_found = The file referenced in the selected data could not be found.
context_menu_go_to_loc = Go To Loc Entry:  {"{"}{"}"}
loc_key_not_found = The loc entry couldn't be found.
table_filter_show_blank_cells = Show Blank Cells
table_filter_show_edited_cells = Show Edited Cells
table_filter_show_flagged_rows = Flagged Only
table_filter_show_flagged_rows_tip = Show only rows matching selected flags. Click to choose which flags to filter by.
table_filter_flag_added = Added
table_filter_flag_modified = Modified
table_filter_flag_added_vs_vanilla = New vs Vanilla
table_filter_flag_modified_vs_vanilla = Changed vs Vanilla
table_filter_flag_error = Diagnostic Error
table_filter_flag_warning = Diagnostic Warning
table_filter_flag_info = Diagnostic Info
special_stuff_rescue_packfile = Rescue PackFile
are_you_sure_rescue_packfile = Are you sure you want to do this? This is a dangerous option that should never be used unless the dev or RPFM tells you to specifically use it.
    So again, are you sure you want to use this?

filter_group = Group
are_you_sure_delete = Are you sure you want to delete the selected PackedFiles?
label_invalid_loc_key = Invalid Loc Key
info_title = Info
category_title = Category {"{"}{"}"}
equipment_title = Equipments
save_changes = Save Changes
debug_view_save_success = PackedFile Saved.
special_stuff_generate_dependencies_cache = Generate Dependencies Cache
tt_generate_dependencies_cache = Generates a dependency cache for the currently selected game, so RPFM can quickly access the game's data without using too much memory.
generate_dependency_cache_success = Dependencies Cache successfully created and reloaded.

dependencies_cache_not_generated_explanation = The dependencies cache hasn't been generated for the game selected. Without it, RPFM can't perform certain operations that depends on it, like diagnostics on tables, or reference checks for tables.

    To generate it, go to "Special Stuff/yourgame/Generate Dependencies Cache" and wait until it finish.

    Remember to do this after a game patch too, so the cache gets updated with the new changes.

label_invalid_packfile_name = Invalid PackFile Name
invalid_packfile_name_explanation = PackFile names cannot contain whitespace characters.

    To fix it, replace any whitespace in the PackFile's name with underscores.

label_table_name_ends_in_number = Table name ends in number
table_name_ends_in_number_explanation = Numbers at the end of a DB Table's name usually cause a very weird issue, where a mod crashes for anyone but the modder who makes it.

    To fix it, remove the number at the end of the name of the reported DB Table.

label_table_name_has_space = Table name has spaces
table_name_has_space_explanation = Cataph doesn't like them. Also, this causes tables to sometimes not being loaded at all.

    Replace any whitespace in the table's name with underscores.

label_table_is_datacoring = Table is datacoring
table_is_datacoring_explanation = When your mod has a table (or any file, really) with the exact same path as a vanilla file, your mod overwrites it entirely.

    When this happens with tables, it's called "Datacoring", and it's something to be aware of. Datacoring replaces the vanilla tables with yours, and thus it causes your
    mod to be incompatible with anything that also replaces that same tables or depends on data of the replaced tables, if that data is not also present in your modded table.
    And so, "Datacoring" is something that should be avoided except when it's the only way to do something, like if you want to actually remove a row from a vanilla table.

    This warning is to notice you that you are, either intentionally or accidentally, datacoring a table. If it's accidentally, change the name of the reported table with
    another one. If it's intentionally, you can hide this message by going to the PackFile Settings ("Right-click the PackFile/Open…/Open PackFile Settings") and blacklisting
    this warning for this table there.


label_dependencies_cache_outdated = Dependencies Cache is outdated
label_dependencies_cache_could_not_be_loaded = Dependencies Cache could not be loaded

dependencies_cache_outdated_explanation = The dependencies cache is outdated and must be regenerated. This usually happens due to a game update, or due to someone modifying the game files.

    RPFM needs the dependencies cache up-to-date in order to provide diagnostics, table completions, table creations, etc… so it's important to keep it updated.

    To fix it, go to "Special Stuff/yourgame/Generate Dependencies Cache" and wait until it finish.

dependencies_cache_could_not_be_loaded_explanation = RPFM failed to load the dependencies cache. This can be caused by multiple reasons, for example:
    - RPFM being unable to read the game files due to another program locking them, or due to them being missing.
    - RPFM not being able to read the dependencies cache itself, or its folder.
    - Many more. Too many to count them.

    The error message returned is: {"{"}{"}"}

generate_dependencies_cache_are_you_sure = Do you want to generate the dependencies cache?

optimize_packfile_are_you_sure = <h3>Are you sure you want to optimize this PackFile?</h3>
    <p>
        Please, do a backup before using this if you're not sure, because I don't want complains about "I pressed this and my mod dissapeared!!!" again. What this does is:
        <ul>
            <li><b>Remove duplicated entries on DB tables</b> (unless the table is datacoring).</li>
            <li><b>Remove duplicated entries on LOC tables</b> (unless the table is datacoring).</li>
            <li><b>Remove rows unchanged from default row on DB tables</b> (unless the table is datacoring).</li>
            <li><b>Remove rows unchanged from default row on LOC tables</b> (unless the table is datacoring).</li>
            <li><b>Remove DB table entries unchanged from the vanilla or parent files</b> (unless the table is datacoring).</li>
            <li><b>Remove LOC entries unchanged from the vanilla or parent files</b> (unless the table is datacoring).</li>
            <li><b>Remove empty DB tables.</b></li>
            <li><b>Remove empty LOC files.</b></li>
            <li><b>Remove useless xml on map packs</b>, which are a byproduct of how bob exports map packs.</li>
            <li><b>Remove useless xml on prefabs</b>, which are a byproduct of how bob exports prefabs.</li>
            <li><b>Remove useless agf and model_statistics files</b>, which are a byproduct of how bob exports models.</li>
            <li><b>Remove unused/invalid variants and art sets from portrait settings files.</b></li>
            <li><b>Remove empty Portrait Settings files</b> (only the .bin files, .xml files are kept just in case you use selfie).</li>
        </ul>
        So again, are you sure you want to do it?
    </p>

animpack_view_instructions = <h3>How to use this view:</h3>
    <ul>
        <li><b>If you want to add stuff from the PackFile to the AnimPack</b>: double-click the files you want to add on the left panel.</li>
        <li><b>If you want to extract files from the AnimPack into the PackFile</b>: double-click the files you want to add on the right panel.</li>
        <li><b>If you want to delete files from the AnimPack</b>: select what you want to delete on the right panel, then hit delete.</li>
    </ul>

send_table_for_decoding = Send Table for Decoding
cancel = Cancel
ok = OK
send = Send
send_table_for_decoding_explanation = <p>You are about to send a table for being decoded by RPFM's author.</p>
    <p>Please, make sure the following data is correct before hitting send, and cancel if it's not:
        <ul>
            <li><b>Game selected</b>: {"{"}{"}"}.</li>
            <li><b>Table type to decode</b>: {"{"}{"}"}.</li>
        </ul>
        Is that correct? If so, hit send, and if nothing broke, the table should be sent in the background.
    </p>
    <p>PD: Please check for schema updates before sending a table. Most of the tables I've received since I enabled this
    were already decoded, meaning you guys had an outdated schema. I don't want to have to remove this due to being
    spammed with tables that don't need decoding, so please, only send a table if it's really not decoded in the latest schema.
    </p>


field_with_path_not_found_explanation = The data in the reported cell is supposed to contain a path/filename, but said path/filename has not been found in either this mod,
    any mods this mod depends on, or the vanilla files.

    Please make sure the value in the cell is an existing path. For cells that expect only a filename and not a full path, hover over their column header to know
    in what path the file is expected to be.

label_field_with_path_not_found = Path/File in field not found

settings_use_right_side_markers = Use Right-Side Markers**
tt_ui_table_use_right_side_markers_tip = Choose a side in the marker war. Join the Rights now!

settings_tab_paths = Paths
settings_tab_settings = Settings

settings_ui_table_colour_table_added_label = Added
settings_ui_table_colour_table_modified_label = Modified
settings_ui_table_colour_diagnostic_error_label = Error
settings_ui_table_colour_diagnostic_warning_label = Warning
settings_ui_table_colour_diagnostic_info_label = Info

settings_ui_table_colour_light_label = Light theme
settings_ui_table_colour_dark_label = Dark theme

settings_colour_added = Marker Colour for Added Cells (Light/Dark Theme):
settings_colour_modified = Marker Colour for Modified Cells (Light/Dark Theme):
settings_colour_error = Marker Colour for Error Cells (Light/Dark Theme):
settings_colour_warning = Marker Colour for Warning Cells (Light/Dark Theme):
settings_colour_info = Marker Colour for Info Cells (Light/Dark Theme):
tt_settings_colour_added = Background colour used to highlight newly added rows in tables. Left button is for the light theme, right is for the dark theme.
tt_settings_colour_modified = Background colour used to highlight modified rows in tables. Left button is for the light theme, right is for the dark theme.
tt_settings_colour_error = Background colour used to highlight cells with diagnostic errors. Left button is for the light theme, right is for the dark theme.
tt_settings_colour_warning = Background colour used to highlight cells with diagnostic warnings. Left button is for the light theme, right is for the dark theme.
tt_settings_colour_info = Background colour used to highlight cells with diagnostic info. Left button is for the light theme, right is for the dark theme.

label_incorrect_game_path = Incorrect Game Path:
incorrect_game_path_explanation = RPFM detected that the Game Path you set in the settings is incorrect.
    This path is needed for many, MANY features to work properly. So set it up properly.

generate_dependencies_cache_warn = No Assembly Kit found installed for this game, or the path for it is not correctly configured. This means RPFM will still try to generate the Dependencies Cache, but the diagnostics tool may generate a bunch of false positives.

are_you_sure_rename_db_folder = <p>You are trying to break the golden rule of DB Editing: <b>NEVER RENAME/MOVE THE TABLE FOLDERS</b>.</p>
    <p>Doing so will cause your game to either not load the mod correctly, or crash on boot.</p>

    <p>If you're doing this because someone told you to <i>rename the tables</i>, he/she/it meant the table files, not the table folders.</p>

    <p>The only reason why there is even a button in this dialog to <b>continue (Yes)</b> is for the very specific situation when you're trying to fix a table folder that someone else renamed.</p>
    <p>If that's not your case, <b>hit No or exit this dialog</b> and remember: <b>NEVER RENAME THE TABLE FOLDERS</b>.</p>

gen_loc_dependencies = Dependencies
context_menu_import = Import
dependencies_asskit_files = Assembly Kit Files
dependencies_game_files = Game Files
dependencies_parent_files = Parent Files
import_from_dependencies = Import from Dependencies
global_search_search_source = Search Source
global_search_source_packfile = Packfile
global_search_source_parent = Parent Files
global_search_source_game = Game Files
global_search_source_asskit = Assembly Kit Tables
menu_bar_tools = Tools
tools_faction_painter = Faction Painter
faction_painter_title = Faction Painter
banner = Banner
uniform = Uniform
primary = Primary
secondary = Secondary
tertiary = Tertiary
restore_initial_values = Restore Initial Values
restore_vanilla_values = Restore Vanilla Values
packed_file_name = PackedFile Name
tools_unit_editor = Unit Editor
unit_editor_title = Unit Editor

tools_ceo_builder = CEO Builder

settings_enable_esf_editor = Enable ESF/CCD/SAVE Editor
tt_settings_debug_enable_esf_editor = This setting allows you to enable the new ESF editor, but beware of issues.

settings_enable_unit_editor = Enable Unit Editor (EXPERIMENTAL)
tt_settings_debug_enable_unit_editor = This setting allows you to enable the new Unit editor (experimental), but beware of issues.

tools_unit_editor_main_tab_title = Unit Basic Info
tools_unit_editor_land_unit_tab_title = Land Combat
tools_unit_editor_variantmeshes_tab_title = Variant Mesh
tools_unit_editor_key_loc_data = Key & Loc Data
tools_unit_editor_requirements = Requirements
tools_unit_editor_campaign = Campaign
tools_unit_editor_ui = UI
tools_unit_editor_audio = Audio
tools_unit_battle_visibility = Battle Visibility
tools_unit_multiplayer = Multiplayer
tools_unit_extra_data = Extra Data
copy_unit = Copy Unit
generate_dependencies_cache_in_progress_message = Generating dependencies cache. This can take a while, please wait.
copy_unit_instructions = <p>Write the new unit's key in the input field, and hit accept. Also, note:</p>
    <ul>
        <li>Existing unit keys are not valid.</li>
        <li>Certain keys will be changed in the copied unit to match the unit key.</li>
    </ul>

copy_unit_new_unit_name = Unit Key
settings_disable_file_previews = Disable PackedFile Previews
tt_settings_disable_file_previews_tip = Check this to make RPFM always open PackedFiles as non-preview, so they'll not get closed when opening another PackedFile.
settings_clean_ui = Clean UI
tt_settings_clean_ui_tip = Check this to hide non-essential parts of the UI.
settings_single_pack_mode = Single Pack Mode
tt_settings_single_pack_mode_tip = Check this to only keep one Pack open at a time. Opening a Pack will close any already-open Pack first.
settings_global_search_collapse_results = Collapse Global Search Results
tt_settings_global_search_collapse_results_tip = Check this to show Global Search results collapsed by default, instead of expanding every file's matches automatically.
settings_global_search_auto_select_open_packs = Auto-select Open Packs in Global Search
tt_settings_global_search_auto_select_open_packs_tip = Check this to automatically select newly opened Packs as a Global Search source. Uncheck to leave them unselected until you pick them manually.
variant_editor_title = Variant Editor
variants_variant_filename = Variant Mesh FileName
variants_mesh_editor_title = Variant Mesh Editor
unit_variants_colours_title = Variant Colours
unit_variants_unit_card = Unit Card
unit_variants_colours_primary_colour = Primary Colour
unit_variants_colours_secondary_colour = Secondary Colour
unit_variants_colours_tertiary_colour = Tertiary Colour
faction_list_title = Factions (* means no specific faction)
unit_variants_colours_list_title = Colour Variants (Key)

context_menu_add_faction = Add Faction
context_menu_clone_faction = Clone Faction
context_menu_delete_faction = Delete Faction
context_menu_add_colour_variant = Add Colour Variant
context_menu_clone_colour_variant = Clone Colour Variant
context_menu_delete_colour_variant = Delete Colour Variant

new_faction_title = New/Clone Faction
new_faction_instructions = <p>Select the faction you want this unit to have a specific variant for. Also, note:</p>
    <ul>
        <li>Factions already selected for a Variant are not valid.</li>
    </ul>
new_faction_name = Faction

new_colour_variant_title = New/Clone Colour Variant
new_colour_variant_instructions = <p>Write the new colour variant key in the input field, and hit accept. Also, note:</p>
    <ul>
        <li>Existing colour variant keys are not valid.</li>
        <li>Key must be numeric.</li>
    </ul>

new_colour_variant_name = Colour Variant Key

line_counter = Rows On Filter / On Table: {"{"}{"}"} / {"{"}{"}"}
new_tip_tip = Message:
new_tip_path = Path:
new_tip_link = Link:
new_tip_dialog = New Message
tip_id = Id:
tip_link = Link:
new_tip = New Quick Note
tip_edit = Edit Quick Note
tip_delete = Delete Quick Note
toggle_quick_notes = Toggle Quick Notes
open_in_other_pane = Move to Other Pane
merge_panes = Merge Panes

debug_colour_light_label = Light Theme
debug_colour_dark_label = Dark Theme

debug_colour_local_tip_label = Local
debug_colour_remote_tip_label = Remote
banned_tables_warning = <p><b style="color:red;">WARNING: This table is actively check by the game, and changes to it will cause the game to crash. RPFM will not save any edit you make to it, and if you have it edited in your PackFile, it's recomended you delete it</b></p><p></p>
label_banned_table = Banned Table detected:
banned_table_explanation = Banned Tables are tables actively check by the game to ensure they haven't been altered. Altering them means your game will crash. Which means... there's not really an use for them on the modding side of things, other than being informative.
    RPFM can read these tables, but it will not save any editions made to them, and if you have one of them in your PackFile, it's better to just delete them to avoid crashes.

settings_check_message_updates_on_start = Check Message Updates on Start:
import_schema_patch = Import Schema Patch
import_schema_patch_title = Import Schema Patch
import_schema_patch_button = Import Patch
import_schema_patch_success = Patch imported correctly.
label_value_cannot_be_empty = Value Cannot be Empty:
value_cannot_be_empty_explanation = The value of this column cannot be empty. This basically means your game may crash if you leave a value of this column empty.
    If you think this is a false positive, feel free to submit a schema patch to fix it.

context_menu_find_references = Find References
gen_loc_references = References
reference_search_data_source = Data Source
reference_search_path = Path
reference_search_column_name = Column Name
reference_search_column_number = Column Index
reference_search_row_number = Row Index

view_toggle_references_panel = Toggle References Window

tt_settings_debug_clear_dependencies_cache_folder = Use this to clear the dependencies cache folder. In case you don't want RPFM to eat a lot of RAM.
settings_debug_clear_dependencies_cache_folder = Clear dependencies cache folder
context_menu_generate_missing_loc_data = Generate Loc Data
about_check_lua_autogen_updates = Check TW Autogen Updates
settings_check_lua_autogen_updates_on_start = Check TW Autogen Updates on Start
tt_about_check_lua_autogen_updates = Checks if there is any update available for the TW Autogen data. This helps in developing MyMods with lua scripts.
update_lua_autogen_checker = Update TW Autogen Checker
new_mymod_instructions = <p>Things to take into account before creating a new mod:</p>
    <ul>
    <li> Select the game you'll make the mod for.</li>
    <li> Pick an simple name (it shouldn't end in *.pack).</li>
    <li> If you want to use multiple words, use "_" instead of " ".</li>
    <li> You can't create a mod for a game that has no path set in the settings.</li>
    <li> Depending on the options selected when creating the MyMod,<br/> some extra files may be automatically added to the ignored lists.</li>
    </ul>

new_mymod_lua_support = Lua Support
new_mymod_git_support = Create Git Repository With GitIgnore
new_mymod_sublime_support = Create Sublime Text Project
new_mymod_vscode_support = Create VSCode Project
new_mymod_gitignore_contents = GitIgnore Contents:
new_mymod_pack_import_ignore_contents = Files Ignored on Import:
new_mymod_gitignore_same_as_files_ignored_on_import = Same as files ignored on import
mymod_error_spaces_on_name = Error: Mod name cannot contain spaces.
new_mymod_pack_import_ignore_contents_placeholder = Relative paths, one per line.
new_mymod_gitignore_contents_placeholder = Paths ignored by git, one per line.
global_search_search_placeholder = Search
global_search_replace_placeholder = Replace

github_link = Open RPFM Github's Page
discord_link = Open "The Modding Den" discord channel
open_manual = Open RPFM Manual
patreon_link = Support me on Patreon
reload_style_sheet = Reload StyleSheets

portrait_settings_head_camera_settings_title = Head Camera
portrait_settings_body_camera_settings_title = Body Camera
portrait_settings_variants_title = Variants
portrait_settings_head_z = Z:
portrait_settings_head_y = Y:
portrait_settings_head_yaw = Yaw:
portrait_settings_head_pitch = Pitch:
portrait_settings_head_distance = Distance:
portrait_settings_head_theta = Theta:
portrait_settings_head_phi = Phi:
portrait_settings_head_fov = Field of View:
portrait_settings_head_skeleton_node = Skeleton Node:
portrait_settings_body_z = Z:
portrait_settings_body_y = Y:
portrait_settings_body_yaw = Yaw:
portrait_settings_body_pitch = Pitch:
portrait_settings_body_fov = Field of View:
portrait_settings_body_skeleton_node = Skeleton Node:
portrait_settings_file_diffuse_label = Diffuse:
portrait_settings_file_mask_1_label = Mask 1:
portrait_settings_file_mask_2_label = Mask 2:
portrait_settings_file_mask_3_label = Mask 3:
portrait_settings_season_label = Season:
portrait_settings_level_label = Level:
portrait_settings_age_label = Age:
portrait_settings_politician_label = Politician:
portrait_settings_faction_leader_label = Faction Leader:

context_menu_clone = Clone
portrait_settings_filter = Filter

portrait_settings_list_id_error = That ID already exists.
portrait_settings_id = Id
portrait_settings_id_title = Edit ID

## Group Formations
group_formations_filter = Filter
group_formations_unit_count = Units per Block:
group_formations_unit_count_tip = Units assumed on each block when drawing the formation. Blocks with a maximum amount of units use that maximum if it's lower.
group_formations_fit = Fit the Formation in the View
group_formations_grid_step = Grid:
group_formations_grid_step_tip = Size of the grid in meters. Moved blocks snap their offsets to it.
group_formations_canvas_hint = Drag blocks to move them. Shift+drag from a block to another to make the second one its parent. Drag on empty space to select several blocks. Right-click for more actions. Middle-drag to pan, wheel to zoom.
group_formations_front = Front
group_formations_canvas_span = {"{"}{"}"}: Span
group_formations_formation_title = Formation
group_formations_name = Name:
group_formations_ai_priority = AI Priority:
group_formations_uk_2 = Unknown 2:
group_formations_ai_purpose_title = AI Purpose
group_formations_min_unit_category_title = Minimum Unit Category Percentages
group_formations_subcultures_title = Supported Subcultures
group_formations_factions_title = Supported Factions
group_formations_container_title = Container
group_formations_parent = Parent:
group_formations_parent_none = None (Absolute)
group_formations_position_x = Position X:
group_formations_position_y = Position Y:
group_formations_offset_x = Offset X:
group_formations_offset_y = Offset Y:
group_formations_block_priority = Block Priority:
group_formations_arrangement = Arrangement:
group_formations_spacing = Spacing Between Units:
group_formations_crescent_y_offset = Crescent Y Offset:
group_formations_minimum_threshold = Minimum Units:
group_formations_maximum_threshold = Maximum Units:
group_formations_unlimited = Unlimited
group_formations_entity_preferences_title = Entity Preferences
group_formations_span_title = Span Members
group_formations_column_category = Category
group_formations_column_percentage = Percentage
group_formations_column_priority = Priority
group_formations_column_entity = Entity
group_formations_column_weight = Weight
group_formations_column_uk_1 = Unknown 1
group_formations_column_entity_class = Entity Class
group_formations_block_absolute = {"{"}{"}"} - Absolute
group_formations_block_relative = {"{"}{"}"} - Relative to {"{"}{"}"} ({"{"}{"}"}, {"{"}{"}"})
group_formations_block_span = {"{"}{"}"} - Span over {"{"}{"}"}
group_formations_add_formation = Add Formation
group_formations_clone_formation = Clone Formation
group_formations_delete_formation = Delete Formation
group_formations_add_absolute = Add Absolute Block
group_formations_add_relative = Add Block Relative to the Selected One
group_formations_add_span = Add Span over the Selected Blocks
group_formations_delete_block = Delete Selected Blocks
group_formations_delete_subtree = Delete Block and its Children
group_formations_undo = Undo
group_formations_redo = Redo
group_formations_add_item = Add
group_formations_remove_item = Remove

move_field_up = Move Field Up
move_field_down = Move Field Down
move_field_left = Move Field Left
move_field_right = Move Field Right
delete_field = Delete Field
load_definition = Load Definition
delete_definition = Delete Definition

label_invalid_art_set_id = Invalid Art Set Id
label_invalid_variant_filename = Invalid Variant Filename
label_file_diffuse_not_found_for_variant = File Diffuse not found for Variant
label_file_mask_1_not_found_for_variant = File Mask 1 not found for Variant
label_file_mask_2_not_found_for_variant = File Mask 2 not found for Variant
label_file_mask_3_not_found_for_variant = File Mask 3 not found for Variant
label_datacored_portrait_settings = Datacored Portrait Settings file
label_group_formations_duplicate_formation_name = Group Formations: Duplicated Formation Name
label_group_formations_no_absolute_block = Group Formations: Formation without Absolute Block
label_group_formations_duplicate_block_id = Group Formations: Duplicated Block Id
label_group_formations_missing_reference = Group Formations: Reference to Missing Block
label_group_formations_forward_reference = Group Formations: Reference to Later Block
label_group_formations_reference_cycle = Group Formations: Blocks Referencing Each Other in a Loop
label_group_formations_empty_span = Group Formations: Empty Span
label_group_formations_invalid_thresholds = Group Formations: Minimum Units above Maximum
label_group_formations_no_entity_preferences = Group Formations: Block without Entity Preferences
group_formations_duplicate_formation_name_explanation = Another formation in the file has the same name. The game may pick any of them when looking for it by name.
group_formations_no_absolute_block_explanation = The formation has no absolute block, so none of its blocks can be positioned.
group_formations_duplicate_block_id_explanation = More than one block of the formation uses the same id, so references to it are ambiguous.
group_formations_missing_reference_explanation = A block is positioned relative to, or spans, a block that doesn't exist in the formation.
group_formations_forward_reference_explanation = A block references a block defined after it. Vanilla files never do this, so the game may not support it.
group_formations_reference_cycle_explanation = Some blocks depend on each other's position in a loop, so none of them can be positioned.
group_formations_empty_span_explanation = A span has no members, so it has no position and blocks positioned relative to it can't be placed.
group_formations_invalid_thresholds_explanation = A block's minimum amount of units is above its maximum, so it can never be filled correctly.
group_formations_no_entity_preferences_explanation = A block has no entity preferences, so no unit can be placed in it.

invalid_art_set_id_explanation = You have an Art Set Id in a Portrait Settings file that doesn't exists in the 'campaign_character_arts' table.

    This may be a typo, or an unused art set id... but it's usually a typo.

invalid_variant_filename_explanation = You have an Art Set Id containing a Variant Filename in a Portrait Settings file that doesn't exists in the 'variants' table.

    This may be a typo, or an unused variant filename... but it's usually a typo.

file_diffuse_not_found_for_variant_explanation = You have a diffuse path (the path to the file used for a 2D Portrait) on a Portrait Settings file pointing to a non-existant file.

    This causes units to use default portraits.

file_mask_1_not_found_for_variant_explanation = You have a file mask 1 path on a Portrait Settings file pointing to a non-existant file.
file_mask_2_not_found_for_variant_explanation = You have a file mask 2 path on a Portrait Settings file pointing to a non-existant file.
file_mask_3_not_found_for_variant_explanation = You have a file mask 3 path on a Portrait Settings file pointing to a non-existant file.

datacored_portrait_settings_explanation = You're overwriting/datacoring a Portrait Settings file.

    99% of the time you DO NOT WANT TO DO THIS, because if you do it you may cause units everywhere to not have portrait icons/image.

    Usually you just need to create a Portrait Settings file only for your units, not overwriting the vanilla ones.

new_portrait_settings_file = New Portrait Settings file
new_portrait_settings_copy_column = Copy values?
new_portrait_settings_copy_from_column = Copy values from this entry
new_portrait_settings_copy_to_column = Copy values to this entry

live_export_success = Script and UI folders exported correctly.
include_base_folder_on_add_from_folder = Include Parent Folder when Adding a Folder
settings_include_base_folder_on_add_from_folder = With this enabled, when using "Add From Folder" the selected folder will be added, with all its contents inside it. If this is disabled, only the contents will be added.
delete_empty_folders_on_delete = Delete empty folders after moving/deleting its contents
settings_delete_empty_folders_on_delete = If this is enabled, after certain operations that left empty folders, said folders will be automatically removed.
schema_patch_submitted_with_empty_explanation = Patch not submitted because the explanation was empty.
diagnostics_check_ak_only_refs = Check AK Only References (may trigger false positives)
title_changes_detected_in_dark_theme_config = Changes detected in dark Theme StyleSheet
message_changes_detected_in_dark_theme_config = <p>You see this message because RPFM just got updated and, either the update contains changes for the dark theme, or you made custom changes to the dark-theme-custom.qss file at some point.</p>
    <p>If you didn't edit the file dark-theme-custom.qss, press Yes to import the updated dark theme. If you changed said file with your custom theme, press No and manually import the changes you want from dark-theme.qss to dark-theme-custom.qss.</p>

pack_map = Pack Map
tile_maps = Tile Maps
tiles = Tiles
special_stuff_pack_map = Pack Map

ignore_parent_folder = Ignore Parent Folder
ignore_parent_folder_field = Ignore Field for Parent Folder
ignore_file = Ignore File
ignore_file_field = Ignore Field for File
ignore_diagnostic_for_parent_folder = Ignore Diagnostic for Parent Folder
ignore_diagnostic_for_parent_folder_field = Ignore Diagnostic in Field for Parent Folder
ignore_diagnostic_for_file = Ignore Diagnostic for File
ignore_diagnostic_for_file_field = Ignore Diagnostic in Field for File
ignore_diagnostic_for_pack = Ignore Diagnostic for Pack

autosave_folder_size_warning = <p>Your autosave folder has surpassed 25GB of autosaves.</p>
    <p>This message is a reminder of it, so you don't wonder where all those GB went. If you want to delete the existing autosaves, go to <i>PackFile/Settings</i> and hit the <b>Clear Autosaves Folder</b>.</p>
    <p>This is a one-time message. It'll not appear again until you get the autosaves folder under 25GB again, and past 25GB again.</p>

portrait_settings_file_name = Filename
table_filter_use_regex = Use Regex
settings_enable_lookups = Enable Lookups**

context_menu_profiles_apply = Apply Profile
context_menu_profiles_delete = Delete Profile
context_menu_profiles_create = New Profile
context_menu_profiles_set_as_default = Set Profile as Default
new_profile_title = New Profile
new_profile_instructions = Just pick a name. If there is already a profile with said name for this table, it'll be overwritten.
new_profile_placeholder_text = Name.
new_profile_no_name_error = What part of "Just pick a name" did you not understand?

global_search_all_common = All (common)
global_search_atlas = Atlas

unit_variant_name = Name:
unit_variant_details_title = Details
unit_variant_variants_title = Variants
unit_variant_filter = Filter
unit_variant_mesh_file = Mesh File:
unit_variant_texture_folder = Texture Folder:
unit_variant_unknown_value = Unknown Value:
unit_variant_id = Id:

unit_variant_new_category_title = New/Clone Category
about_check_empire_and_napoleon_ak_updates = Check Old AK (Empire/Napoleon) Updates
update_old_ak_autogen_checker = Update Old AK (Empire/Napoleon) Checker
old_ak_no_update = <h4>No new Old AK updates available</h4> <p>More luck next time :)</p>
old_ak_new_update = <h4>New Old AK update available</h4> <p>Do you want to update the Old AK data?</p>
update_no_local_old_ak = <p>No local Old AK (Empire/Napoleon) data found. Do you want to download the latest one?</p>
old_ak_update_success = <h4>Old AK Data updated.</h4><p>You can continue using RPFM now, but remember to regenerate the dependencies cache for Empire and Napoleon, so the Old AK data is added to it.</p>
portrait_settings_file_icon_label = Icons
settings_enable_icons = Enable Icons**

context_menu_patch_column = Patch Column
new_column_patch_dialog = Column Patcher
column_patch_instructions = <p>This allows you to make a patch for the currently selected column. What each option does:</p>
    <ul>
        <li><b>Is Key</b>: The column will be treated like a key column.</li>
        <li><b>Default Value</b>: If set, this value will be used as default when creating new rows.</li>
        <li><b>Is File</b>: Check it if the column is meant to be referencing a file (NOT A FOLDER), either its name or its full path.</li>
        <li><b>File Relative Path</b>: If the column is meant to be referencing a file (NOT A FOLDER) and it doesn't contain the full path, put the path here, replacing whatever is in the column with %. <br/>For example, if the column is a file name without extension, put "path/to/file/%.extension</li>
        <li><b>Reference Data</b>: If the column is meant to reference another table's column, put here the table name without the "_tables" ending and the column name, separated with ";". <br/>For example, "abilities;key" for a column referencing the table "abilities", and the column "key".</li>
        <li><b>Lookup Columns</b>: List of column names, separated with ";", which will be shown as lookups in each cell. Only works on columns referencing other tables (valid values: columns on the other table or loc columns dependant on the other table), <br/>or on key columnns on single-key tables (valid values: columns on this table or loc columns dependant on this table).</li>
        <li><b>Cannot Be Empty</b>: If empty values should be marked as errors in diagnostics.</li>
        <li><b>Unused</b>: The column is not used in the game selected and can be automatically hidden if set to be hidden in the settings.</li>
        <li><b>Is Numeric Value</b>: If the column has I64, OptionalI64, or one of the String types, but it's referenced by I32 values (aka any value other than a I32 number will cause problems), it should have this checked. It'll force the column to behave like an I32 column.</li>
        <li><b>Description</b>: Text that can be added to the column description that appears on a tooltip when you hover over the column title.</li>
    </ul>

    <p>If you think a patch can improve RPFM's usability for everyone, feel free to share it with the tool's author so it can be distributed in a schema update.</p>
    <p>NOTE: Lookups pointing to non-loc fields of the same table will NOT update their values when their source value is updated.</p>

is_key = Is Key
default_value = Default Value
is_filename = Is File
filename_relative_path = File Relative Path
is_reference = Reference Data
lookup = Lookup Columns
not_empty = Cannot Be Empty
description = Description
patch_success = Patch saved correctly. It'll be used from the next time you restart RPFM onwards.

column_tooltip_lookup_remote = This column fetch lookup values from the following tables and columns (or simply columns if they're a loc directly related with this table), or their loc values:
column_tooltip_lookup_local = This column fetch lookup values from the following columns of this table, or their loc values:

anim_fragment_version = Version
anim_fragment_subversion = Subversion
anim_fragment_min_id = Min Id
anim_fragment_max_id = Max Id
anim_fragment_skeleton_name = Skeleton Name
anim_fragment_table_name = Table Name
anim_fragment_mount_table_name = Mount Table Name
anim_fragment_unmount_table_name = Unmount Table Name
anim_fragment_locomotion_graph = Locomotion Graph
anim_fragment_is_simple_flight = Is Simple Flight
anim_fragment_is_new_cavalry_tech = Is New Cavalry Tech

anim_fragment_battle_skeleton_name = Skeleton Name
anim_fragment_battle_table_name = Table Name
anim_fragment_battle_mount_table_name = Mount Table Name
anim_fragment_battle_unmount_table_name = Unmount Table Name
anim_fragment_battle_locomotion_graph = Locomotion Graph
anim_fragment_battle_file_path = File Path
anim_fragment_battle_meta_file_path = Meta File Path
anim_fragment_battle_snd_file_path = Snd File Path
anim_fragment_battle_filename = Filename
anim_fragment_battle_metadata = Metadata
anim_fragment_battle_metadata_sound = Metadata Sound
anim_fragment_battle_skeleton_type = Skeleton Type
anim_fragment_battle_uk_4 = Uk4

label_locomotion_graph_path_not_found = Locomotion Graph not found
label_file_path_not_found = File Path not found
label_meta_file_path_not_found = Meta File Path not found
label_snd_file_path_not_found = Snd File Path not found

tools_translator = Translator
translator_title = Translator
translator_info_title = Info
translator_original_value_title = Original Value
translator_translated_value_title = Translated Value
translator_info = How does it work? It's simple:<ul>
        <li>Select the row you want to translate, and write in the lower text field the translation.</li>
        <li>To save the translation for a line, just select another line to translate, or use the "Move Up" or "Move Down" (or Ctrl+Up and Ctrl+Down) buttons.</li>
        <li>By default, the view only shows lines that need to be translated or revised (due to the original mod changing them). You can show the hidden entries by tweaking the filters.</li>
        <li>If you want to import an already translated mod, open the original mod in RPFM, open the translator, click in "Import from translated Pack", and select the translation pack.</li>
        <li>Once done, RPFM will save the translation to both, a .loc file in the open pack, and a json file on "RPFM's config folder/translations_local". That file is used to keep track of changes when the translation gets updated (like after the original mod gets an update).</li>
        <li>Once you're done, if you think this translation would be useful for others, feel free to contribute the translation (as in the json file from the config folder) to the <a href="https://github.com/Frodo45127/total_war_translation_hub">Total War Translation Hub</a>.</li>
    </ul>
translator_move_selection_up = Move up
translator_move_selection_down = Move down
translator_copy_from_source = Copy from source
translator_clear_translation = Clear translation
translator_import_from_translated_pack = Import from translated Pack
translator_batch_translate = Auto-translate all outdated lines
translator_batch_translate_deepl = Auto-translate all outdated with DeepL
translator_batch_translate_ai = Auto-translate all outdated with AI
translator_batch_translate_google = Auto-translate all outdated with Google Translate
translator_batch_translate_overwrite = Overwrite existing outdated translations
translator_batch_cancel = Cancel
translator_batch_progress = Processed {"{"}{"}"} of {"{"}{"}"} lines...
translator_batch_results_title = Batch auto-translation results
translator_batch_results = Translated: {"{"}{"}"}<br/>Failed: {"{"}{"}"}<br/>Not processed (cancelled): {"{"}{"}"}
translator_batch_deepl_glossary = Preparing the DeepL glossary...
translator_batch_results_deepl_glossary_failed = <br/><br/>The glossary couldn't be stored in DeepL, so it was sent as a hint instead: {"{"}{"}"}
translator_batch_results_failed = <br/><br/>Failed lines keep their previous state. Click "Show Details..." to see them, with the reason each one failed.
translator_language = Target language:
translator_source_language = Source language:
translator_source_language_dialog_title = Translation source
translator_source_language_dialog_label = Pick the language you are translating from:
translator_vanilla_source_title = Vanilla texts for the source language
translator_vanilla_source_missing = RPFM couldn't find the {"{"}{"}"} texts of the game, so lines unchanged from vanilla will not be auto-translated.<br/><br/>
    To get them, change the game's language to {"{"}{"}"} in Steam (Properties → General → Language), wait for Steam to download it, then open the Translator again with {"{"}{"}"} as source language. RPFM will save those texts, so you can switch the game back to your language afterwards.
translator_vanilla_source_generated = The vanilla {"{"}{"}"} texts have been saved. You can now switch the game back to your language in Steam and open the Translator again.
translator_version = Format version:
translator_version_tooltip = On-disk file format version. v0 is the legacy format (compatible with older tooling); v1 is the current format, with the source language, authors, glossary and the auto-translated flag. Only v1 supports sources other than English. Changing this will rewrite the file in the chosen format on save.
translator_version_0 = 0 (legacy)
translator_version_1 = 1 (current)
translator_authors = Authors:
translator_authors_tooltip = Comma-separated list of translators contributing to this translation.
translator_authors_unsupported = The authors need format version 1. The legacy format can't store them.
translator_glossary_title = Glossary
translator_glossary_toggle = Glossary
translator_glossary_toggle_tooltip = Show/hide the glossary: preferred translations for specific terms, used as a hint by DeepL and AI translations. Google Translate doesn't support it.
translator_glossary_unsupported = The glossary needs format version 1. The legacy format can't store it.
translator_glossary_hide = Hide the glossary
translator_use_deepl_glossary = Use a DeepL glossary. When enabled, DeepL translations store the glossary in your DeepL account (one per Pack and language pair, updated when the glossary changes), so DeepL enforces its terms. When disabled, the glossary is only sent as a hint.
translator_glossary_source = Source term
translator_glossary_translation = Translation
translator_submit_to_hub = Submit to the Translation Hub
translator_submit_to_hub_tooltip = Save this translation and submit it to the Translation Hub as a pull request, so everyone can use it. Needs a GitHub account.
translator_submit_title = Submit to the Translation Hub
translator_submit_intro = RPFM will open a pull request on the Translation Hub with this translation, or update the one you already opened for it.
translator_submit_summary = <b>Game:</b> {"{"}{"}"}<br/><b>Pack:</b> {"{"}{"}"}<br/><b>Languages:</b> {"{"}{"}"} -> {"{"}{"}"}<br/><b>Format version:</b> {"{"}{"}"}<br/><b>Translated lines:</b> {"{"}{"}"} of {"{"}{"}"}
translator_submit_pending_warning = {"{"}{"}"} lines still need translating. Players will see them in the original language.
translator_submit_auto_warning = {"{"}{"}"} lines were auto-translated and haven't been reviewed yet.
translator_submit_authors_placeholder = Your name, so you get credited (comma-separated for several)
translator_submit = Submit
translator_submit_progress = Submitting the translation. Large translations can take a few minutes...
translator_submit_created = The pull request with your translation has been opened. The Translation Hub's maintainer will review it.
translator_submit_updated = Your open pull request for this translation has been updated.
translator_submit_open = Open pull request
translator_submit_sign_in_failed = GitHub keeps rejecting the sign-in. Please, sign out and in again from the settings.
translator_help_toggle = Help
translator_help_toggle_tooltip = Show/hide the quick start instructions.
translator_preview_toggle = Preview
translator_preview_toggle_tooltip = Show/hide the formatted (in-game style) preview of the source and translated text.
translator_behavior_toggle = Auto-translate settings
translator_behavior_toggle_tooltip = Show/hide the settings for the auto-translation that runs when a row is selected.

updater_title = Update Manager
updater_info_title = Info
updater_info = <p>This is the central update manager for Rusted Packfile Manager. What each button means:</p>
    <ul>
        <li>
            <b>Program Updates</b>: Updates to the program itself. After updating it, you can click it again to restart into the updated program. Some notes on these updates:<ul>
                <li>To see the changes, after updating you can <a href='file:///{"{"}{"}"}'>click here</a> or you can open the CHANGELOG.md file in RPFM's folder.</li>
                <li>Note that there are two update channels: beta and stable. <b>You're currently on the {"{"}{"}"} channel</b>. You can change the channel in the settings.</li>
                <li>If you select "Stable" channel and you're in a beta, the latest Stable will be always shown as an available update, EVEN IF IT'S OLDER THAN YOUR BETA. This is to allow rollbacks. So if you want to use betas, make sure to select the "Beta" channel.</li>
            </ul>
        </li>
        <li><b>Schema Updates</b>: These files are required to make RPFM able to open tables. Basically, if there's an update of this, download it.</li>
        <li><b>Lua Autogen Updates</b>: This is for MyMods and Scripting. When creating MyMods, RPFM can create projects for VSCode and Sublime Text automatically. If you have this up-to-date, RPFM will configure said projects so you have linting and autocompletion for Lua Scripts in said projects out of the box.</li>
        <li><b>Old AK Updates</b>: This is for Empire and Napoleon modders. If you mod these games, download it, then regenerate the Dependencies Cache for those two games. RPFM usually uses the Assembly Kit as part of the Dependencies Cache, for... many features. Empire and Napoleon don't have AK's per-se, but CA released a long time ago their tables to the public. This download said tables so RPFM can "fake" an Assembly Kit for them, and enable the same features the rest of the games have.</li>
    </ul>

updater_update_schemas = Schema Updates:
updater_update_program = Program Updates:
updater_update_twautogen = Lua Autogen Updates:
updater_update_old_ak = Old AK Updates:
updater_update_schemas_checking = Checking, pls wait...
updater_update_program_checking = Checking, pls wait...
updater_update_twautogen_checking = Checking, pls wait...
updater_update_old_ak_checking = Checking, pls wait...

updater_update_program_available = Update {"{"}{"}"} available!
updater_update_program_no_updates = No updates found.

updater_update_schemas_available = Update available!
updater_update_schemas_no_updates = No update found.

updater_update_twautogen_available = Update available!
updater_update_twautogen_no_updates = No update found.

updater_update_old_ak_available = Update available!
updater_update_old_ak_no_updates = No update found.

updater_update_program_error = Error updating RPFM.
updater_update_program_updated = RPFM updated! Click here to restart it.

updater_update_schemas_error = Error updating schemas.
updater_update_schemas_updated = Schemas updated!

updater_update_twautogen_error = Error updating Lua Autogen.
updater_update_twautogen_updated = Lua Autogen updated!

updater_update_old_ak_error = Error updating Old AK.
updater_update_old_ak_updated = Old AK updated!

settings_check_old_ak_updates_on_start = Check Old AK (Empire & Napoleon) Updates

updater_update_program_updating = Updating, pls wait...
updater_update_schemas_updating = Updating, pls wait...
updater_update_twautogen_updating = Updating, pls wait...
updater_update_old_ak_updating = Updating, pls wait...
special_stuff_build_starpos = Build Startpos
special_stuff_extract_startpos = Extract Startpos Tables
special_stuff_extract_startpos_none = No startpos in the Pack
extract_startpos_in_progress_message = Extracting the tables of the startpos...
special_stuff_keep_startpos_campaign = Keep Only One Campaign in Startpos Tables
special_stuff_keep_startpos_campaign_none = No campaign in the startpos tables of the open Packs
are_you_sure_keep_startpos_campaign = This removes the rows of the Pack's startpos tables that don't belong to the selected campaign (as the Assembly Kit does before building a startpos), and deletes the tables left empty. Continue?
generate_starpos = Generate with RPFM (Experimental)
generate_starpos_in_progress_message = Generating the startpos. This may take a few seconds...
startpos_validation_in_progress_message = Checking the startpos tables...
startpos_validation_errors = The startpos tables have errors that would make the build fail or hang. Fix them, then try again:
startpos_validation_warnings = The startpos tables have problems the game works around by dropping the affected rows or values (see the details). Build the startpos anyway?
special_stuff_build_ceo = Build CEOs
games_closed = Hit this when the game is closed
build_starpos = Build Startpos
build_starpos_instructions = <p>Instructions:</p>
    <ul>
        <li>This has only been tested under windows. No idea if it works on linux builds.
        <li>You need to have all the relevant star_pos_*** tables in your Pack. If you don't have them, either create them or add them from the Assembly Kit, then try this again.</li>
        <li>You need to also have the campaigns table, and the "db/victory_objectives.txt" file in the Pack.</li>
        <li>You need to have your Pack saved in the /data folder of the game. If it's a new Pack or it's not in /data, save it and then try this again.</li>
        <li>You need to have the game folder configured correctly. If you don't have it... you know the deal.</li>
        <li>Select the campaign you want to build the startpos for.</li>
        <li>Hit the <b>Build Startpos</b> button. If nothing fails, the game will launch (you may need to hit play in the launcher), then autoclose shortly after.</li>
        <li>Once the game has closed, hit the <b>Hit this when the game is closed</b> button. That's all. After that, the new startpos should be in your Pack.</li>
        <li>Only enable <b>Process HLP and SPD data</b> if you're creating a new campaign map. That option directs the game's exe to generate the hlp_data.esf and spd_data.esf files,</br>
            which are part of a campaign map's pathfinding. <b>Takes like between 10 and 30 minutes</b>. You'll only need to make these if you are making a new campaign map.</li>
    </ul>

    <p>Games where this is confirmed to work:</p>
    <ul>
        <li>Pharaoh Dynasties.</li>
        <li>Pharaoh.</li>
        <li>Warhammer 3.</li>
        <li>Troy.</li>
        <li>Three Kingdoms (this one will start the game, close it, then start it again, then close it again).</li>
        <li>Warhammer 2.</li>
        <li>Thrones of Britannia.</li>
        <li>Attila.</li>
        <li>Rome 2.</li>
        <li>Shogun 2.</li>
    </ul>
    <p>If it's not on this list, it has not been tested and may work... or not, so report any issue you see if you use it. If it says "partially, it means I did some limited testing on it and it works, but may still contain bugs, so if you use it and something doesn't work, report it.</p>

    <p>Attila only: tick <b>Generate with RPFM</b> to build the startpos with RPFM instead of the game. It's faster and doesn't need the Pack in /data, but it's experimental: test the result in game.</p>

build_ceo = Build CEO
build_ceo_instructions = <p>Instructions:</p>
    <ul>
        <li>Tested only under Windows.</li>
        <li>Have your Assembly Kit path configured correctly in Settings.</li>
        <li>Import all of the necessary CEO files from the Assembly Kit dependencies within RPFM.</li>
        <li>CEO tables must be under the <b>ceo_db/</b> folder of the pack. Tables under <b>db/</b> are ignored by the build.</li>
        <li>Make any changes, then hit the <b>Build CEO</b> button. This will open BOB — BOB will close if the build is successful, and stay open if there is an error in your CEOs.</li>
        <li>Once that is done, hit <b>Import CCD</b> and it will import <b>ceo_data.ccd</b> into the <b>campaigns/</b> folder.</li>
    </ul>

build_ceo_import = Import CCD
build_ceo_done = BOB Done - Import CCD


campaign_id = Campaign ID:
process_hlp_spd_data = Process HLP and SPD data
process_hlp_data = Process HLP data

ignore_game_files_in_ak = Ignore Game Files in Assembly Kit
settings_ignore_game_files_in_ak = When generating the dependencies cache, ignore files from the Assembly Kit that are present in the game files. Reduces RAM usage and makes RPFM load faster, but you loose read/import access to about 900 files.

settings_ui_table_use_old_column_order_for_tsv_label = Put Key Columns First on TSV-Exported Tables

special_stuff_update_anim_ids = Update Anim Ids
update_anim_ids = Update Anim Ids
update_anim_ids_instructions = <p>This allows you to update the Anim Ids of all AnimFragments contained within a Pack (including those inside AnimPacks), by applying an offset to all Anim Ids starting from a specific Id.</p>
    <p>The offset can be negative, in case you fuck it up and need to reduce it. And as I said, this applies to all files, even inside AnimPacks.</p>
    <p>If you have a pack with only a few AnimFragments that need updates and others that are already updated, <b>DO NOT USE THIS OR YOU'LL BREAK THE ALREADY UPDATED ONES</b>. Update them manually using "Rewrite Selection".</p>


starting_id = Starting ID:
offset = Offset:
instructions = Instructions

enable_multifolder_filepicker = Enable Multi-Folder FilePicker
settings_enable_multifolder_filepicker = This replace the System File-Picker that appears when using "Add from Folder" with a generic Qt FilePicker that allows importing multiple folders at once.
settings_add_rpfm_to_runcher_tools = Add RPFM as a Tool in Runcher
add_rpfm_to_runcher_tools_success = RPFM added correctly as a Tool in Runcher. You may need to restart Runcher for it to find the added Tool.
settings_paths_secondary = Secondary Folder
settings_paths_secondary_ph = Secondary folder you set in Runcher or any launcher that supports a similar feature.
open_from_secondary = Open From Secondary

diagnostics_hint = Hover the diagnostics for more info.
filter_variant_source = Source
filter_variant_lookup = Lookup
filter_variant_both = Both

filter_bar_placeholder = Type a filter and press Enter (e.g. column:value)
filter_bar_add_chip = Add the typed text as a new filter chip
filter_bar_settings = Filter settings
filter_bar_help = Filter syntax help
filter_help_title = Filter syntax
filter_help_body = <p>Type a filter in the input field and press <b>Enter</b> (or the <b>+</b> button) to turn it into a removable chip.</p>
    <p>Grammar (everything after the value is optional):</p>
    <pre>[!] [column:]value [/i] [/r] [/s] [/n] [/source|/lookup|/both] [@group]</pre>
    <p><b>Examples</b></p>
    <ul>
    <li><code>ork</code> — match the text "ork" in any column (case-insensitive regex)</li>
    <li><code>faction:ork</code> — match only in the "Faction" column</li>
    <li><code>!faction:ork</code> — exclude rows where Faction contains "ork"</li>
    <li><code>cost:^1\d+$ /s</code> — case-sensitive regex on Cost</li>
    <li><code>name:foo /n</code> — match literal "foo", no regex</li>
    <li><code>name:dwarf /lookup</code> — match the lookup-resolved value, not the raw</li>
    <li><code>faction:ork @1</code> — assigns this chip to group 1</li>
    <li><code>cost:&gt;100</code> — numeric comparison: Cost greater than 100</li>
    <li><code>cost:&lt;=50</code> — numeric comparison: Cost less than or equal to 50</li>
    </ul>
    <p><b>Numeric comparisons</b>: on number columns the value may start with <code>&gt;</code>, <code>&lt;</code>, <code>&gt;=</code>, <code>&lt;=</code>, <code>=</code> or <code>!=</code> followed by a number (e.g. <code>&gt;1</code>, <code>=5</code>, <code>!=0</code>). The chip then keeps only rows whose value satisfies the comparison.</p>
    <p><b>Groups</b>: chips with the same <code>@N</code> are AND-combined; different groups are OR-combined. By default new chips get their own group (OR); enable "New filter chips join the previous group by default" in Settings to have them AND with the last chip instead.</p>
    <p>You can also fine-tune any chip's flags through its <b>gear</b> button after creating it.</p>
filter_chip_remove = Remove this filter
filter_chip_options = Filter options
filter_chip_not = Negate (NOT)
filter_chip_regex = Use regex
filter_chip_case_sensitive = Case sensitive
filter_chip_show_blank = Blank cells only
filter_chip_show_edited = Edited cells only
filter_chip_variant_source = Match source
filter_chip_variant_lookup = Match lookup
filter_chip_variant_both = Match both
filter_chip_group_label = Group
filter_chip_column_any = Any
filter_group_and = AND
filter_group_or = OR
filter_by_this_column = Filter by this column...
columns_popover_title = Columns
columns_popover_search = Search columns...
columns_popover_hide = Hide
columns_popover_freeze = Freeze
columns_popover_show_all = Show all
columns_popover_hide_all = Hide all
columns_popover_open = Manage columns
columns_popover_move_up = Move column up
columns_popover_move_down = Move column down

table_search_search_placeholder = Search...
table_search_replace_placeholder = Replace with...
table_search_all_columns = All columns
table_search_case_sensitive = Case sensitive
table_search_regex = Use regex
table_search_search = Search
table_search_prev_match = Previous match
table_search_next_match = Next match
table_search_replace = Replace
table_search_replace_all = Replace all
table_search_close = Close search
table_search_no_matches = No matches found.
table_search_matches_filter = {"{"}{"}"} in current filter ({"{"}{"}"} in total)
table_search_matches_position = {"{"}{"}"} of {"{"}{"}"} in current filter ({"{"}{"}"} in total)

settings_ui_show_table_toolbar_label = Show table action toolbar
tt_settings_ui_show_table_toolbar_tip = Show a toolbar at the top of each table view exposing the right-click context-menu actions as buttons. Newly-opened table views pick up the change; already-open views need to be reopened.
settings_ui_table_filter_new_chips_share_group_label = New filter chips join the previous group by default
tt_settings_ui_table_filter_new_chips_share_group_tip = When enabled, a new filter chip (added without an explicit @group) joins the same group as the most recently added chip, so it is AND-combined with it. When disabled (default), each new chip gets its own group and is OR-combined with the others. Either way, this can be overridden per-chip with the @N suffix or the group option in its gear menu.

table_toolbar_clone_submenu = Clone
table_toolbar_copy_submenu = Copy
table_toolbar_go_to_submenu = Go to
table_toolbar_profiles_submenu = Profiles
column_header_filter = Filter by this column

label_lua_invalid_key = Invalid Table Value on Lua Script
text_invalid_key_explanation = In a lua table that has been marked as using values from a table there are values that are not in the table.

    This means if you end up using those values assuming all exists in the table, the script may break.

label_lua_syntax_error = Lua Syntax Error
text_lua_syntax_error_explanation = The Lua script cannot be parsed. The game will fail to load it, and nothing in it will run.
label_lua_unknown_method = Unknown Lua Method
text_lua_unknown_method_explanation = A method is called on an object whose type is known, but the scripting docs of the Assembly Kit don't list that method for it, and no open script defines it. This is usually a typo, and the script will error when it reaches that line.
label_lua_wrong_argument_count = Wrong Lua Argument Count
text_lua_wrong_argument_count_explanation = A documented function is called with more arguments than it takes, or fewer than it needs, according to the scripting docs of the Assembly Kit.
label_lua_unknown_event = Unknown Lua Event
text_lua_unknown_event_explanation = A listener is registered for an event that the game doesn't trigger and that no open script triggers either, so the listener will never run.

context_menu_run_lua_tests = Run Lua Tests
lua_tests_title = Lua Test Results
lua_tests_running_title = Running Lua Tests
lua_tests_running = Running the tests of {"{"}{"}"}...
lua_tests_summary = {"{"}{"}"} tests passed, {"{"}{"}"} failed.
lua_tests_file_summary = {"{"}{"}"} passed, {"{"}{"}"} failed
lua_tests_column_test = Test
lua_tests_column_result = Result
lua_tests_passed = Passed
lua_tests_failed = Failed
lua_tests_errors = Errors
lua_tests_unmocked_calls = Undocumented calls, returning placeholder values
lua_tests_output = Output
lua_tests_boot_errors = Errors of other scripts while booting, not failing tests

translation_download_error = Error while trying to download the latest mod translations: {"{"}{"}"}.

reload_renderer = Reload 3D Renderer
settings_enable_renderer = Enable 3D Renderer
context_menu_revert_value = Revert Values to Vanilla

settings_enable_diff_markers = Enable Diff Markers**

enable_pack_contents_drag_and_drop = Enable Pack Content's Drag & Drop
settings_enable_pack_contents_drag_and_drop = This allows you to toggle the Drag & Drop behaviour of the Pack Contents treeview.

hide_unused_columns = Hide Unused Columns:
settings_hide_unused_columns = If this is enabled, RPFM will automatically hide columns marked as "unused" in the Assembly Kit.
unused = Unused
patch_removed_table = Local patches for this table have been removed.
patch_removed_column = Local patches for this column have been removed.
remove_patches_for_table = Remove Patches for Table
remove_patches_for_column = Remove Patches for Column

label_missing_loc_data_file_detected = Missing Loc Data file detected
missing_loc_data_file_detected_explanation = The files generated using the "Generate Missing Loc Data" feature are not supposed to be kept.

    Why? Because RPFM will overwrite any change you make to them the next time you use the feature again. The intended workflow affecting them is:

        - Modder makes tables and populates them.
        - Modder generates locs.
        - Modder either renames the zzz_* file or move its contents elsewhere.
        - Modder copies the lines it needs to edit from existing vanilla values from the aaa_* file into its own loc files.
        - Modding continues until it's release time.
        - Modder goes to Special Stuff/Game/Optimize PackFile and runs the optimizer, which should remove the aaa file (removing the overwriting/untranslation issue) and the zzz (if it's empty).
        - Modder publish/updates the mod.

    You do not need to use that workflow specifically, but this warning will remember you that you should delete the auto-generated loc files before publishing this mod.

compression_format = Compression Format
compression_format_none = None
compression_format_lzma1 = Lzma1
compression_format_lz4 = Lz4
compression_format_zstd = Zstd
compression_format_lz4block = Lz4Block

behavior_title = Auto-translation behavior
behavior_info = Behavior when you select a new line:
behavior_ai = Auto-translate with AI (needs API Key, URL and model, quality depends on the model)
behavior_google_translate = Auto-translate with Google Translate (bad quality)
behavior_copy_source = Copy source value
behavior_empty = Empty translated value

behavior_edit_info = Behavior when you save the current line:
behavior_edit_all_same_values = Replicate edit in pre-translated lines
behavior_edit_only_this_value = Only edit the current line

label_invalid_file_name = Invalid file name
invalid_file_name_explanation = Windows doesn't allow certain symbols in filenames. Specifically, none of these symbols are allowed: <, >, :, ", /, \, |, ? and *. If your folder/file name contains these symbols, rename them.

audio_wem_warning_label = <p><b style="color:red;">WARNING: .wem files are not yet supported by the audio player.</b></p>

optimizer_instructions_label = <h3>Are you sure you want to optimize this PackFile?</h3>
    <p>
        For those who don't know it, depending on what options you select in the right side of this dialog, it does the following:
        <ul>
            <li><b>Pack:</b></li>
            <ul>
                <li><b>Remove files which are direct copies without changes from parent/vanilla files.</li>
                <li><b>Remove duplicated files</b> whose path only differs in casing, when their contents are identical.</li>
                <li><b>Compress the Pack</b> using the most modern format the game supports, so the next save writes a compressed Pack.</li>
                <li><b>Encrypt the Pack</b>, enabling both index and data encryption, so the next save writes an encrypted Pack. Only available in games whose Packs support encryption.</li>
            </ul>
            <li><b>DB/Loc Files:</b></li>
            <ul>
                <li><b>Analyze datacored tables and import their removed keys into twad_key_deletes (only in WH3).</li>
                <li><b>Remove duplicated entries</b> (unless the table is datacoring or they're on different files).</li>
                <li><b>Remove entries unchanged from vanilla or parent files</b> (unless the table is datacoring).</li>
                <li><b>Remove entries unchanged from default</b> (unless the table is datacoring).</li>
                <li><b>Remove empty DB or Loc tables.</b></li>
            </ul>
            <li><b>Text Files:</b></li>
            <ul>
                <li><b>Remove useless xml on map packs</b>, which are a byproduct of how bob exports map packs.</li>
                <li><b>Remove useless xml on prefabs</b>, which are a byproduct of how bob exports prefabs.</li>
                <li><b>Remove useless agf and model_statistics files</b>, which are a byproduct of how bob exports models.</li>
            </ul>
            <li><b>Portrait Settings Files:</b></li>
            <ul>
                <li><b>Remove unused/invalid variants and art sets from portrait settings files.</b></li>
                <li><b>Remove empty masks from portrait settings variants.</b></li>
                <li><b>Remove empty Portrait Settings files</b> (only the .bin files, .xml files are kept just in case you use selfie).</li>
                <li><b>Remove empty Portrait Settings files.</b></li>
            </ul>
        </ul>
        You sure you want to do it?
    </p>

translator_key = Key:
context = Context
settings_ai_title = AI Settings
settings_ai_api_url = AI API URL:
tt_ai_api_url_tip = Endpoint URL for an AI service that speaks the OpenAI chat-completions wire format. Examples:
    - OpenAI: https://api.openai.com/v1/chat/completions
    - Anthropic (OpenAI compat): https://api.anthropic.com/v1/chat/completions
    - Gemini (OpenAI compat): https://generativelanguage.googleapis.com/v1beta/openai/chat/completions
    - OpenRouter: https://openrouter.ai/api/v1/chat/completions
    - Local (Ollama, vLLM, LM Studio, ...): http://127.0.0.1:.../v1/chat/completions
settings_ai_api_key = AI API Key:
tt_ai_api_key_tip = API Key for the AI service. Sent as a Bearer token in the Authorization header.
settings_ai_model = AI Model:
settings_github_title = GitHub
settings_github_account = GitHub account:
tt_settings_github_account = Used to submit your translations to the Translation Hub as pull requests. Signing in opens GitHub in your browser, where you approve RPFM with a code. RPFM keeps the sign-in in your system's keyring.
settings_github_sign_in = Sign in
settings_github_sign_out = Sign out
settings_github_not_signed_in = Not signed in
settings_github_signed_in_as = Signed in as {"{"}{"}"}
settings_github_unavailable = Unavailable (hover for details)
github_sign_in_title = Sign in with GitHub
github_sign_in_intro = RPFM opened GitHub in your browser. Enter this code there to let RPFM submit translations for you. It's already in your clipboard.
github_sign_in_waiting = Waiting for you to approve RPFM on GitHub...
github_sign_in_copy = Copy code
github_sign_in_open = Open GitHub again
github_sign_in_expired = The sign-in code expired before it was approved. Please, try signing in again.
github_sign_in_denied = The sign-in was rejected on GitHub.
tt_ai_model_tip = Model identifier passed to the AI service (e.g. gpt-4o-mini, claude-sonnet-4-5, gemini-2.0-flash).
tt_settings_ui_language_tip = Select the display language for RPFM's interface.
tt_settings_theme_tip = Choose the UI theme. 'OS Preferred' follows your system's light/dark setting; 'Light'/'Dark' force that scheme regardless of the OS.
tt_settings_default_game_tip = Select the default Total War game to use when RPFM starts.
tt_settings_update_channel_tip = Choose between Stable (recommended) and Beta update channels.
tt_settings_autosave_interval_tip = Time in minutes between automatic saves of open PackFiles. Set to 0 to disable.
tt_settings_check_lua_autogen_updates_on_start_tip = If enabled, RPFM will check for Lua autogen updates at startup. These are used to help develop lua scripts.
tt_settings_check_old_ak_updates_on_start_tip = If enabled, RPFM will check for old Assembly Kit updates at startup. These are used to improve error checking and reference resolving on Empire and Napoleon.
tt_settings_table_resize_on_edit_tip = If enabled, columns will be automatically resized when you edit a cell.
tt_settings_tables_use_old_column_order_tip = If enabled, DB Tables will move have their key columns at the start of the table by default.
tt_settings_tables_use_old_column_order_for_tsv_tip = If enabled, TSV-exported tables will have their key columns at the start of the TSV file.
tt_settings_enable_lookups_tip = If enabled, referenced columns in tables will show the looked-up value (often the loc that key uses, or some related value) alongside the key.
tt_settings_enable_icons_tip = If enabled, icons will be shown on cells that point to an image/icon.
tt_settings_enable_diff_markers_tip = If enabled, cells that differ from their vanilla/parent values will be visually marked.
tt_settings_enable_debug_menu_tip = Enable the Debug menu in the menu bar for advanced troubleshooting options.
tt_settings_enable_esf_editor_tip = Enable the experimental ESF editor for editing the following file types:
    - Campaign save games (`.save`, `.save_multiplayer`)
    - Campaign startup positions (startpos)
    - Character save files (`.twc`)
    - Composite Scene files (`.csc`)
    - Campaign Effect Object files (`.ccd`)
    - General ESF data (`.esf`)

tt_settings_use_debug_view_unit_variant_tip = Use a debug view for the Unit Variant editor instead of the visual one.
tt_settings_use_debug_view_group_formations_tip = Use a debug view for Group Formations files instead of the editor.
tt_settings_enable_renderer_tip = Enable the experimental 3D model renderer for previewing RigidModel files.
tt_settings_add_rpfm_to_runcher_tools_tip = Register RPFM as an external tool in Runcher's configuration.

translator_translate_with_ai = Translate with AI
translator_translate_with_google = Translate with Google Translate

label_file_itm = File identical to parent/vanilla file
label_file_overwrite = File overwriting different parent/vanilla file

file_itm_explanation = This file is identical to a parent or vanilla file. This means id does pretty much nothing but make your pack bigger.
file_overwrite_explanation = This file is overwriting a parent or vanilla file. Not a problem, just so you know what files are overwriting vanilla assets more easely.

behavior_deepl = Auto-translate with DeepL (needs API Key, best quality)
translator_translate_with_deepl = Translate with Deepl

settings_deepl_api_key = DeepL API Key:
tt_deepl_api_key_tip = DeepL API Key for the translation tool. You must get one from DeepL's website. It's free.
is_numeric = Is Numeric Value

label_file_duplicated = File duplicated
file_duplicated_explanation = The game files are case-agnostic. Meaning if you have two files with the same name but one has uppercase characters and the other one has lowercase characters,
    RPFM will consider them two different files, but the game will see them as the same file and will only load one of them.

    This warning tells you that there are two or more files in your pack that the game will consider the same file, and will only load one of them.

context_menu_add_to_twad_key_deletes = Add Selection to Key Deletes
twad_key_deletes_warning = <p>This table is a special table used to remove lines from any other table on runtime, without having to edit said table.
    The main usecase of this table is to avoid datacoring, or the act of overwriting an entire table to remove one or more lines from it.</p>

    <p>Why? Because datacored tables are often difficult to maintain correctly, and may cause compatibility issues between mods if two or more mods do it to the same table.
    Using this table instead removes all those compatibility issues, makes it very easy to maintain and, as a bonus, it makes your mod smaller in the process.</p>

    <p><b>NOTES ON THIS TABLE:</b></p>
    <ul>
        <li>It's recommended that you avoid manually adding entries to this table, specially when you want to remove a key from a multi-key table, like a junctions table. Instead, use one of the following methods:</li>
        <ul>
            <li>If your mod contains datacored tables, go to "Special Stuff/Warhammer 3/Optimize Pack", then make sure the "DB: Import datacores into twad_key_deletes" checkbox is checked and hit accept.
            That will create this table and automatically populate it with all the autodetected removed lines in your datacored tables. It will not delete the datacored tables, so you'll have to delete those manually once you're happy with the results.</li>
            <li>If you just want to remove some lines from a table, first make sure an instance of this table exists in your pack. If not, right-click the open pack, then hit "Create/Create DB" and create it from there.
            Then open the table you want to remove lines from, select the lines to remove, right-click them, and hit "Add Selection to Key Deletes/yourtablename".</li>
        </ul>
        <li>Note that adding a key to this table is equivalent to datacoring the relevant table and deleting the line with the same key. This means if you add a key that's referenced in other tables
        you may end up causing crashes on runtime that the diagnostics tool cannot detect (at least yet). Beware of that.</li>
    </ul>
    <p>

optimizer_title = Optimizer
optimizer_options_title = Options
optimizer_pack_title = Pack
optimizer_table_title = DB/Loc Files
optimizer_text_title = Text Files
optimizer_pts_title = Portrait Settings Files

optimizer_pack_remove_itm_files = Remove unchanged files
optimizer_pack_apply_compression = Compress the Pack
optimizer_pack_apply_encryption = Encrypt the Pack
optimizer_pack_remove_duplicated_files = Remove duplicated files
optimizer_db_import_datacores_into_twad_key_deletes = Import datacores into twad_key_deletes
optimizer_db_optimize_datacored_tables = <b>NOT RECOMMENDED:</b> Optimize datacored tables
optimizer_table_remove_duplicated_entries = Remove duplicated entries
optimizer_table_remove_itm_entries = Remove entries unchanged from vanilla/parent
optimizer_table_remove_itnr_entries = Remove entries unchanged from default
optimizer_table_remove_empty_file = Remove empty files
optimizer_text_remove_unused_xml_map_folders = Remove unused XML files on map folders
optimizer_text_remove_unused_xml_prefab_folder = Remove unused XML files on the prefab folder
optimizer_text_remove_agf_files = Remove .agf files
optimizer_text_remove_model_statistics_files = Remove .model_statistics files
optimizer_pts_remove_unused_art_sets = Remove unused Art Sets
optimizer_pts_remove_unused_variants = Remove unused Variants
optimizer_pts_remove_empty_masks = Remove empty Masks
optimizer_pts_remove_empty_file = Remove empty files

label_altered_table = Altered Table
altered_table_explanation = This table has been altered by RPFM when the Pack was opened and one or more cells had their data changed.

    Why this happens? Since 4.6.0, RPFM treats some string fields in which the game only expects numbers as numeric fields. If you have a pack with any data other than numbers in one of those fields,
    RPFM will change that data into <b><i>87654321</i></b> and you'll get this error.

    What to do about it? Open the table with this error, search all places with a value of <b><i>87654321</i></b> and give them a proper numeric value of your choosing.

    NOTE: This error only goes away after saving the pack with all problematic cells fixed and opening it up again.

    NOTE 2: This can also happen by opening a pack with the wrong game selected, causing an incorrect definition to be used for some tables, and therefor causing some fields to be treated as numbers when they shouldn't.
    In this case, DO NOT SAVE THE PACK. Switch the game selected to the one the pack is for, then open the pack again, and the error should go away.

rigid_model_editor_detailed_view_title = Lod Data
rigid_model_editor_mesh_block_title = Mesh Block Data
rigid_model_editor_material_data_title = Material Data
rigid_model_editor_mesh_data_title = Mesh Data
rigid_model_editor_visibility = Visibility Distance:
rigid_model_editor_lod_number = Lod Number:
rigid_model_editor_quality_level = Quality Level:

rigid_model_skeleton_id = Skeleton ID
rigid_model_mesh_name = Mesh Name
rigid_model_mesh_mat_name = Material Name
rigid_model_texture_directory = Texture Directory
rigid_model_filters = Filters
rigid_model_att_point_name = Attachment Point Name
rigid_model_text_path = Texture Path

rigid_model_editor_version = Version:
rigid_model_editor_mesh_name = Mesh Name:
rigid_model_editor_texture_folder = Texture Folder:
rigid_model_editor_shader_name = Shader Name:
rigid_model_editor_rmv_title = RigidModel Data
rigid_model_editor_texture_list_title = Texture List

rigid_model_editor_export_to_gltf = Export to GLTF
extract_gltf = Export GLTF File
settings_use_debug_view_unit_variant = Use Debug View for Unit Variants
settings_use_debug_view_group_formations = Use Debug View for Group Formations

## Session Selection Dialog

session_dialog_title = Select Session
session_dialog_loading = Loading sessions...
session_dialog_group_title = Available Sessions
session_dialog_no_sessions = No active sessions found.
session_dialog_found_sessions = Found {"{"}{"}"} active session(s). Select one to connect:
session_dialog_load_error = Failed to load sessions: {"{"}{"}"}
session_dialog_reconnect_error = Failed to reconnect to session. Connection timed out.
session_status_bar_switching = Switching to session #{"{"}{"}"}...
session_status_bar_switched = Switched to session #{"{"}{"}"}.

## Welcome Page
welcome_quick_actions = <b>Quick Actions</b>
welcome_recent_files = <b>Recent Files</b>
welcome_no_recent_files = No recent files
welcome_new_pack = New Pack
welcome_open_pack = Open Pack
welcome_new_mymod = New MyMod
welcome_settings = Settings
welcome_manual = Manual
welcome_send_feedback = Send Feedback
welcome_command_palette_tip = Tip: Press Ctrl+Shift+P to open the Command Palette, or Ctrl+P to quickly jump to a file.
welcome_server_status_connected = Server: Connected, Session: #{"{"}{"}"}
welcome_server_status_disconnected = Server: Disconnected

feedback_dialog_title = Send Feedback
feedback_dialog_explanation = <p>Tell the author what's working, what's broken, a joke, or what you'd like to see.</p>
feedback_dialog_placeholder = Type your feedback here...
feedback_empty = Feedback cannot be empty.
feedback_sent = Thanks! Your feedback has been sent.
