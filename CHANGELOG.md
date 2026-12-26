# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project doesn't adhere to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

If you're looking for the changes included in the latest beta (against the latest stable version), check the unreleased section.

## [Unreleased]
### Fixed
- Fixed HlslCompiled files with more than one define, or with more than one shader, failing to decode (lib only).

## [5.3.4]
### Added
- Implemented support for additional victory objective types when generating and extracting startpos.
- Implemented category editing and cloning in asset variation databases (lib only) (by [@MrJox](https://github.com/MrJox)).
- Added the tessellation displacement map to the RigidModel texture types.

### Changed
- Generated startpos are now much closer to the game's ones:
    - Characters now get their experience, rank, skill points, art set and, for post holders, their office rounds.
    - Government posts now get their holders, and posts without culture, subculture or faction are given to every faction.
    - Garrison units now get the equipment stat bonuses of their buildings.
    - Armies, garrisons, provinces, regions, post groups and trade routes are now written in the same order as the game does.
    - Loyalty is now clamped to the game's campaign variables.
    - Regions without religion shares now share every religion evenly.
    - Trade agreements are now only made once per pair of factions, and only on agreements with a route.
- Laid the groundwork for startpos generation in Rome 2 and Thrones of Britannia (not enabled yet).
- Decoded more of RigidModels, Cs2Parsed, Cs2Collision and Tile Database files (lib only).
- Made 19 file formats (animations, audio, UI, fonts, images...) optional in rpfm_lib, behind `format_*` features (lib only).

### Fixed
- Fixed RPFM crashing when opening a nested table (double-clicking an editable sequence cell).
- Fixed "file not found" errors when the same file was open from more than one Pack.
- Fixed vanilla translations reused by the translator being marked as auto-translated.
- Fixed lines whose source became empty keeping their old translation in the translator.
- Fixed settlements without land units getting an empty garrison army in generated startpos.
- Fixed terrain RigidModel vertices being scaled by their alpha (lib only).
- Fixed version 6 CustomTerrain RigidModel vertices having their uvs read as f32 (lib only).
- Fixed Cs2Parsed destructs with effects being read wrong (lib only).
- Fixed campaign kits' tile database settings failing to load (lib only).

## [5.3.3]
### Fixed
- Fixed weird errors when trying to open assembly kit files.
- Fixed operations failing to expand the treeview to assembly kit files.

## [5.3.2]
### Fixed
- Fixed global search panel not displaying results until it's interacted with.

## [5.3.1]
### Fixed
- Fixed add from pack not working correctly.
- Fixed temp packs showing in pack actions.

## [5.3.0]
### Added
- Implemented native startpos generation in RPFM (only for Attila for now) bypassing the game.
    - Builds the whole startpos without needing BOB.
    - Validates the startpos tables before building, and warns about the data the game drops from them.
- Implemented support for extracting the tables (and victory objectives) of a Pack's startpos back into the Pack.
- Implemented support for automatically separating the startpos tables per-campaign to avoid issues when using them.
- Implemented support for campaign map trade routes (`.ptd`) files (lib only).
- Implemented support for more of Attila's file formats (library only for now): fxc shader containers, asset variation databases, FASTBIN0 tile lists, and building tile databases from their Assembly Kit sources.
- Added the version 2 of the server API, over JSON-RPC 2.0, with generated docs and JSON schemas for every method.
- MCP tools running as jobs now report their progress, return tasks to clients that support them, and can be cancelled.

### Changed
- Moved the UI and the MCP server to the version 2 server API, and removed the old Command/Response protocol.
- Settings are now owned by the UI, which configures its server session with them.
- Autosaving is now done by the server, so it never makes the UI wait.
- Diagnostics checks now run in the background, without blocking other requests.
- Generating the dependencies cache now shows a progress dialog instead of disabling the main window.
- All MCP clients now share one session, which is kept while it has open packs or unfinished jobs.
- The server now rejects WebSocket and MCP requests coming from browser pages of other origins.
- Removing the last local schema patch of a table now removes its empty entry from the patches file.
- Decoded much more of Attila's RigidModels (versions 1, 3 and 5, and most of the missing materials and vertex types), BMDs (versions 3 to 6) and tree/grass lists.

### Fixed
- Fixed autosaves and normal saves fighting each other and failing with "File changed" errors.
- Fixed parent mods and loose files not being loaded when the dependencies cache is missing or unreadable.
- Fixed diagnostics only ignoring the globally disabled diagnostics, and not the ones disabled in the Pack's settings.
- Fixed saved Packs getting owner-only permissions.
- Fixed saving a Pack through a symlink replacing the symlink.
- Fixed a failed Save As changing the path of the Pack.
- Fixed the first note of a path not being editable.
- Fixed ESF 24-bit integers being read and written as little-endian.
- Fixed ESF Utf16Array nodes being saved with the wrong size type.
- Fixed empty optimized ESF arrays being saved without a type byte.
- Fixed ESF files being saved with different padding and string table order than the games' ones.
- Fixed ESF files with trailing padding after their string tables failing to open (by [@IMRZ](https://github.com/IMRZ)).
- Fixed rpfm_lib not compiling without default features.

## [5.2.0]
### Changed
- Implemented initial support for Shogun 2: Complete Edition.
- Expanded lua test documentation.

### Fixed
- Fixed an issue where some text files may fail to be read without an error, resulting in weird symbols in the text.
- Fixed an issue where games without steam workshop support may fail to recognize they don't have steam workshop support.

## [5.1.1]
### Changed
- Toggled diagnostics are now remembered across sessions.

### Fixed
- Fixed missing clear button in the table filter bar.
- Fixed missing line in optimizer dialog.
- Fixed missing dependency in arch rpfm-git pkgbuild.
- Fixed autosaves failing silently.
- Fixed "Pack not found: " error message when trying to extract the contents from an animpack.

## [5.1.0]
### Added
- Implemented split view, to have two tab panes side by side.
- Added a setting to configure if new table filters should work as an OR or AND filter by default.
- Added a setting to disable auto-selecting newly opened packs in Global Search.
- Added a message for when the server fails to start due to Windows blocking it.
- Refactored the translator:
    - Implemented support for the v1 translation file format.
    - Implemented support for translating from any language (previously only English was supported).
    - Implemented support for mass translation.
    - Implemented a per-translation glossary.
    - Implemented 1-click upload of translated files to the Translation Hub.
    - Improved prompt for translating lines using AI.
    - Cleaned up the UI to make it less cluttered.
- Implemented pack encryption, through the Pack's header flags or the new "Encrypt the Pack" optimizer option.
- Implemented Lua script diagnostics (syntax errors, invalid DB keys, unknown methods and events, wrong argument counts), based on the Assembly Kit's scripting docs.
- Implemented showing diagnostics inside the text editor, and docs on hover for Lua scripts.
- Implemented an offline Lua test harness, to run a mod's scripts with the game's script libraries outside of the game, from the Pack tree's context menu.
- Implemented GroupFormations editor.
- Implemented GroupFormations diagnostics.

### Changed
- Upgraded MCP server to support the latest MCP protocol version (by [@PassingbyPixels](https://github.com/PassingByPixels)).
- Changed default binding for copying files in the Pack tree to `Ctrl+Shift+C`.
- CEO tooling now works with tables under `ceo_db/` (by [@Ironic](https://github.com/Ironictw2st)).
- Importing tables from the Assembly Kit now picks the schema version that keeps the most columns (by [@Ironic](https://github.com/Ironictw2st)).
- Raised MSRV to 1.89.

### Fixed
- Fixed Build Startpos for Rome 2 removing the vanilla startpos.
- Fixed multiple missing/outdated documentation issues (by [@coylemichael](https://github.com/coylemichael)).
- Fixed pasting multiple lines in a table filter not formatting correctly as an OR filter.
- Fixed flatpak builds missing permissions for reading other Flatpak apps' folders.
- Fixed unpreviewing a tab not focusing its main widget.
- Fixed a lot of issues regarding settings getting overwritten between sessions.
- Fixed multiple issues with settings being wiped out/reset on rare occasions.
- Fixed MCP sessions leaking memory (by [@PassingbyPixels](https://github.com/PassingByPixels)).
- Fixed incorrect order on twad_key_deletes after WH3 9.0 patch.
- Fixed update checker blocking the ui from loading, causing it to freeze and start very slowly.
- Fixed issues decrypting pfh4 files, and the remainder not being decrypted in some files (thanks Pear for the report).
- Fixed schema patches not being applied to tables in the UI, causing issues like icons not loading.
- Fixed tables losing their schema patches after updating the schema from the Assembly Kit.
- Fixed schema saves losing lookup_hardcoded or unused patches when a table had both kinds, or multiple versions.
- Fixed wrong names on most AI purpose flags of GroupFormations files from Rome 2 and later.
- Fixed GroupFormations files with data from another game being saved broken instead of failing to save.
- Fixed packs not saving when using Ctrl+S if they're a new pack not yet on disk.
- Fixed packs saving to the wrong path when using Ctrl+S in rare occasions.

## [5.0.6]
### Added
- Improved documentation for AI Agents to more easely decode tables, by [@ChaosRobie](https://github.com/robert-d-schultz).
- Implemented delta-merging for tables (merge changes between multiple copies from the same row into a single one, with conflict resolution).

### Changed
- Global search result headers are now resizable.
- New table filters are now put in separate groups when created, like in 4.X.

### Removed
- Removed button added by Qt6 to the generating dependencies cache dialog.

### Fixed
- Fixed debug views (views in json format with a save button at the bottom) failing to save.
- Fixed Go To Definition failing to work with "Pack not found" errors.
- Fixed crash reports not logging their cause.
- Fixed Add Folder failing to work under windows in some situations.
- Fixed settings loading too late in the startup process, causing flashing when the UI had different theming settings from the default ones.
- Fixed TSV Import command not being idempotent.
- Fixed CTD when two crash reports are generated in quick succession.
- Fixed missing reason when a crash report fails to be generated.
- Fixed CTD when parsing certain AK files.
- Fixed CTD when decoding groupformation files.
- Fixed CTD when trying to export as TSV a file that doesn't support exporting as TSV.
- Fixed CTD when fetching reference data from multiple tables with different definitions.
- Fixed CTD when a single table fails to decode when loading dependencies.
- Fixed CTD when the settings file fails to load.
- Fixed CTD when the settings file fails to save.
- Fixed CTD when there is a session error.
- Fixed Save As causing the original pack to not be openable.
- Fixed pack key collisions causing inconsistent behavior when opening packs with the same name.

## [5.0.5]
### Added
- Added setting to show global search results closed by default.

### Changed
- Updated Chinese translation, by [@Szy-Cathay](https://github.com/Szy-Cathay)

### Fixed
- Fixed filter preview stopping working after pasting in a cell.
- Fixed old deserializing error when reading pack reserved files.

## [5.0.4]
### Changed
- Improved widget arrangement in Global Search panel.
- Improved widget arrangement in table filters.
- Improved ram usage when searching on large text files.

### Fixed
- Fixed translator marking certain empty lines as translated.
- Fixed extremely slow behavior when importing translations in the translator.
- Fixed sorting not working on tables.
- Fixed multiple issues with the new filter system.
- Fixed more instances of pack names not changing after using Save As on them.

## [5.0.3]
### Added
- Added optional toolbar for table views.
- Added size counter of autosave folder to settings.
- Added single pack mode.
- Added `Add from Pack`.

### Changed
- Redesigned table views to mainly reduce space used for filters.
- Redesigned global search panel to improve readability of results.

### Fixed
- Fixed a couple of issues in the CEO Build and CEO Builder features, by [@Ironic](https://github.com/Ironictw2st).
- Fixed incorrect description for autosave setting.
- Fixed global search panel not remembering the last source/file type selected.
- Fixed db tooltips not working correctly.
- Fixed packs being marked as modified when they're just opened.
- Fixed packs not being renamed correctly when using `Save As...`.
- Attempt at fixing crashes when filtering in twad_keys_deletes_tables.
- Fixed missing lookups on tables.

## [5.0.2]
### Added
- Added temporal `Clean UI` setting to hide the new welcome page. This setting may be removed in a future version.

### Changed
- Disabled sentry log reporting. Was not useful and saturated too quickly.
- The server window is now hidden by default.
- The feedback button has been disabled.

### Fixed
- Fixed multiple compilation errors when using the git PKGBUILD.
- Fixed arch binary not working on systems without AVX-512.
- Fixed a few situations where some table actions may use the wrong pack key.
- Fixed some settings being invisible until a search was done.
- Fixed Global Search panel being stuck at a large size.
- Fixed CTD when accessing the font dialog.
- Fixed weird default font on the first RPFM run on Linux.
- Fixed a myriad of issues with the Animpack editor.
- Fixed tables scrolling infinitely when reordering their columns.

## [5.0.1]
### Added
- Implemented Theme setting.

### Fixed
- Fixed save error after copying a file between packs.
- Fixed CTD on table selection change due to a faulty check.
- Fixed CTD when switching to light theme under windows.
- Fixed UI connecting to outdated servers after an update.

## [5.0.0]
### Added
- Implemented MCP Server support for RPFM.
- Implemented flatpak support.
- Implemented support for opening multiple packs simultaneously.
- Implemented support for `Copy/Copy To Pack/Cut/Paste/Duplicate` files (replaces `Add from Packfile`).
- Implemented support for filtering tables with status flags (e.g. `Modified`, `Different from Vanilla`, ...).
- Implemented support for frozen columns in tables.
- Implemented command palette, with support for actions and file searches.
- Implemented welcome page, visible when no files are open.
- Implemented `Delete Filtered Out Rows` action for Portrait Settings lists.
- Moved a lot of actions around in menus to more natural places.
- Save for Release (and the optimizer) can now auto-compress the optimized pack.
- Implemented User Feedback dialog.
- Implemented landing page, at: [https://frodo45127.github.io/rpfm/](https://frodo45127.github.io/rpfm/).
- Added AI context files, to help you if you want to use an AI model to develop RPFM.
- Added a `Build CEO` action, to build CEO files for 3k directly from RPFM, thanks to [@Ironic](https://github.com/Ironictw2st).
- Added a `CEO Builder` to graphically build CEO entries in RPFM, thanks to [@Ironic](https://github.com/Ironictw2st).
- Added sorting to diagnostics panel.
- Invalid key diagnostics now also report suspicious db keys (keys with jumplines, tabs or spaces).
- Implemented support for custom config folders.
- Implemented plugin scripts: drop Python/Lua scripts in the config `scripts` folder to run them on selected files from the contents menu.
- Implemented `Delete Duplicate Files` option in the Optimizer, to remove case-insensitively duplicated files with identical contents.

### Changed
- Backend and Frontend are now two separate processes: RPFM Server and RPFM UI.
- The documentation for the whole project (both the manual and the codebase documentation) has been greatly expanded and updated.
- Reduced size of dependencies cache on disk by about 20%.
- Update checks no longer run syncronously, allowing for faster checks.
- Refactored build release process.
- Updated simplified chinese translation, thanks to SZY.
- Refactored logging and telemetry logic to be toggleable and more reliable.
- Docs now deploy on actions, instead of existing duplicated in the repo.
- Migrated docs to autodeploy through an action, removing their artifacts from the repo.
- The Build Startpos dialog now remembers the last campaign used on a per-pack basis.
- Migrated the UI framework from Qt5 to Qt6.
- Several actions has been moved to more fitting places.
- RPFM will now make backups of settings to avoid setting-corruption bugs from making you lose your settings.
- Refactored settings dialog into a more modern and user-friendly design.
- Save for Release now shows the optimizer dialog, so you can configure it to your heart's content.
- Greatly optimized table views performance, specially when dealing with large amounts of rows/data/filters. This also affects the diagnostics panel.
- Greatly optimized performance of a few badly performing diagnostics.
- The translator now accepts any AI service for AI translations, instead of being limited to ChatGPT.
- Greatly improved compilation times.
- Changed how packs are saved to avoid corrupting packs on error, and to remove RAM spikes.

### Removed
- Removed cli tool. If you use it, consider migrating to the new RPFM Server.
- Removed `Add from PackFile` feature (replaced by `Copy/Copy To Pack`).
- Removed `Dark Theme` setting (replaced by automatic OS dark mode detection).

### Fixed
- Fixed closing a pack not updating the dependencies and window title like opening one does.
- Fixed the window title not reflecting how many packs are currently open.
- Fixed an error that caused some video files to fail to encode properly.
- Fixed CTD when failing to encode video files.
- Fixed RPFM erroring out when trying to read incomplete portrait settings files.
- Fixed rare hang when diagnosing big packs.
- Fixed a bug in the Translator where it would incorrectly mark for retranslations lines that had been deleted then readded to the mod.
- Fixed RPFM asking for updates under linux, where the system is the one that should update it.
- Fixed ESF Editor not being scrollable.
- Fixed no updates on git repo being reported as error.
- Fixed some particular DDS files not being readable.
- Fixed save as dialog not having a translated title.
- Fixed `Generate Missing Locs` not generating short descriptions for building culture variants.
- Fixed target warning on compilation.
- Fixed some diagnostics triggering on situations where they shouldn't, such as when opening vanilla packs.
- Fixed Sequence Cells not being copiable/pasteable.
- Fixed filters (and some other widgets) not being readable under certain conditions.
- Fixed RPFM crashing when certain operations triggered to early in the opening pack process.
- Fixed RPFM corrupting files on save when something caused an error during the save process.
- Fixed double `Are you sure?` dialog appearing on close after using a tool.
- Fixed RPFM process getting stuck on closing after using a tools.
- Fixed old error message when saving packs.
- Fixed `Save as` not adding the saved pack to the recent pack list.

## [4.7.4]
### Added
- Implemented support for CBAB ESF files (thanks [@ADDB](https://github.com/xADDBx) for the research).

## [4.7.3]
### Changed
- When using the "Uninstall" action, the associated png file will also be deleted if the file is present in both, /data and the folder where the pack is located, as it's assumed the png was installed with the pack and should be uninstalled with it.

### Fixed
- Fixed language setting not working.

## [4.7.2]
### Fixed
- Fixed CTD when opening RigidModels containing certain specific materials.
- Fixed CTD when searching text in RigidModels through Global Search.
- Fixed visibility range in RigidModel views being incorrectly capped at 99.
- Fixed missing material name in mesh blocks when opening a RigidModel view.
- Fixed RigidModel view incorrectly setting RigidModels to V8, regardless of their version.
- Fixed DDS files in some formats erroring out when opened.
- Fixed DDS files being extracted as PNG files.

## [4.7.1]
### Fixed
- Fixed CTD when editing tables.

## [4.7.0]
### Added
- Implemented setting to use the debug view for variant files.
- Implemented list of changes on db update dialog.

### Changed
- Migrated RigidModel editor to a newer one integrated in RPFM's backend. This means RPFM should be able to read all RigidModel files now (at least the v6, 7 and 8 ones) and it should no longer corrupt files.
- Migrated dds management to the image crate. This means dds should be visible on Linux now.
- Migrated most of the settings management away from QSettings. This is as preparation for a future ui migration. Your settings should migrate transparently.

### Fixed
- Fixed invalid default values for colour fields causing errors on save.
- Fixed removed lines causing an incorrect line count in the translator.
- Fixed incorrect duplicated combined keys warning on tables with no keys.

## [4.6.3]
### Fixed
- Fixed issues regarding compressed .dat and .bnk files (open the pack and save it again to fix existing files).
- Fixed twad_key_deletes keys being generated wrongly for a myriad of tables.
- Fixed "Add Key to Key Deletes" button not getting enabled in an existing table view after creating the relevant table.

## [4.6.2]
### Changed
- Opening a translation in the translator with unformatted characters and saving it again will correctly format the unformatted characters.

### Fixed
- Fixed translator failing to unformat || and \\\\n characters on save.
- Fixed "Invalid Escapes" diagnostic not working.

## [4.6.1]
### Added
- Implemented support for all cs2.parsed files from Rome 2, Attila and Thrones (lib-only).
- Implemented "Migrate cs2.parsed" feature, which allows you to migrate Attila and Thrones cs2.parsed files into Rome 2 (lib-only).

### Changed
- Disabled support for the is_numeric flag to avoid data corruption.

### Fixed
- Fixed rare substract overflow crash in the decoder.
- Fixed treeview losing a folder in cases where it tried to delete a non-existant file.
- Fixed optimizer saving data in the twad_key_deletes folder in the wrong columns.
- Fixed optimizer generating a phantom twad_key_deletes table when there was nothing to populate it with.
- Fixed twad_key_deletes keys being generated in the wrong order on some multi-key tables.

## [4.6.0]
### Added
- Translator: preview panel now is capable of interpret most tags.
- Translator: preview panel now is capable of correctly interpret db colours.
- Translator: preview panel now is capable of correctly interpret tagged images.
- Translator: the key for the value currently being translated is now fully shown in a line edit.
- Translator: implemented integration with DeepL (you need to provide your own API key in the settings for it to work).
- Implemented new "File Identical to Parent/Vanilla" diagnostic.
- Implemented new "File is Overwriting a Parent/Vanilla file" diagnostic.
- Implemented new "File Duplicated" diagnostic.
- Implemented new "Altered Table" diagnostic, to detect tables that have been altered by RPFM because they contained invalid data in KEY or ID columns.
- Implemented new "Remove unchanged files" option in the optimizer.
- Implemented limited support for cs2.parsed v11 files (lib-only).
- Implemented support for .wav audio files (present in Shogun 2).
- Implemented basic tile_database.bin support (lib-only, thanks to @Victimized for the help).
- Fully rewored the optimizer, making it fully configurable (if you don't select any option, it won't do anything).
- Implemented support for the new `twad_key_deletes` table in Warhammer 3 6.3.
- Implemented `Import datacores into twad_key_deletes table` option in the optimizer.
- Implemented `Add Selection to Key Deletes` action in db's context menu.
- Added documentation to explain how to use all the features related to the new `twad_key_deletes` table.

### Changed
- All tool dialogs are now maximizable.
- Translator: the context line is now bigger, to make it easier to input context.
- AK Only Diagnostics (the ones that tend to trigger false positives) are now enabled by default for start_pos files, as they barely get any diagnostic result if these are not enabled.
- Keys and IDs that have String or I64 types are now treated as I32, as they're often used in I32 fields and they do not accept numbers bigger than that.
- When trying to figure out what kind of game install you have (store, os,...) RPFM now tries to find the game executable in a case-insensitive way. This should mainly fix issues with using RPFM with an Epic version of the games.
- Files with invalid names in windows are now automatically renamed on extract, and the diagnostic to detect them has been expanded to cover more cases and be a bit more clear about the consecuences of not fixing your file names (thanks to [@steve1316](https://github.com/steve1316)).
- Updated credits to add small contributors.

### Fixed
- Fixed multiple diagnostics filters not working as expected.
- Fixed source/translated text panels in translator sometimes wrongly interpreting text as xml.
- Fixed automatic pach generation not using the open pack when looking for tables, causing it to fail to generate patches on ak-only tables.
- Fixed files added to the pack not getting preloaded, causing missing file errors on save if you delete the source files from disk before you save the pack.
- Fixed colours sometimes becoming stuck in the translator previews.
- Fixed a myriad of issues regarding the way the translator handled the line selection changes.
- Fixed some global diagnostics being duplicated on diagnostics check.
- Fixed \\r in loc keys not being detected as an error as part of the `Invalid Loc Key` diagnostic.
- Fixed some visual issues (hidden columns become visible) when reloading an open anim fragment view.
- Fixed optimizer removing lines that were removed in a datacore, only to be re-added later in a modded table.
- Fixed translator optimizing away some lines after translating a mod.

## [4.5.4]
### Added
- Implemented support for editing .glsl files.
- Translator: added buttons to translate with Google and ChatGPT without needing to swap lines.
- Translator: implemented preview boxes, to show text formatted similarly to how it'll appear ingame (only rgba and col tags supported for now).

### Changes
- Translator: improved ChatGPT prompt to reduce the amount of times it deletes tags from text.
- Translator: the translator text fields now properly interpret jumplines and ||, to make it easier to read.

### Fixed
- Fixed `Patch SiegeAI` feature not being able to patch files due to an offset bug.
- Fixed the "Original Value" text field in the translator being editable, when it shouldn't.
- Fixed `Translate with Google Translate` cutting translations when they have certain url-sensitive symbols.

## [4.5.3]
### Changed
- Reduced opening times of the translator by about 90%.

### Fixed
- Fixed text diagnostics not taking into account the local pack's tables.
- Fixed translator overwriting certain similar-in-english lines with incorrect translations.
- Fixed translator not using parent's translations when the mod has a translated parent.

## [4.5.2]
### Added
- Implemented selectable behaviors when loading a line for translation in the Translator.
- Implemented selectable behaviors when saving a translation in the Translator.
- Implemented edition support for .log and .xt files.
- The optimizer now has some of its features toggleable.
- Implemented new "Remove empty masks" optimization, which removes PortraitSettings masks that point to `empty_mask.png`, reducing the PortraitSettings file size.
- Implemented support for automatically translate lines in the Translator with ChatGPT, though you must provide your own OpenAI API key with some budget in the settings in order to be able to use it.

### Changed
- Duplicated combined keys error has been demoted to warning.
- Small optimizations for the translator when dealing with large loc data sets.
- `Optimize datacored tables` setting has been moved to the optimizer options.

### Fixed
- Fixed dependencies v2 reserved file showing up in the UI sometimes due to an incorrect cleanup.
- Fixed dbs and locs not being marked as compressable in situations where they can be compressed.
- Fixed .wem files not being marked as audio, which was causing them to be compressed when they shouldn't.
- Fixed test testing test files incorrectly.
- Fixed error when reading compressed animpacks directly from the pack.``

## [4.5.1]
### Fixed
- Fixed false positives in diagnostics when triggering a diagnostic check with a cache that doesn't have assembly kit data on it.
- Fixed vanilla_fixes_XX files not being read correctly when using the translator.

## [4.5.0]
### Added
- Implemented support for editing .agf and .model_statistics text files.
- Implemented support for removing .agf and .model_statistics text files when using the optimizer.
- Implemented support for removing unused art sets and variants from Portrait Settings files when using the optimizer.
- Implemented support for cross-file duplicate key/row diagnostics for DBs and Locs.
- Implemented support for lua diagnostics in a lot more kinds of variables.

### Changed
- Demoted all Portrait Settings related diagnostics to warnings.
- Refactored DB and Loc diagnostics to improve their performance.
- Updated documentation to include information about lua diagnostics.

### Removed
- Removed "Portrait Settings file datacored" diagnostic (not really useful).

### Fixed
- Fixed placeholder "Checkbox" text in the Portrait Settings editor.
- Fixed false positives when diagnosing Portrait Settings files caused by differents in column names in the variants tables between games.
- Fixed double-clicking Portrait Setting diagnostics not opening the right variant when it has multiple with the same name.
- Fixed merged packs not having the same format as the source games.
- Fixed a couple diagnostic tooltips that were either wrong or pointing to outdated info.
- Fixed translator not autotranslating same-as-vanilla lines.

## [4.4.5]
### Fixed
- Fixed incorrect check in "Invalid file name" diagnostic.

## [4.4.4]
### Added
- Implemented "Invalid file name" diagnostic, to detect files with invalid characters (according to Windows) in their names.

### Changed
- Updated minimal rust version to 1.80.
- ESF editor is a bit more memory-friendly (still eats ram like crazy though).

### Fixed
- Fixed LZMA decompression failing in random files (like 3K's startpos).
- Fixed table filter UI obscuring group names with 2 digits.
- Fixed CLI not opening packs.


## [4.4.3]
### Fixed
- Fixed compression error when reading a very, VERY specific file from ui2.pack in Warhammer 3.
- Fixed incorrect file name in build script.

## [4.4.2]
### Addded
- Implemented support for Lz4 and Zstd compressed files.
- Implemented support for reading ESF compressed sections.
- Implemented support for building startpos for Shogun 2.

### Changed
- Refactored compression system to support multiple compression formats.
- Added source pack to the diagonstic results, to support multi-pack diagnostics (lib-only).
- Windows release process moved to PS script.
- Refactored ESF editor.

### Fixed
- Fixed CTD when importing a definition that doesn't exist in the AK.
- Fixed rare CTD when using the decoder.
- Fixed multiple corruption bugs in the ESF editor.
- Fixed the HLP and SPD checkbox being available for games that don't use them in the Build Startpos tool.

## [4.4.1]
### Fixed
- Fixed Tools, Rigid Editor and DDS Viewer not working.

## [4.4.0]
### Added
- Implemented backend (lib-only) support for dumping tables to SQL databases.
- Implemented backend (lib-only) support for cs2.parsed files.
- Implemented backend (lib-only) support for cs2.collision files.
- Implemented support for editing .sql files.
- Implemented support for editing .yml/.yaml files.
- Implemented support for V1 (from WH2, may also be in older games) Portrait Setting files.
- Implemented "Open Pack with Lowercased Paths" feature.

### Changed
- The CLI should now give you a clearer message when failing to import a TSV file (thanks [@bukowa](https://github.com/bukowa)).
- The "Empty Key" diagnostic has been promoted from Warning to Error, as it has proven to cause crashes.
- The "Empty Row" diagnostic has been demoted to warning.
- Default lines (lines with all cells containing their default values) are now counted as "Empty Rows" in the diagnostics.
- Windows 7 support has been dropped. If you need to use RPFM in Windows 7, use RPFM 4.3.14 and do not update it.
- Improved performance on some table editing operations. Note that RPFM may still hang for a bit when doing large operations, like pasting 20k cells, but it should only take a few seconds instead of minutes.

### Fixed
- Fixed loc bruteforcer missing tables in open pack.
- Fixed unused fields failing to be check on diagnostics.
- Fixed search not scrolling to match.
- Fixed a few instances of the diff vanilla marker not being updated correctly after changes to a key cell.
- Fixed a CTD when undoing a key cell.
- Fixed table lookups not clearing when the new value of a cell doesn't have a lookup.
- Fixed table icons not clearing when the new value of a cell doesn't point to an icon.

## [4.3.14]
### Removed
- Removed the ability to undo "Import TSV" operations on tables.

### Fixed
- Fixed a rare CTD when importing a TSV of a different version of the table we're importing into.
- Fixed a rare CTD when loading a table profile made for a different version of the table.

## [4.3.13]
### Removed
- Removed "Hide Unused Columns" setting, as turns out some of them were actually used.

### Fixed
- Fixed only last filter of each group actually working.

## [4.3.12]
### Added
- Implemented Pack Setting to disable generation of the "aaa_" file when generating the pack's missing loc data.
- Implemented diagnostic to detect missing loc data files.
- Implemented Save Pack for Release (optimizes the pack, then saves it).
- Added small workflow tutorials and explanations to the manual.

### Changed
- Generate Missing Loc Data file names are now pack-dependant, to increase compatibility for people not deleting them.
- Optimizing a pack no longer sorts all the tables and locs.

### Fixed
- Fixed CLI not using lazy-loading when opening packs on certain operations, resulting in absurd amounts of ram used.
- Fixed LUA diagnostic positions being incorrectly calculated.
- Fixed LUA diagnostics generating false positives due to comments or end-of-table commas.
- Fixed LUA diagnostics not scrolling to position when opened.
- Fixed LUA diagnostics not working on files with Windows/Mac endings.
- Fixed MyMod Import not properly importing the fake dependencies file.
- Fixed Generate Missing Loc Data not correctly reloading the edited files.
- Fixed old Packs not being able to use new Pack settings.
- Fixed misaligned/missing text in Pack Settings.
- Fixed tools not being resizable.
- Fixed CTD when opening a diagnostic pointing to a cell that no longer exist.
- Fixed inconsistent behavior on table filters when using groups.
- Fixed missing/invalid lookups on names tables for Rome 2, Attila and Thrones.
- Fixed inconsistent behavior when adding and removing table filters to a table.

## [4.3.11]
### Added
- Implemented "Go To File" for fields that reference a file.
- Implemented support for marking a cell as "unused" through a definition patch.
- Implemented buttons for deleting schema patches.

### Changed
- Build Startpos no longer requires the victory_objectives.txt file when building a startpos for Warhammer 3.

### Fixed
- Fixed "Build Startpos" not working correctly for Rome 2.
- Fixed "Go To Loc" not working when the loc is in a parent pack.
- Fixed "Go To Definition" being triggeable when the cell is not a loc key or a reference.
- Fixed translator's automatic translations (from Google Translate) with more than one sentence being cut off after the first sentence.
- Fixed CTD when importing an Assembly Kit table with no Pack open.
- Fixed CTD when trying to open a file in an external tool if the file is not in the open Pack.
- Fixed CTD when saving a video as IVF.
- Fixed CTD when initializing a MyMod folder with a sublime project.
- Fixed rare CTD when checking diagnostics after generating the dependencies cache with a Pack already open.
- Fixed rare CTD when opening diagnostics matches.
- Fixed rare CTD when opening certain groupformation files.
- Fixed CTD when merge tables is triggered with no tables selected.
- Fixed CTD when importing incomplete TSV of an open table.

## [4.3.10]
### Added
- Implemented setting to disable drag&drop behavior on the TreeView.
- Implemented "Close All Tabs" button.
- Implemented setting to automatically hide unused columns.

### Changed
- Improved Assembly Kit integration.
- "Build Startpos" now requires the campaigns table to be present in the pack. If not, there will be an error message asking you to add it.
- "Build Startpos" now makes the game use the "db/victory_objectives.txt" file in the Pack instead of the one on the Assembly Kit folder.

### Fixed
- Fixed empty keys diagnostic generating false positives on tables with no key column.
- Fixed Assembly Kit integration importing incorrectly-formatted filename paths.
- Fixed Assembly Kit integration importing fields incorrectly marked as files.
- Fixed a large amount of false-positives in the "Path does not exist" diagnostic.
- Fixed Assembly Kit startpos tables incorrectly importing some empty files with "0" as value.

## [4.3.9]
### Fixed
- Fixed a bug that caused folders to not be correctly marked as "modified" after using the "Update Anim Ids" tool.
- Fixed the "Update Anim Ids" tool not updating files within animpacks.
- Fixed a rare crash related to missing lookups.
- Fixed a lookup error message spamming the crash reporting service.
- Frodo is best waifu no more.

## [4.3.8]
### Added
- Implemented support for hardcoded lookups (they use description columns' contents from the assembly kit as lookups).
- Added setting to disable diff marker on tables.
- Added support for .battle_script files.

### Fixed
- When an "Import from dependencies" operation fails on some fails, it no longer causes the rest of the files to also fail to import.
- Optimizer should no longer be overly agressive deleting xml files in map folders.
- Diff marker has been refactored to hopefully fix all the small situations where it failed to work correctly.

## [4.3.7]
### Added
- Implemented "Show Edited Cells" button on table filters.
- Implemented "Are you sure?" dialog when closing a tool dialog.

### Fixed
- Fixed "Apply Profile" not visually updating the table, causing a model/view desync.
- Fixed incorrect dedup check causing issues like sometimes folders not being deleted when hitting delete in the file TreeView.
- Fixed definition updater reporting incorrect missing fields for Empire and Napoleon.
- Fixed victory conditions not being included in startpos in Attila and Thrones.

## [4.3.6]
### Changed
- Pack dependencies now can be disabled for load ingame, so they're still used by RPFM, but they don't alter your load order.

### Fixed
- Fixed some Empire and Napoleon tables being missing in the Assembly Kit section of the dependencies.
- Fixed some columns being marked as "different" when they were checked against tables with different definitions (like outdated mods vs vanilla files).
- Fixed different column checks being done on non-mod tables.
- Fixed harmless error that spammed the crash reports.

## [4.3.5]
### Added
- Implemented marker (orange underscore) on cells different than vanilla/parent.
- Implemented "Revert Values" feature, to revert values different than vanilla/parent to their vanilla/parent value.

### Fixed
- Fixed a bunch of issues and incorrect path checks related to unsanitized game paths.

## [4.3.4]
### Fixed
- Fixed "Generate Missing Loc Data" missing a lot of entries in the generated locs.
- Fixed "Generate Missing Loc Data" not ignoring the entries in the destination loc when generating it.
- Fixed "Generate Missing Loc Data" not detecting recent table changes when generating the data.
- Fixed incorrect type set in VMD and WSModel files when creating them through "Create Text File" or "Create Quick File".
- Fixed incorrect extension for VMD and WSModel files when creating them through "Create Text File".

## [4.3.3]
### Added
- Implemented Markdown support.

### Changed
- Generate Loc Data now splits the generated entries in two files:
    - "text/zzz_missing_locs.loc" for entries only found in your pack.
    - "text/aaa_missing_locs.loc" for entries your tables use, but they already exist in the base game. These are autopopulated with vanilla data and autodeleted when optimising.

### Fixed
- Fixed RPFM failing to detect the selected language of any game installation older than Three Kingdoms, causing lookups to show up in chinese instead.
- Fixed Attila's dependencies sometimes missing some dlc files.
- Fixed lookups not working on local columns if the column with it has a reference.
- Fixed lookup tooltip sometimes pointing to the wrong lookup column.
- Fixed some file icons not showing up due to a bug in one of the build scripts.
- Fixed "Path in field not found" diagnostics not working on cells starting with "/".
- Fixed "Path in field not found" diagnostics not working on cells starting with "data/".
- Fixed "Path in field not found" diagnostics not working on cells pointing to loose files in the data folder of the game.

## [4.3.2]
### Fixed
- Fixed dependencies not including a few dlc packs from Rome 2.

## [4.3.1]
### Fixed
- Fixed CTD on save after editing a VMD or WSModel file.

## [4.3.0]
### Added
- Implemented basic CUF support (lib only).
- Implemented "Add RPFM as a Tool in Runcher" button in settings.
- Implemented support for open specific files in Packs when opening Packs through command line.
- Implemented support for secondary mod paths (like the one in Runcher).
- Implemented support for multi-level lookups.
- Implemented lookup support for filters.
- Implemented Warhammer 3 support in the Unit Editor.
- Implemented "Invalid Key on Lua Script" diagnostic.
- Implemented automatic translation of entries with the same value in the Translator.
- Implemented automatic translation of entries with the same value as a vanilla entry in the Translator.
- Implemented automatic translation using google when first clicking on an untranslated line.
- Implemented support for Pharaoh's Dynasties update.

### Changed
- Loose files in /data are now accessible as dependencies.
- Menus are now single-columns on Windows, like they've always been in Linux.
- Columns with lookups are now a bit bigger than the rest to account for the lookups.
- Changelog should now automatically open after an update.
- Autosaves are only triggered if the pack has been marked as "edited".
- Updated minimal rust version to 1.70.
- Temporarilly disabled the 3d renderer due to an unfixed memory leak.

### Fixed
- Fixed "Import from AK" not working due to a misplaced index.
- Fixed incorrect icons in anim, font and groupformation files.
- Fixed CTD when using the faction painter with a faction with no screen name.
- Fixed lookups not getting loc data from parent packs.
- Fixed parent packs not properly initializing their loc data under specific circustances.
- Fixed debug update schema function not properly cleaning invalid schema reference data.
- Fixed issues when processing Empire and Napoleon AK xml files.
- Fixed rare CTD when updating a table.
- Fixed incorrect path being set for automatically detected games.
- Fixed missing error message about the 'Rescue PackFile' feature.
- Fixed environment files being optimized away from map packs by the optimizer.
- Fixed "Update schema from AK" failing to find relations specified in TWaD_relationships when updating schemas.
- Fixed unit editor's window being too big and not scrollable.
- Fixed unit editor failing to load variantmesh files.
- Fixed error in the 3d viewer causing models to not load the rigidmodel editor.
- Fixed Drazhir lazyness on updates (may not work).
- Fixed windows not opening the changelog due to missing associations with md files.
- Fixed a double update triggering when trying to restart RPFM after an update.
- Fixed a lot of issues related to selection being broken in the Translator.
- Fixed a bug where sometimes the rigidmodel 3d renderer would fail to find textures.
- Fixed Rome 2 Build Startpos process not including victory objectives in the startpos.
- Fixed "Copy from Source" being a bit broken in the Translator.
- Fixed Pharaoh's AK path not being found automatically.

## [4.2.7]
### Added
- Implemented "Build Startpos" support for all games since Rome 2 (except Warhammer 1).

### Changed
- Campaign list in "Build Startpos" now has a consistent order.
- Table profiles are now game specific (if you have profiles, you need to go to "Game Selected/Open RPFM's Config Folder", open the table_profiles folder and move each json to the subfolder of the game you want. If it's not created, create a new profile and RPFM should initialize said folder).

### Fixed
- Fixed Build Startpos not properly reporting when a startpos generation failed.
- Fixed CTD when importing a folder from the Assembly Kit.
- Fixed tables in wrong folders when importing their folder from the Assembly Kit.
- Fixed factions tables not getting colour fields in some of their RGB fields.
- Fixed "Open Containing Folder" not working.
- Fixed "New Quick File" sometimes failing on tables if the db folder is uppercased.
- Fixed 99 limit on i64 cells.
- Fixed Sequence cells not correctly converting to/from TSV files.

## [4.2.6]
### Added
- Implemented "Multi-Folder FilePicker" feature.
- Implemented "Model Renderer" for RigidModels ranging from Rome 2 to Warhammer 3 (by [@mr-phazer](https://github.com/mr-phazer)).

### Fixed
- Fixed i64 columns not saving their value on focus out.
- Fixed decompression failing in vanilla files.

## [4.2.5]
### Added
- Implemented setting to allow export tsv to export with the alternative (as seen in dave) column order.
- Implemented "Update Anim Ids" feature.

### Changed
- Table filters now replace jumplines with or when the filter triggers, not when the text is written.
- "Build Startpos" can be now used with all games since Shogun 2, but it has only really been tested with Warhammer 3, and only Warhammer 3 and Troy have the schema parts needed for it to work.
- Refined diagnostics panel.
- Importing tsv locs from the CLI should no longer require an schema.

### Fixed
- Fixed CTD after using "Import from Assembly Kit" in decoder.
- Fixed undo not working on filters.
- Fixed dbg message when opening files.
- Fixed filters not triggering when adding files from another Pack.
- Fixed filters not triggering when adding files from AnimPacks.
- Fixed "Export TSV" not working on dependencies.

## [4.2.4]
### Added
- Implemented "Build Startpos" feature under Special Stuff. Only for Warhammer 3.
- Multiline text is now merged in one line with OR if you paste it in a table's filter.
- Certain Assembly Kit tables can now be imported into a working table from the dependencies view.
- New setting: "Ignore Game Files in Assembly Kit". Disabling it (default behavior) loads all tables from the Assembly Kit in the dependencies panel. Enabling it only loads those that are not in the game files (old behavior).

### Changed
- Reduced default size of the diagnostics panel.
- start_pos_xxx tables can now be created in RPFM if the schema has a definition for them.

### Fixed
- Fixed build errors of the cli due to steamlocate update.
- Fixed art set id not saving when edited in a portrait settings file.
- Fixed RPFM not correctly invalidating the dependencies cache after an update.

## [4.2.3]
### Fixed
- Fixed dark-theme error on linux builds.
- Fixed Pack not saving after adding a file, then trying to extract it.
- Fixed decoding error in anim tables after adding a new row.
- Fixed "Merge files" deleting the destination file if it was one of the source files.

## [4.2.2]
### Added
- Implemented commands to manipulate Pack Dependencies through the CLI.

### Fixed
- Fixed Arch PKGBUILD not building due to a dependency name change.
- Fixed broken pack sorting logic.
- Fixed CTD when a CA_VP8 file has 0 frames.

## [4.2.1]
### Fixed
- Fixed some ca_vp8 videos (mainly Pharaoh ones) not opening correctly.
- Fixed deleting filters not deleting them correctly, leaving tables stuck in a partially filtered state.
- Fixed incorrect message shown when updating.

## [4.2.0]
### Added
- Implemented "Translator" tool, with support for all games.
- Implemented support for "HlslCompiled" files (lib-only).
- Implemented support for Pharaoh.
- Implemented support for GroupFormation files for:
    + Rome 2
    + Shogun 2
- Implemented "Update Manager", and merged all "Check XXX Updates" buttons in it.

### Changed
- BMD files should no longer have a red cross as icon.
- BMD Vegetation now have a particular icon.
- Updated optimizer warning.
- The mysterious error non-error message when generating the dependencies cache is now less mysterious.
- ESF Editor has been disabled and hidden behind a setting due to bugs.
- The "move table" error message should be clearer now.

### Fixed
- Fixed a bug in the compression logic that caused errors when compressing/decompressing.
- Fixed checkbox filtering working on reverse.
- Fixed functions that merged packs overwriting files in the wrong order.
- Fixed read-only tables still allowing to edit checkbox columns.
- Fixed table row counter not updating under certain situations.
- Fixed many pack features not working for packs open in a special way.
- Fixed Empire not counting "movies.pack" as a vanilla file.
- Fixed incorrect order in default game combobox.
- Fixed CTD when saving a CA_VP8 file with no frames.
- Fixed frg files not being properly identified when outside of the animations folder.
- Fixed outdated error message pointing to "preferences".
- Fixed crash logger setting the app name incorrectly.
- Fixed CTD when changing the type of a Pack through the CLI.
- Fixed logger error spam due to a missing check.
- Fixed "Add to Pack" operation decoding files they shouldn't decode.
- Fixed certain tables hanging when you click on their tab due to having too many icons.
- Fixed "Update schema from assembly kit" feature missing localisable fields when a localisable fields file existed.

## [4.1.3]
### Added
- Implemented Anim Fragment Battle view.
- Implemented support for Troy's Anim Fragment Battle files.
- Implemented Global Search&Replace support for Anim Fragment Battle files.
- Implemented diagnostics support for Anim Fragment Battle files.
- Implemented path checking diagnostics for Portrait Settings files.
- Implemented support for loading animation index files as lookup data for Anim Fragment Battle files.

### Changed
- Anim Fragment Battle files now use their own view instead of the debug one.
- Optimized code to check if a file/path exists as a file in a pack.
- Diagnostics for Portrait Settings files and Anim Fragment Battle files are now enabled by default.
- Performing a diagnostic check should no longer disable the entire window.
- More optimizations to the diagnostic code.

### Fixed
- Fixed subtables not saving correctly.
- Fixed type conversion functions breaking subtables.
- Fixed AnimFragmentCampaign bins being marked as AnimFragmentBattle bins, causing RPFM to give them an incorrect icon and error out when clicking on them.
- Fixed error when opening certain flyer's and cavalry AnimFragmentBattle files.
- Fixed ESF files for Shogun 2 breaking after saving their pack.
- Fixed "Field with Path not found" diagnostic not working.
- Fixed diagnostics sometimes missing recent changes in the views.
- Fixed double-clicking on a portrait settings diagnostic not selecting the diagnosed field.
- Fixed diagnostics not being executed in files that have not yet been open.
- Fixed a situation that would cause an "only open files" diagnostic to trigger a partial full diagnostic of a pack instead.
- Fixed CTD when trying to use Global Replace over an entire Portrait Settings file.

## [4.1.2]
### Added
- Improved formatting of the paths used for icons in the table column tooltips.
- In tables, the column tooltips now say where do lookups get their data.
- General optimisations to the dependencies and diagnostics systems.
- Implemented support for the following Text files:
    - ".bat"
    - ".cco"
    - ".environment_group"
    - ".environment_group.override"
    - ".fbx"
    - ".fx"
    - ".fx_fragment"
    - ".h"
    - ".hlsl"
    - ".kfc"
    - ".kfe_temp"
    - ".kfl_temp"
    - ".kfcs_temp"
    - ".ktr"
    - ".ktr_temp"
    - ".mvscene"
    - ".py"
    - ".sbs"
    - ".shader"
    - ".xml_temp"

### Fixed
- Fixed multiple issues related with lookups not showing up or not updating on certain columns.
- Fixed locs in the open pack not being used correctly for searching for lookup data.
- Fixed a bug that caused certain files in the open pack to not be used for reference data if something in their path had uppercases.
- Fixed icon fields not resolving icons when the provided path used \\ instead of / as separator.
- Fixed icon search not working correctly when the field can be searched in multiple paths.
- Fixed lookups not working correctly when the lookup pointed to multiple columns.
- Fixed actions that open files and scroll them failing to do the scroll part.

## [4.1.1]
### Added
- Implemented local schema patches.

### Changed
- Highly optimised pack saving speed.
- Increased default width for numeric fields in tables.

### Removed
- Removed uploading patch schemas.

### Fixed
- Fixed CTD when trying to replace a db table global search match.
- Fixed compression errors while saving causing the entire pack to fail to save and be left broken on disk.
- Fixed lookups pointing to the same table they're shown in not working.
- Fixed lookups not updating when pasting.

## [4.1.0]
### Added
- Implemented warning when the autosaves folder surpasses 25GB.
- Implemented table lookups (like in DAVE).
- Implemented table profiles.
- Implemented support for Atlas files.
- Implemented custom view for UnitVariant files.
- Implemented Global Search & Replace support files of the following types:
    - Atlas
    + Portrait Settings
    + RigidModel
    + Unit Variant
    + Unknown
- Implemented downloader for Empire and Napoleon's AK-like XML files.
- Implemented parser for Empire and Napoleon's AK-like XML files.
- Implemented support for all the features that required the Assembly Kit for Empire and Napoleon.
- Implemented icon viewer in Portrait Settings views.
- Implemented icon view in table fields that reference an image.
- Added button to toggle regex on table filters (enabled by default).

### Changed
- Optimized Dependencies TreeView UI loading process.
- Optimized Global Search UI loading process.
- Optimized Pack TreeView UI loading process.
- Optimized the UI's file loading logic.
- Optimized table's UI loading logic.
- Optimized file-loading logic.
- Improved Crash recording to avoid duplicate reports.
- Improved table filter performance.
- DB Table automatic cell size now can vary between 60 and 800px, so you don't get too small columns, nor extremely big columns.
- The Search Source check for global search is now remembered between sessions.
- Global search matched text is now trimmed to focus on the part of the match.
- Global search's row column is now show right after the matched text.
- I64 and OptionalI64 fields in tables now use spinboxes, like the other numeric fields.
- Generate Ids now supports I64 ids when all selected fields admit i64 numbers.
- Heavely optimized code for finding files in the dependencies.
- Compressing packs no longer requires 7zip.

### Removed
- Removed 4.0 warning message on first start.
- Removed unused SQLite backend.

### Fixed
- Fixed missing window icon when using RPFM on linux under Wayland.
- Fixed Global Search Trees not properly animating.
- Fixed dependencies for files being queried twice on file open.
- Fixed CTD when applying a rewrite selection to a db column of certain types.
- Fixed multiple issues with numeric values in ESF files doing weird things.
- Fixed old ESF files with large 00 paddings at the end not opening.
- Fixed hang when using global replace on an open table with filters applied.
- Fixed portrait settings view not clearing properly on reload.
- Fixed CTD when using global replace under specific circustances.
- Fixed a ton and a half of inconsistencies on how loc data is loaded for references/lookups.
- Fixed Go To Loc not working with AK sources.
- Fixed a bug that caused dependencies cache to be ignored and regenerated when re-opening a file/switching tabs.
- Fixed global replace replacing all matches on the same line/cell if there were more than one.
- Fixed a myriad of inconsistencies when using different search modes.
- Fixed a bug where ESF files may lost numeric data when dealing with very large integers.
- Fixed Portrait Settings view not changing variant names properly.
- Fixed dependencies cache failing to generate for Thrones due to exe name change.
- Fixed decryption logic failing silently to decrypt half the files.
- Fixed open empty tabs with no name when a file fails to open after the tab is created.
- Fixed WH2 dependencies ignoring audio_base.pack due to a typo.
- Fixed "All" diagnostic filter checkbox toggling instead of checking all filters.
- Fixed resizable labels with images doing weird things when they are wider than their container.
- Fixed duplicated keys diagnostic not working on loc tables.
- Fixed paste commands pasting in the wrong cells when there are hidden columns in the table.


## [4.0.22]
### Fixed
- Fixed paths magically not working unless they're cannonicalized.

## [4.0.21]
### Fixed
- Fixed crash on start.

## [4.0.20]
### Added
- Implemented experimental support for opening BMD/BMD Vegetation/Bin files (lib-only).
- Implemented experimental support for opening cs2.parsed files (lib-only).
- CSC files can now be open in the ESF editor (not very user-friendly, but it works).
- Added counter under each diagnostic filter button.
- Added "Ignore..." options for diagnostics.
- Import/Export MyMod now has default showtcuts.

### Fixed
- Fixed portrait settings with specific names not being openable.
- Fixed animpacks causing RPFM to fail to save.
- Fixed infinite loop when renaming references.
- Fixed lost focus when opening certain dialogs.
- Fixed filter dropdowns on tables sometimes having the wrong table order.
- Fixed packs in bin format not showing up as part of the content packs.
- Fixed CTD when cleaning up diagnostics results if the table is broken.
- Fixed CTD when opening subtables.

## [4.0.19]
### Added
- Optimizer can now remove xml files from the prefab folder.

### Fixed
- Fixed `Add from Pack` not working when clicking on folders.
- Fixed `Pack Map` having multiple issues when tilesets were involved.
- Fixed optimizer optimising away rivers from maps.
- Fixed optimizer optimising away files in very specific paths that it shouldn't touch.
- Fixed parent dependencies not getting properly invalidated on rebuilds.
- Fixed dependencies not getting properly invalidated on settings path change.
- Fixed dependencies files getting closed when creating a new pack.

## [4.0.18]
### Changed
- Autosaves are once again limited to mods and movies.

### Fixed
- Fixed a bug that caused autosaves to be made of CA Packs on Windows.
- Fixed a bug that caused `disable autosaves for this Pack` setting to not work.

## [4.0.17]
### Changed
- Autosaves are no longer triggered for vanilla packs, regardless of their type.

### Fixed
- Fixed a variety of bugged behavior/crashes when deleting something from the Pack TreeView.

## [4.0.16]
### Fixed
- Fixed trailing zeroes on tables.

## [4.0.15]
### Added
- RPFM CLI can now export schemas as JSON.
- RPFM CLI can now import/export Portrait Settings files as JSon.
- Added icon to column title on columns with description (thanks [@SWarrener](https://github.com/SWarrener)).
- Implemented `Delete empty folders after moving/deleting its contents` setting.
- Implemented button to enable diagnostics to check against AK-only tables (may cause false positives).
- Implemented support for custom dark themes not overwritten by updates.
- Implemented support for custom icons not overwritten by updates.
- Implemented Assembly Kit path autodetection (only for Steam installations).
- Implemented `Pack Map` Special feature for Warhammer 3.

### Changed
- Improved grammar on "Are you sure?" dialogs (thanks [@gqqnbig](https://github.com/gqqnbig)).
- Schema patches can only be send if you filled the explanation field.
- The `Full Path Move Enabled` checkbox when renaming now remembers its status from the last time you used it.
- `F2` now triggers the Rename/Move dialog.
- Table cells with extremely big or extremely small numbers should no longer use scientific notation.

### Removed
- Removed `Other` Pack Type button (it was unused since 4.0 and caused CTDs).

### Fixed
- Fixed grammar on diagnostic message.
- Fixed "Paste" not pasting correctly on tables under specific situations.
- Fixed autosave not actually autosaving due to a myriad of errors and bugs.
- Fixed missing window title on merge tables dialog.
- Fixed merge tables only trying to merge open tables, ignoring the rest of the selected ones.
- Fixed incorrect pack type when opening multiple packs together (like when merging packs).
- Fixed videos on dependencies having the convert buttons clickable.
- Fixed help command on rpfm cli `merge` command failing on runtime.
- Fixed .gitignore not getting ignored when creating a MyMod with git support.
- Fixed alternative shortcuts not working.
- Fixed optimizer not deleting xml files in map folders.
- Fixed new MyMods having an incorrect path for the TW Autogen stuff.

## [4.0.14]
### Fixed
- Fixed CTD when opening RPFM without having steam installed.

## [4.0.13]
### Added
- RPFM will now autodetect games installed through steam if a path for them has not been specified.

### Changed
- ESF editor now use the updated filterable tree.
- Checkboxes should be more visible when using the dark theme.

### Fixed
- Fixed rare CTD when merging files.
- Fixed barely visible github icon.
- Fixed Shogun 2 AK not being properly used when generating dependencies.
- Fixed animpacks saved not opening on Assed.

## [4.0.12]
### Fixed
- Fixed CTD when extracting files.

## [4.0.11]
### Changed
- Removed a few unused files from releases to reduce their size.

### Fixed
- Fixed CTD when trying to load a definition in the decoder.
- Fixed multiple decoder bugs.
- Fixed autosaves being done on packs they shouldn't be done.
- Fixed weird issues when deleting and readding a filter.
- Fixed import from dependencies importing files it shouldn't.
- Fixed open with external tools not working on dbs.
- Fixed open with external tools corrupting tables when used incorrectly.
- Fixed treeview ordering failing in very rare situations.

## [4.0.10]
### Fixed
- Fixed a bug that caused TSV tables with colour columns to receive a wrong value in their colour columns.

## [4.0.9]
### Changed
- Replaced diagnostic tool icons to make the checkable buttons more visible.

### Fixed
- Fixed a bug compression will fail if the Pack had 2 or more compressible files.

## [4.0.8]
### Fixed
- Fixed a bug where compressing an uncompress file without a 7zip path set could lead to a corrupted Pack.
- Fixed a bug that caused RPFM to generate PFH6 Packs with part of the header missing.

## [4.0.7]
### Fixed
- Fixed false positives of path matches when creating a new folder.
- Fixed false positives of path matches when renaming/moving folders.
- Fixed schema patch importer not saving schema after an import.
- Fixed incorrect path parsing in animpacks.
- Fixed CTD when using global replace on Text matches.
- Fixed optimizer and tool save not actually saving the optimized files.

## [4.0.6]
### Changed
- "Include Parent Folder when Adding a Folder" setting is now enabled by default.

### Fixed
- Fixed diagnostics being able to trigger when no game path has been configured, leading to false positives.
- Fixed (hopefully) error about adding files to an animpack being detected as modified and failing to save.
- Fixed missing tooltip in "Include Parent Folder when Adding a Folder" setting.
- Fixed CLI crashes failing to be logged.
- Fixed incorrect error message after renaming an open file.
- Fixed renamed previews losing the "preview" status.
- Fixed "Data is Compressed" checkbox not being enabled when loading a Pack with compressed files.

## [4.0.5]
### Added
- Added a setting to add the base folder when using "Add From Folder".

### Changed
- When drag&droping to the db folder, you'll now receive a warning.

### Fixed
- Fixed rare CTD when marking items as modified
- Fixed mods with uppercased tables crashing the game.
- Fixed table UUID failing to generate on new tables.
- Fixed error after compressing packs.

## [4.0.4]
### Fixed
- Fixed mods with uppercased tables crashing the game.
- Fixed CTD when hitting Delete or Clone on variant list of Portrait Settings when nothing is selected.

## [4.0.3]
### Fixed
- Fixed error when successfuly updating the schemas after a cleanup.
- Fixed tables not being searchable when using "Load All CA Packs".
- Fixed "Add from Folder" not adding the files correctly.
- Fixed "Load All CA Packs" autosaving when it shouldn't.
- Fixed CTD when clicking on bnk files.
- Fixed small issue regarding Pack Encoding order.
- Fixed multiple instances of certain settings related with file encodings not working.

## [4.0.2]
### Fixed
- Fixed parent mods not loading properly from /data.

## [4.0.1]
### Fixed
- Fixed corruption on tables due to incorrectly merged colour columns.
- Fixed Test definition not working.
- Fixed decoder duplicating definitions.
- Fixed incorrect diagnostic marking for optional integer columns.
- Fixed extract tables not actually extracting tables as tsv.

## [4.0.0]
### Added
- Fully rewritten RPFM CLI tool.
- Fully rewritten RPFM lib to be a proper library, fully independant from the UI.
- Large performance improvements.
- Ram usage improvements.
- Split "rpfm_lib" into "rpfm_lib" and "rpfm_extensions".
- UI largely refactored from hardcoded versbose UI to a more template-based iconic UI.
- Added ArchLinux PKGBUILD for rpfm-bin (precompiled stable releases) and rpfm-git (latest git builds).
- Added rpfm_lib, rpfm_extensions and rpfm_cli to crates.io.
- Added diagnostics over Portrait Settings files.
- Added message widget on main window (used by a few messages for now).
- ESF Editor is out of beta and can be used without changing settings.
- Implemented support for Anim Fragments for Wh2, Wh3 and 3k.
- Implemented support for Anims Tables for Wh2.
- Implemented support for creating Portrait Settings files
- Implemented support for Gif files.
- Implemented support for Matched Combat tables for Wh2, Wh3 and 3k.
- Implemented support for MP3 files.
- Implemented support for Portrait Settings files
- Implemented support for SoundBanks (lib-only, incomplete and unusable for now).
- Implemented support for TWC (character saves) files.
- Implemented support for Warhammer 3, Linux version.
- Implemented support for Drag&Drop opening Packs.
- Implemented support for Drag&Drop moving files/folders on an open Pack.
- Implemented support for "Global Replace" for Text files.
- Implemented support for the following Text files:
    - ".code-snippets"
    - ".code-workspace"
    - ".css"
    - ".js"
    - ".kfa"
    - ".kfe"
    - ".kfl"
    - ".kfsl"
    - ".kfp"
    - ".kfcs"
    - ".twui"
    - ".material"
- Implemented "Extract from Dependencies" feature.
- Implemented "Live Export" feature (for scripting).
- Implemented "Not" or "!" checkbox for table filters.
- Implemented "Reload Style-Sheets" debug option.
- Implemented Status Bar icons.

### Changed
- "Add" now automatically adds tables as TSV if a valid schema is present.
- "Extract" now automatically extracts tables as TSV if a valid schema is present.
- "New MyMod" dialog now offers a more granular configuration.
- Autosaves are now per-pack, with the date they're made as name.
- Dark Theme now works on linux.
- Disabled "Path invalid" diagnostic by default due to performance issues.
- Double-clicking the file header now causes the TreeViews to scroll to the files, if they're not filtered out.
- Extracted dark theme's stylesheet to an editable "dark-theme.qss" plain text file.
- File/Folder icons updated, with more file-type specific icons.
- Global Search UI now use a merged TreeView for results instead of one per file-type.
- Load All CA Packs is now disabled if you have dependencies generated.
- Minimal Rust version updated to 1.64.
- Reimplemented remains of the old Tips system into a proper Quick Notes system, integrated in the Packs similar to normal notes.
- Rename is now Rename/Move and has been refactored to allow moving files and folders.
- Replacing a Global Search match no longer closes the expanded results.
- Reworked how schema patches are managed internally, so they actually affect more than simple table views.
- Updated dependencies.

### Fixed
- Fixed "Generate Loc Data" generating incorrect loc keys for multikeyed tables.
- Fixed "Rename References" not working properly when used on references.
- Fixed AnimPacks from dependencies not importing files correctly.
- Fixed CTD when reloading ESF files.
- Fixed CTD when deleting files.
- Fixed CTD when renaming files.
- Fixed faction painter failing to load the correct localisation data for each faction.
- Fixed files not saving if edited right after importing them from dependencies.
- Fixed focus being lost from focused widgets when an operation disables the main window.
- Fixed issues with incorrect localisation dependencies under Linux.
- Fixed missing icons on text view and text settings.
- Fixed operations that try to guess a loc key from multikeyed tables.
- Fixed schema having invalid reference values.

### Removed
- Removed local/remote tips system.
- Removed Mass-Import and Mass-Export TSV.
- Removed rpfm.exe, as it's no longer needed for program restarts.
- Removed settings related to disabling automatic git repo and project files when generating a MyMod.

## [3.0.16]
### Changed
- Improved by more than 50% the time it takes to populate the dependencies and the pack treeviews.
- Improved boot times.

### Fixed
- Fixed a CTD when trying to open multiple instances of RPFM.

## [3.0.15]
### Added
- Implemented "Copy to filter value" feature.

### Fixed
- Fixed inconsistencies on Copy as LUA Table feature.
- Fixed a ton of performance issues in "Copy as LUA Table" feature.
- Fixed CTD on certain operations when using characters outside the ascii range.

## [3.0.14]
### Fixed
- Fixed diagnostic tool's false positives due to checks against tables in the AK.
- Fixed incorrect translation on table filters.

## [3.0.13]
### Changed
- Improved performance of "Copy Table as Lua Table" feature.
- Renamed "New Queek File" to "New Quick File" as people don't understand what this feature is.

### Fixed
- Fixed missing float precision on copy.

## [3.0.12]
### Changed
- Updated PKGBUILD so it "should" work.
- Trim search results so text searches are shown without tabulations or spaces before or after.
- Text results should open the respective files and scroll to the proper line on double-click.
- `Copy as Lua table` now copies entries with duplicated keys outside the main table.

### Fixed
- Fixed incorrect sublime project file being generated on new MyMods.
- Fixed `Copy as Lua table` removing the final comma from the wrong row.

## [3.0.11]
### Changed
- Updated paths for TW Autogen support (only new MyMods).
- Implemented a few microoptimizations that may improve speed and responsiveness on operations that require access to dependencies cache or table references.

### Fixed
- Fixed CTD when opening notes.
- Fixed issue where diagnostics about references to AK-only tables were missed.

## [3.0.10]
### Fixed
- Fixed issue with wrong language packs being loaded in dependencies in certain games.
- Fixed issue with last 3K update breaking dependencies cache generation.

## [3.0.9]
### Fixed
- Fixed table `allied_recruitment_units_tables` being locked instead of `allied_recruitment_core_units_tables` after the last WH3 Patch.

## [3.0.8]
### Added
- Implemented setting to disable automatic Git Repos and Config files on new MyMods.

### Fixed
- Fixed slowdowns due to a logging file getting into a logging frenzy.
- Fixed crash due to people ignoring the big warning that says "Do not change the table folders name".
- Fixed rare crash due to a specific interaction between backend and frontend.

## [3.0.7]
### Fixed
- Fixed `Generate Loc Data` only generating one row in multikeyed tables.
- Fixed paste not working properly on colour columns, again.

## [3.0.6]
### Added
- Implemented `Find References` feature.
- Implemented `Clear Dependencies Cache` feature.
- Implemented `Generate Loc Data` feature.
- Implemented support for `TW Autogen` installation for MyMods.

### Changed
- Diagnostics should not run now if the diagnostic panel is closed.
- Dependencies cache will now load part of it's data only when triggering a diagnostic search, as that data is not used otherwise.
- Implemented some microoptimizations that should help to get down the memory usage.
- When creating a MyMod, a git repository will automatically be created in the MyMod folder.
- When creating a MyMod, on supported games (currently, only WH3) config files will be created in the MyMod folder for VSCode and Sublime Text to make TW Autogen automatically work for them. Read TW Autogen docs for more info about it: [https://github.com/chadvandy/tw_autogen](https://github.com/chadvandy/tw_autogen).

### Fixed
- Fixed a CTD when pasting invalid data on a colour column.
- Fixed `Check Message Updates` setting not working.
- Fixed hidden columns not getting ignored when performing any cell-editing operation on tables.
- Fixed faction painter being broken for games other than WH3.
- Fixed unit editor.
- Fixed `Go To Loc` feature not working on multi-keyed tables.
- Fixed multiple issues with the CAMV<->IVF conversions.
- Fixed fallback behavior when loading vanilla data so it no longer loads mods.
- Fixed hang on very specific failures when importing a MyMod.
- Fixed hang on Global Search's `Replace All` feature.
- Fixed Global Search results being lowercased when they shouldn't.
- Fixed Global Search's replace not working when not searching in case-sensitive mode under certain situations.

## [3.0.5]
### Fixed
- Fixed crash at boot due to libgit2 update.

## [3.0.4]
### Added
- Implemented Schema Patcher.
- Implemented `Value cannot be empty` diagnostic.

### Changed
- Floats on DB Tables should now support up to 4 decimals, instead of 3.

### Fixed
- Fixed a bug that caused RPFM to use an incorrect header when saving PackFiles as Mod Type for Warhammer 3.

## [3.0.3]
### Changed
- Improved error messages under certain circustances.
- RPFM no longer adds rpfm-specific files to vanilla packs.
- RPFM no longer adds version header to version 0 tables.

### Fixed
- Fixed a bug that caused some colour fields to be encoded incorrectly.
- Fixed a bug that caused alternative 0 version definitions to not work.
- Fixed a bug that caused the decoder version to not change on load.

## [3.0.2]
### Fixed
- Fixed a bug that caused an incorrect PFHX version being set on PackFiles.

## [3.0.1]
### Fixed
- Fixed incorrect game selected set when opening packfiles.
- Fixed saving error when saving packs with specific tables.

## [3.0.0]
### Added
- Implemented support for Warhammer 3.
- Implemented new `Messages` feature.
- Implemented small search history on Global Search.
- Implemented support for F64 fields.
- Implemented support for RGB fields.
- Implemented support for banned tables.
- Implemented diagnostic to detect banned tables.
- Implemented partial support for .bin anomfragments.
- Implemented support for grouped colour columns.

### Changed
- Rewrite selection now accepts uppercased versions of the replaced characters.
- Schemas should load a bit faster on slow disks.
- Extract commands of the cli now autoexport tables.
- Updated all games icons (thanks to Jake Armitage).
- `Dependencies` and `Load all CA PackFiles` should now only load your selected language files and ignore the rest of language files.
- Updated schema version to v4 to support the new field types.
- Updated faction painter to work with Warhammer 3.
- Updated dependencies.

### Fixed
- Fixed OOM bug on Global Search related with text files.
- Fixed `Go To` commands not expanding on the views on the left the files they open.
- Fixed text files not being marked as modified in the TreeView.
- Fixed text files showing the last line and not the first one on opening.
- Fixed missing templates on linux release builds.
- Fixed a bug on linux builds that caused the Unit Editor to not load.
- Fixed the cli not working properly with Troy.
- Fixed the decoder weirdly falling to report the errors on v0 tables.
- Fixed a bug that caused weird stuff to happen in the first right-click of a table.
- Fixed multiple issues related with read-only tables not being properly locked.

## [2.6.6]
### Added
- Implemented Row Counter for tables.
- Implemented `Disable PackedFile Previews` setting.
- Implemented `Variant Editor` subtool (within `Unit Editor`).

### Changed
- Tools now require you to generate the dependencies cache with the assembly kit files included.
- Optimizer now require you to generate the dependencies cache with the assembly kit files included.

### Fixed
- Fixed multiple issues related with Arch PKGBUILD and UI files.
- Fixed `Copy Unit` button not working on the Unit Editor.
- Fixed a number of minor issues on the Unit Editor.
- Fixed CTD when merging tables with special symbols on their name.
- Fixed CTD when opening a PackFile from a submenu, then quickly opening that submenu again.
- Fixed -A option on the CLI not working as expected.

## [2.6.5]
### Added
- RPFM CLI can now export schemas to XML.

### Changed
- Replaced hashing dependencies with a more performance-friendly option.
- Dependencies Cache load error is now more... less horrifing.

## [2.6.4]
### Changed
- Optimizer now also removes ANY unchanged file (relative to Parent/Vanilla Packs).
- Unit editor can now save data.

### Fixed
- Fixed CTD when hitting `Launch Game Selected` with Troy as Game Selected.
- Fixed CTD when a rare read IO error is detected while trying to import files.
- Fixed CTD (AGAIN, this time properly) when executing a global replace.
- Fixed CTD (hopefully, I didn't managed to reproduce this one) when starting the program.
- Fixed CTD when there are wrongly named files in the locale folder.
- Fixed CTD when the autosave folder is missing/not readable.
- Fixed CTD when trying to decode a string with very specific caracteristics.
- Fixed CTD when decoding a CA_VP8 fails.
- Fixed CTD when saving certain rigids fails.
- Fixed CTD when, trying to import a MyMod, reading the MyMod folder fails.
- Fixed CTD when trying to optimize a PackFile and RPFM was in russian (by [@im-mortal](https://github.com/im-mortal)).
- Fixed optimizer failing to optimize away certain rows.
- Fixed a lot of typos (by [@im-mortal](https://github.com/im-mortal)).


## [2.6.3]
### Added
- Added russian localisation (by [@im-mortal](https://github.com/im-mortal)).

### Changed
- Optimizer now also removes duplicate/new/empty rows.
- Added a flag to ensure the subclasses lib is recompiled alongside RPFM.
- Updated compilation instructions (by [@im-mortal](https://github.com/im-mortal)).

### Fixed
- Fixed CTD when opening broken/incompatible AnimPacks.
- Fixed CTD when adding an empty folder.
- Fixed CTD when inputting a multibyte character (like a kanji) on the `New PackedFile` dialog (again).
- Fixed CTD when someone deliberately messes up the settings file.
- Fixed CTD when replacing an open rigidmodel with another which RPFM cannot open.
- Fixed (hopefully) a random CTD when RPFM needed to back data to the backend on mass..
- Fixed `column` filter combobox order changing on table reload.
- Fixed Faction Painter Tool adding entries for factions that don't need them.
- Fixed tables not changing after using a Tool.
- Fixed dependencies not always reloading correctly.
- Fixed ESF editor wiping out negative numbers (this time for good).
- Fixed Optimizer not properly removing certain rows containing floats (AGAIN).

## [2.6.2]
### Added
- Implemented log rotation.

### Changed
- Improved release build times.
- Improved release build script.
- Sorted faction list on Faction Painter tool.
- Updated compilation instructions.

### Fixed
- Fixed CTD on Global Search.
- Fixed CTD when opening certain Global Search results.
- Fixed CTD when files that shouldn't be set as modified were set as modified.
- Fixed CTD when you triggered two consecutive warnings on one of the tools.
- Fixed Grey Screen Of Death when trying to open a PackedFile without even downloading the schemas.
- Fixed dependency getter pulling files from Vanilla files instead of Parent files.
- Fixed missing icons in certain games in the Faction Painter.
- Fixed certain situations where RPFM could incorrectly pull data from a outdated dependency.
- Fixed Mass-Import TSV importing locs as DB tables.
- Fixed loc fields saving incorrectly in Unit Editor.
- Fixed key fields saving incorrectly in Unit Editor.
- Fixed ESF editor wiping out negative numbers.
- Fixed RON/JSON files generated by this tool not terminating in \n (POSIX Standard, by [@im-mortal](https://github.com/im-mortal)).

## [2.6.1]
### Fixed
- Fixed CTD on start on new installations.
- Fixed CTD when clicking on any of the tools.

## [2.6.0]
### Added
- Implemented warning when trying to rename a DB folder.
- Implemented CCD(CEO)/ESF/SAVE editor (EXPERIMENTAL).
- Implemented Dependencies View.
- Implemented Global Search Support for dependencies.
- Implemented `Import from dependencies`.
- Implemented `Tools` menu.
- Implemented `Faction Painter` tool.
- Implemented `Unit Editor` tool (EXPERIMENTAL, READ-ONLY FOR NOW).
- Implemented `Only For The Brave` alert for specially unstable builds.

### Changed
- Updated dependencies.
- Updated KTextEditor.
- RigidModel View updated to 0.8.2 (includes fixes for issues found in RPFM 2.5.4 regarding broken models).
- Rigidmodel error messages should now be more specific.
- TSVs to be imported no longer require to have all the columns of a table.
- TSVs to be exported now export using the column order you see in the UI.
- TSVs first and second rows have been swapped, to allow programs that expect the first row to be the column headers to actually not complaint and work.
- TSVs now store on their second row their original path, so it can be restored properly when using `Use original filename` on a MassImport.
- TSVs second row can now be marked with # so tools using them can be configured to ignore it.
- TSVs metadata now its contained in the first cell of the second row, split by `;`.
- Import/Export MyMods now import/export tables as TSV if they can.
- Import/Export MyMods now import/export notes and PackFile settings.
- When installing a PackFile, a save is now automatically done before the install, so the installed PackFile is always the most up-to-date.
- When using `Generate Ids`, now the value of the first cell is used as default value.
- `Rewrite Selection` {z} replacer now use the row number relative to the selection, not to the table itself.
- Reworked internal threads comms to make each action use their own comm channel (should fix multiple CTD).
- Improved logging logic to... actually work most of the time.
- Many Clippy-suggested corrections.

### Removed
- Removed `Templates` feature.

### Fixed
- Fixed multiple `Open ... Folder` actions hanging the program until you closed the explorer window.
- Fixed focus not being set to tables after double-clicking on a Global Search/Diagnostic result.
- Fixed very rare bug that caused RPFM to fail on reimport very specific TSV files.
- Fixed a bug that caused dependencies to not update properly on game selected change.
- Fixed multiple bugs that caused dependencies to become missing or unloaded from time to time.
- Fixed dependencies going away immediately after generating them.
- Fixed missing shortcuts in the view submenu.
- Fixed `Some("","")` references being incorrectly imported from the Assembly Kit.
- Fixed error when exporting a TSV if its parent folder doesn't exist.
- Fixed a CTD caused by opening a menu when a PackFile is being opened.
- Fixed a CTD when opening PackFiles with the `Check for missing table definitions` setting enabled and no writing permissions on RPFM's folder.
- Fixed a CTD when hitting `Replace` on the Global Search.
- Fixed a CTD when trying to load RPFM without the `Locale` folder.
- Fixed a CTD when opening the dependencies manager on certain games.
- Fixed a CTD when inputting a multibyte character (like a kanji) on the `New PackedFile` dialog.

## [2.5.4]
### Added
- Reworked `Game Selected` logic.
- Added `Assembly Kit` fields to settings.

### Changed
- Updated compilation instructions.
- Improved Game folders detection.
- Improved paths tab on settings.

### Fixed
- Fixed case sensitive checkbox on Global Search working on inverse.
- Fixed multiple issues while compiling on linux.
- Fixed update table not performing type updates correctly.
- Fixed decoder not picking up updated data after a table gets updated.
- Fixed lockups on `Rename references` (again).
- Fixed incorrect action getting triggered after double-clicking the `Dependencies Cache outdated` diagnostic.
- Fixed `Optimize PackFile` failing to optimize certain float values.
- Fixed a myriad of issues related to game selected, dependencies cache, diagnostics, and the linux ports of Total War games.

## [2.5.3]
### Added
- Implemented `Diagnostic Check` command on the CLI.
- Implemented `Incorrect Game Path` diagnostic.

### Changed
- Updated dependencies.
- Revised diagnostic ignore code to allow ígnoring only specific diagnostics on specific cells.
- `Create DB` button is now always enabled, but it'll fail with an error if you do not have the schemas downloaded or the dependencies cache generated.

### Fixed
- Fixed cells being marked as modified on cloning.
- Fixed infinite schema download bug.
- Fixed random lockups shortly after a table edition.
- Fixed ignoring a diagnostic on a key column causing other diagnostics using that key column to generate false positives.
- Fixed `Generate Dependencies Cache` incorrectly succeeding when the Game Path was incorrect.
- Fixed typos on install/uninstall messages.

## [2.5.2]
### Added
- Table colours can now be changed on the settings.

### Changed
- Table/File status markers are now cleared on save.
- Tweaked table status markers and colours.
- Restructured settings window.

### Fixed
- Fixed paths diagnostic giving a lot of false positives.
- Fixed paths diagnostic not checking paths correctly if they end with "/".
- Fixed paths diagnostic not checking folder paths correctly if the folder exists but has no files.
- Fixed paths diagnostic not checking paths correctly if casing doesn't match.
- Fixed paths diagnostic failing to find folders on parent mods.
- Fixed paths diagnostic failing to find folders on game packfiles.
- Fixed data not being sorted correctly when loading it to a combo of a table.
- Fixed CTD on diagnostic check.
- Fixed empire's `Voices.pack` failing to open.
- Fixed `Load all CA PackFiles` not working on Empire.
- Fixed `Generate Dependencies Cache` asking for regeneration on start on Empire/Napoleon.
- Fixed `Load all CA PackFiles` not only loading CA PackFiles, but also every single pack on Empire/Napoleon.
- Fixed `Generate Dependencies Cache` using data from the previous game selected.
- Fixed CTD when double-clicking certain diagnostics.
- Fixed `Insert Rows` not marking new rows as added if there was not a cell selected before the insertion.
- Fixed tables not using the correct marker colours for their theme.
- Fixed previously opened Packs not opening again with `Add from PackFile`.

## [2.5.1]
### Changed
- Removed requirement of Assembly Kit for Generation of Dependencies Cache.
- Implemented Generation of Dependencies Cache for Empire and Napoleon.

### Fixed
- Fixed extremely poor performance of the diagnostics tool.
- Fixed issue where paths starting with `/` were ignored in the ignored paths for Diagnostic checks.

## [2.5.0]
### Added
- Implemented `Invalid Loc Key` diagnostic.
- Implemented `Invalid PackFile Name` diagnostic.
- Implemented `Table name ends in number` diagnostic.
- Implemented `Table name contains spaces` diagnostic.
- Implemented `Table is datacoring` diagnostic.
- Implemented `Dependencies Cache not yet generated` diagnostic.
- Implemented `Dependencies Cache outdated` diagnostic.
- Implemented `Dependencies Cache could not be loaded` diagnostic.
- Implemented `Path/File in field not found` diagnostic.
- Implemented `Debug` PackedFile View.
- Implemented support for UnitVariant (Shogun 2/Napoleon/Empire).
- Implemented support for RigidModels (new editor by [@phazer](https://github.com/mr-phazer)).
- Implemented `Game-Wide` cache (replaces the old PAKs).
- Implemented support for steam's `MFH` packs.
- Implemented read support for modern DDS files (by [@phazer](https://github.com/mr-phazer)).
- Implemented support to open references from out of the Packfile when using `Go To Definition` or `Go To Loc`.
- Implemented support for alternative version 0 definitions.
- Reworked cell painting on tables, so it should no longer left unreadable cells on painting.
- Implemented support for ignoring specific diagnostics per PackFile.
- Key columns now have a distinct background.
- Added instructions to the AnimPack view.
- Added a dialog before generating the dependencies cache.
- Added a dialog before optimizing a PackFile, explaining what the optimizer does, and asking the user to make a backup before using it.
- Added clear filter buttons to `Add From PackFile` and `AnimPack` filters.

### Changed
- Improved memory usage when extracting large amounts of files in one go.
- Updated Qt dependencies to 5.15.2 (this time for real).
- Removed greying out on Autosave.
- Re-enable automatic crash report with Sentry.
- Now double-clicking diagnostics related to RPFM configuration opens the relevant configuration.
- Open From Data should no longer check subdirs for Packs.
- `Recent Files` list now should work across instances.
- Updated manual.

### Fixed
- Fixed false positives on the diagnostics tool after adding new tables to a PackFile.
- Fixed `Update Table` not using the default value for the new columns.
- Fixed smart delete deleting the wrong cell if the columns were sorted.
- Fixed the infamous `Ambiguous Shortcut Ctrl+S` bug when trying to save with a Text PackedFile open.
- Fixed incorrect original PackFile being reported on the PackedFile's tooltips when using Load All CA PAckFiles or opening multiple PackFiles at once.
- Fixed scroll/selection not working on TreeView when opening diagnostics/tables.
- Fixed duplicate diagnostics not checking across files.
- Fixed duplicate keys diagnostics not working on tables with just one key column.
- Fixed diagnostics not being painted to tables after opening them.
- Fixed RPFM failing to reload the dependencies on cache generation.
- Fixed jpg images not loading.
- Fixed some paste operations not pasting where they should if a filter/sorting was applied to the table before the operation.
- Fixed table not updating correctly after a certain operations.
- Fixed warnings.
- Fixed a hang on opening/creating PackFiles if the user had a game installed with missing Packs.
- Fixed a few issues related to the dependencies cache.
- Fixed CTD on certain table view reloads.
- Fixed performance issues when toggling all diagnostics filters at once.
- Fixed certain diagnostics being duplicated on checking open PackedFiles.
- Fixed certain diagnostics not painting all the cells they should.
- Fixed CTD on trying to reopen an already open PackFile with `Add from PackedFile`.
- Fixed some issues with the CTD reporting logic not always actually reporting.
- Fixed some issues with the CTD reporting logic with caused backend crashes to cause the "Grey Screen of Death".
- Fixed a semi-random CTD that happened when RPFM could not access for a moment to a file on disk.
- Fixed a CTD that happened when a update download ended up with an incomplete file.
- Fixed `Paste as New Row` not properly marking cells as added.
- Fixed CTD that happened sometimes when trying to use the table decoder.
- Fixed false positive on diagnostics when a cell was of a numeric type, it referenced another cell, and had 0 as value.

### Known Issues
- The `Duplicated Combined Key` is not very efficient on mods with tables with large amounts of entries (+5k rows). If checking your PackFile takes too long, you can disable that diagnostic for that PackFile in its PackFile Settings.
- The new RigidModel editor is still in beta, and there are some RigidModels it cannot read properly/cause crashes at reading them. If you experience instabilities while using it, you can disable it in the Settings.

## [2.4.3]
### Added
- Implemented a more robust corruption detection system.
- Implemented `Rescue PackFile` feature, to rescue uncorrupted files from PackFiles that cannot be saved due to corruption.
- Implemented `OR` filters for tables, through groups.

### Changed
- You can now choose to show/hide blank cells on table filters.
- Removed filter delay in everything but LineEdits, so it's only delayed when writing.
- The window now it's darkened when adding files, to show it's doing something.
- Optimized PackFile loading logic by about 30-40% (takes less time to open PackFiles).
- Optimized TreeView building logic by about 70% (takes wwaaaaay less time to build the TreeView after opening a PackFile).
- Reverted changes to the Extract dialog on 2.4, as not everyone (not even me) was too happy with them.
- Reworked internal PackFile type detection logic.
- AnimTables are no longer required to have the name `animation_tables.bin` to be opened. Now RPFM detects them correctly, as long as they're in in `animation/animation_tables/` and their name ends in `_tables.bin`.
- MatchedCombat files are no longer required to have the name `attila_generated.bin` to be opened. Now RPFM detects them correctly, as long as they're in in `animation/matched_combat/` and their name ends in `.bin`.
- `Install` feature will now try to install the PackFile image too if it finds it.
- Changed default `Install/Uninstall` shortcuts.

### Fixed
- Fixed incorrect optimization in the definition guesser.
- Fixed rare hang on adding files to a PackFile.
- Fixed empty tab name when opening files with external tools.
- Fixed `Load All CA PackFiles` not working with older games without manifests.
- Fixed 2 instances were RPFM left a thread running on close, leaving a process doing nothing but consuming memory in the background.
- Fixed a bug that caused clicking the button `-` on filters to remove the bottom filter, not the one you clicked.
- Fixed a rare CTD when the Autosave kicked in while a heavy load operation was taking place.
- Fixed double "Are you sure?" dialog on close from the `Quit` action.
- Fixed RPFM not remembering its own layout.

## [2.4.2]
### Fixed
- Fixed hang when updating tables.

## [2.4.1]
### Fixed
- Fixed CTD on editing integer cells.
- Fixed lost focus while editing string cells.

## [2.4.0]
### Added
- Implemented `To Json` command on the CLI, to convert the schemas to Json.
- Implemented context menu for PackedFile View Tabs.
- Implemented `Close Other Tabs` feature.
- Implemented `Close Other Tabs to the Left` feature.
- Implemented `Close Other Tabs to the Right` feature.
- Implemented `Disable autosaves` packfile setting.
- Implemented `Autosave Amount` setting.
- Implemented `Clear autosave folder` button on settings.
- Implemented `Clear schema folder` button on settings.
- Implemented `New AnimPack` feature.
- Implemented `Restart` button on update dialog.
- New  `rpfm.exe` executable to launch RPFM UI with self-restarting capabilities.
- Added changelog link to the "RPFM updated successfully" dialog.
- Implemented `Import` command to quickly import everything from a MyMod's Assets folder into a MyMod ([@chadvandy](https://github.com/chadvandy)).
- Implemented `Export` command to quickly export everything from a MyMod into its Asset Folder ([@chadvandy](https://github.com/chadvandy)).
- Implemented `Files to Ignore on Import` PackFile Setting to blacklist files from autoimporting when using the new `Import` MyMod command ([@chadvandy](https://github.com/chadvandy)).
- Implemented diagnostic description tooltip when hovering the mouse over them, to know what each diagnostic means, and how to fix it.
- Implemented an `Apply Settings` button on the PackFile Settings view, to instantly apply those settings without having to save the PackFile.
- Implemented `Rename References` feature.
- Implemented `Clear` button for TreeView and Table filters.
- Implemented `Delete Filtered-out Rows` feature.
- Implemented `Generate Ids` feature.
- Implemented `Check PackFile` and `Check Open PackedFiles` buttons to manually trigger diagnostics checks.
- Implemented `Go To Definition` feature.
- Implemented `Go To Loc` feature.

### Changed
- Small performance optimizations for querying for dependency data.
- Updated dependencies.
- Improved definition importer performance, both in time and memory consumption.
- Improved dependency resolving time by 40-60%.
- Improved performance when swapping/closing PackedFiles (it means it doesn't take a second to close a table).
- Improved performance of the following table operations:
    + Paste
    + Paste as new row
    + Delete
    + Delete rows
    + Rewrite selection
- Improved Schema/Template updater to be more reliable.
- Reworked AnimPack View.
- UpdateXXXX folders are now deleted after an update.
- Added icon to the cli tool.
- Improved diagnostics' blacklisting logic to allow blacklisting of entire folders, and of particular columns.
- Reworked `Install/Uninstall` commands to work with any PackFile, not only MyMods, and moved both commands to the `PackFile` menu ([@chadvandy](https://github.com/chadvandy)).
- Empty rows are now shown by default when filtering a table.
- Now each version has a name (why not?).
- Improved responsiveness during diagnostics checks.
- Tweaked timing of diagnostics checks.
- Improved performance when opening PackedFiles.
- `Extract Table` now uses the PackFile's folder as default, then /data, then Rpfm's folder.
- Added small delay before filtering Tables/TreeView to improve performance while filtering.

### Fixed
- Fixed checkbox columns not being sortable.
- Fixed float numbers being copied wrongly.
- Fixed weird colours after a diagnostics check.
- Fixed RPFM failing to parse correctly certain specific sequences of the Assembly Kit.
- Fixed rewrite selection not working properly on integers.
- Fixed missing compile dependency in PKGBUILD for Arch.
- Fixed instance of `Undecoded PackedFile` error.
- Fixed `Missing table definition` debug option not triggering when it should.
- Fixed a bug that caused dependencies of parent mods to not load properly, causing valid data to show as errors in the diagnostics tool.
- Fixed a bug that could cause RPFM to become trap in an infinite PackFile loading loop.
- Fixed a bug that caused the column indexes used in `Rewrite selection` to be incorrect.
- Fixed a bug that caused the `Delete` function on tables to not delete properly a row if it had hidden columns.
- Fixed a bug that caused local schema changes to be lost in a schema update.
- Fixed a rare CTD/hang when performing a diagnostics check.
- Fixed `Access is Denied` issue when clearing the schemas folder.
- Fixed an issue that caused RPFM to fail to clean up the schemas folder when trying to update the schemas.
- Fixed a bug that caused the TabBar Context Menu to popup when it shouldn't.
- Fixed a bug that caused `rpfm_macros` to fail to compile in certain systems.
- Fixed a crash when using `Import from Assembly Kit` button in the decoder with Warhammer 2.
- Fixed a bug that caused RPFM to take a few more seconds than it should to start.
- Fixed a bug that caused table filters to not work on checkbox columns.
- Fixed a bug that caused Smart Delete to delete the wrong rows when using a filter.
- Fixed broken links in changelog.
- Fixed MyMod's Import not working when the blacklist for it was empty.
- Fixed MyMod mode not being disabled when opening another PackFile.
- Fixed dependencies not being initialized on new PackFile.
- Fixed tables not being properly updated after certain editions.
- Fixed svg icons not showing up on windows.
- Fixed rare crash/hangs while doing a global search.
- Fixed `Update Table` command closing PackedFiles it shouldn't close.
- Fixed compilation instructions link ([@LenardHess](https://github.com/LenardHess)).

## [2.3.4] - 2020-11-22
### Added
- Implemented improved template controls (experimental, do not use them!!!!).
- Implemented editing support for Texture Arrays.

### Changed
- Increased size of `New PackedFile/Folder` dialogs so the title is not cut.

### Fixed
- Fixed a CTD when trying to perform a local search.
- Fixed a hang when trying to perform a global replace.
- Fixed the local search panel being broken.
- Fixed global search/diagnostics updates not triggering on file deletion.

## [2.3.3] - 2020-11-14
### Added
- Implemented debug setting for changing the Authoring tool in PFH6 PackFiles to CA's.

### Changed
- Increased size of `New PackedFile/Folder` dialogs so the title is not cut.

### Fixed
- Fixed a CTD when trying to open a Dependency PackFile diagnostic.
- Fixed table views not scrolling to matches when trying to open a match from the Global Search/Diagnostics table.
- Fixed some overly-aggressive global search/diagnostics checks.
- Fixed `New PackedFile` dialog having overlayed items.

## [2.3.2] - 2020-11-06
### Changed
- Rewritten the "Open match" logic of Global Search and Diagnostics to not require the item to open being visible in the PackFile TreeView.
- Changed warning cells's color, so it's no longer hard to see in added/modified cells.

### Fixed
- Fixed a CTD when the a table view gets reloaded (for example, doing a global replace).

## [2.3.1] - 2020-11-04
### Fixed
- Fixed a CTD when opening PackFiles if the settings file wasn't initialized beforehand.
- Fixed hide/show checkboxes hiding/showing the wrong columns on tables.
- Fixed light theme error text to be more visible.
- Fixed RPFM not setting PFH6 PackFile's Game Version if the user didn't changed the game selected.

## [2.3.0] - 2020-11-03
### Added
- Implemented support for PFH6 PackFiles (Troy AK-generated mods).
- Implemented more granular filtering for messages of the Diagnostics tool.
- Implemented a checkbox to hide/show all columns of a table at once.
- Implemented a setting to disable item autoexpanding when adding new items to the TreeView.
- Implemented diagnostics support for the Dependency Manager.
- Implemented per-PackFile settings.
- Implemented a PackFile setting to ignore files in the diagnostics checks.
- Implemented multi-column filters for tables.
- Implemented Recent PackFiles list.
- Added a warning to the Dependency Manager.
- Reimplemented the old table cell colours, now based on the diagnostics results.
- Implemented new `RPFM Mod Checker` (Drop its exe into a game´s folder, execute it, and it'll tell you what files are making the game show up as "modded", and for Troy it'll also tell you if you are subscribed to movie files).

### Changed
- Reduced autosave amount to 10.
- Combined Keys diagnostic now show the combined keys.
- Improved release deploying process.
- Improved CA_VP8 UI, including an explanation on how to use it.

### Fixed
- Fixed two CTD that could trigger at many places at random and left no error log.
- Fixed a CTD when trying to open an "Outdated Table" diagnostics result.
- Fixed a weird memory leak in the Diagnostics tool.
- Fixed a bug that caused fgr files to break after the first save.
- Fixed a bug that allowed you to add PackedFiles from a PackFile into itself, effectively corrupting the added PackedFiles.
- Fixed quite a few annoyances of the diagnostics tool.
- Fixed quite a few bugs regarding parent-child widget relationships.
- Fixed a performance regression when saving PackFiles with the diagnostics tool enabled.
- Fixed a weird behavior when adding a folder to a PackFile while on MyMod mode.
- Fixed a bug that caused Global Search results to disappear when double-clicking them.
- Fixed a bug that caused files with weird casing to be recognized as `Unknown` type and not being openable.
- Fixed a bug that caused RPFM to not start if you didn't have the msvcp140_1.dll file in your system.

## [2.2.1] - 2020-09-26
### Changed
- The diagnostics panel now it starts hidden if the diagnostics tool is disabled.

### Fixed
- Fixed a very time-specific CTD that caused crashes if you had an action going exactly 3 seconds after you edited a PackedFile.
- Fixed an issue where pasting `0` over float cells in a table didn't work.
- Fixed an issue that caused the autoupdater to leave files where it shouldn't.
- Fixed an issue that caused the dark theme to take some time to load if you started RPFM by doubleclicking on a PackFile.

## [2.2.0] - 2020-09-25
### Added
- Implemented Autosave.
- Implemented `Are you sure?` dialog when closing the main window.
- Implemented shortcuts to close/move to next/move to prev tab.
- Implemented the `Use Old Column Order (Keys first)` setting for people who prefer pre-2.x column order in tables.
- Implemented `Paste As New Row` for tables.
- Implemented `Diagnostics` panel (you need to enable it in the settings).
- Implemented `Copy Path` feature, to easily copy paths of files/folders in a PackFile.
- Implemented a not-very-optimal definition guesser for the PackedFile Decoder.
- Implemented a check to see if a table is outdated.
- Implemented `Resize tables on edits to content's size:` setting.
- implemented `Open MyMod Folder` feature.
- Implemented `Check Template Updates` feature.

### Changed
- Changed all fields that accept regex so it turns green or red depending if the regex is valid or not.
- Tweaked TreeView Colours to be more visible on light theme.
- Now the search field gets focused when opening the Global/Table Search panels.
- Images now are shown in their original size, except if they are bigger than the current window.
- The view menu now uses checkboxes to show if a panel is visible or not.
- Newly added files are expanded automatically on the Treeview.
- Reorganized `Preferences` window.
- Updated Qt Bindings to 0.5.

### Fixed
- Fixed a CTD when starting RPFM without internet connection.
- Fixed a CTD caused by using Ctrl+Z after pasting a reference cell with the dependency checker enabled.
- Fixed a CTD caused by hitting Ctrl+Z too fast after importing a TSV.
- Fixed a CTD caused by hitting Ctrl+Z too fast after undoing a TSV Import.
- Fixed a CTD that caused a crash after pasting very specific float numbers.
- Fixed a CTD at the start if you didn't had vcruntime_140.dll somewhere in your system.
- Fixed a CTD when trying to generate a PAK for Rome 2.
- Fixed a CTD when trying to delete a schema definition.
- Fixed a CTD when trying to merge tables.
- Fixed a semi-random CTD when opening a PackFile from one of the submenus.
- Fixed a rare hang after performing certain actions that tried to use the table dependency data.
- Fixed a bug that caused `Load All CA PackFiles` to not work on games older than Warhammer.
- Fixed a bug that caused `Load All CA PackFiles` to hang the application until the files finish loading.
- Fixed an issue that caused `New Queek File` to create folders with files inside instead of just files.
- Fixed some harmless errors while merging tables.
- Fixed a couple of ordering bugs in the table column order logic.
- Fixed regex coloring on Global Search not working if you used the dark theme.
- Fixed a bug that caused image rescaling to not work as intended.
- Fixed a bug that caused schemas to be saved unordered.
- Fixed a bug that caused autosave to hang the program if autosave interval was set to 0.
- Fixed ghost items being created in the TreeView after using `Merge Tables`.
- Fixed a long-standing issue that triggered a harmless error when deleting a decodeable PackedFile from the TreeView.
- Fixed a bug that caused initialization of config folders to not work properly on debug mode.

### Removed
- Removed `Check Tables` feature, as it has been superseed by the new `Diagnostics` panel.
- Removed color coding for errors in tables.
- Removed `Command Palette`.

## [2.1.5] - 2020-08-22
### Added
- Implemented Autoupdater.

## [2.1.4] - 2020-08-15
- For this update and older ones, check the release page.

[Unreleased]: https://github.com/Frodo45127/rpfm/compare/v5.3.4...HEAD
[5.3.4]: https://github.com/Frodo45127/rpfm/compare/v5.3.3...v5.3.4
[5.3.3]: https://github.com/Frodo45127/rpfm/compare/v5.3.2...v5.3.3
[5.3.2]: https://github.com/Frodo45127/rpfm/compare/v5.3.1...v5.3.2
[5.3.1]: https://github.com/Frodo45127/rpfm/compare/v5.3.0...v5.3.1
[5.3.0]: https://github.com/Frodo45127/rpfm/compare/v5.2.0...v5.3.0
[5.2.0]: https://github.com/Frodo45127/rpfm/compare/v5.1.1...v5.2.0
[5.1.1]: https://github.com/Frodo45127/rpfm/compare/v5.1.0...v5.1.1
[5.1.0]: https://github.com/Frodo45127/rpfm/compare/v5.0.6...v5.1.0
[5.0.6]: https://github.com/Frodo45127/rpfm/compare/v5.0.5...v5.0.6
[5.0.5]: https://github.com/Frodo45127/rpfm/compare/v5.0.4...v5.0.5
[5.0.4]: https://github.com/Frodo45127/rpfm/compare/v5.0.3...v5.0.4
[5.0.3]: https://github.com/Frodo45127/rpfm/compare/v5.0.2...v5.0.3
[5.0.2]: https://github.com/Frodo45127/rpfm/compare/v5.0.1...v5.0.2
[5.0.1]: https://github.com/Frodo45127/rpfm/compare/v5.0.0...v5.0.1
[5.0.0]: https://github.com/Frodo45127/rpfm/compare/v4.7.4...v5.0.0
[4.7.4]: https://github.com/Frodo45127/rpfm/compare/v4.7.3...v4.7.4
[4.7.3]: https://github.com/Frodo45127/rpfm/compare/v4.7.2...v4.7.3
[4.7.2]: https://github.com/Frodo45127/rpfm/compare/v4.7.1...v4.7.2
[4.7.1]: https://github.com/Frodo45127/rpfm/compare/v4.7.0...v4.7.1
[4.7.0]: https://github.com/Frodo45127/rpfm/compare/v4.6.4...v4.7.0
[4.6.3]: https://github.com/Frodo45127/rpfm/compare/v4.6.2...v4.6.3
[4.6.2]: https://github.com/Frodo45127/rpfm/compare/v4.6.1...v4.6.2
[4.6.1]: https://github.com/Frodo45127/rpfm/compare/v4.6.0...v4.6.1
[4.6.0]: https://github.com/Frodo45127/rpfm/compare/v4.5.4...v4.6.0
[4.5.4]: https://github.com/Frodo45127/rpfm/compare/v4.5.3...v4.5.4
[4.5.3]: https://github.com/Frodo45127/rpfm/compare/v4.5.2...v4.5.3
[4.5.2]: https://github.com/Frodo45127/rpfm/compare/v4.5.1...v4.5.2
[4.5.1]: https://github.com/Frodo45127/rpfm/compare/v4.5.0...v4.5.1
[4.5.0]: https://github.com/Frodo45127/rpfm/compare/v4.4.5...v4.5.0
[4.4.5]: https://github.com/Frodo45127/rpfm/compare/v4.4.4...v4.4.5
[4.4.4]: https://github.com/Frodo45127/rpfm/compare/v4.4.3...v4.4.4
[4.4.3]: https://github.com/Frodo45127/rpfm/compare/v4.4.2...v4.4.3
[4.4.2]: https://github.com/Frodo45127/rpfm/compare/v4.4.1...v4.4.2
[4.4.1]: https://github.com/Frodo45127/rpfm/compare/v4.4.0...v4.4.1
[4.4.0]: https://github.com/Frodo45127/rpfm/compare/v4.3.14...v4.4.0
[4.3.14]: https://github.com/Frodo45127/rpfm/compare/v4.3.13...v4.3.14
[4.3.13]: https://github.com/Frodo45127/rpfm/compare/v4.3.12...v4.3.13
[4.3.12]: https://github.com/Frodo45127/rpfm/compare/v4.3.11...v4.3.12
[4.3.11]: https://github.com/Frodo45127/rpfm/compare/v4.3.10...v4.3.11
[4.3.10]: https://github.com/Frodo45127/rpfm/compare/v4.3.9...v4.3.10
[4.3.9]: https://github.com/Frodo45127/rpfm/compare/v4.3.8...v4.3.9
[4.3.8]: https://github.com/Frodo45127/rpfm/compare/v4.3.7...v4.3.8
[4.3.7]: https://github.com/Frodo45127/rpfm/compare/v4.3.6...v4.3.7
[4.3.6]: https://github.com/Frodo45127/rpfm/compare/v4.3.5...v4.3.6
[4.3.5]: https://github.com/Frodo45127/rpfm/compare/v4.3.4...v4.3.5
[4.3.4]: https://github.com/Frodo45127/rpfm/compare/v4.3.3...v4.3.4
[4.3.3]: https://github.com/Frodo45127/rpfm/compare/v4.3.2...v4.3.3
[4.3.2]: https://github.com/Frodo45127/rpfm/compare/v4.3.1...v4.3.2
[4.3.1]: https://github.com/Frodo45127/rpfm/compare/v4.3.0...v4.3.1
[4.3.0]: https://github.com/Frodo45127/rpfm/compare/v4.2.7...v4.3.0
[4.2.7]: https://github.com/Frodo45127/rpfm/compare/v4.2.6...v4.2.7
[4.2.6]: https://github.com/Frodo45127/rpfm/compare/v4.2.5...v4.2.6
[4.2.5]: https://github.com/Frodo45127/rpfm/compare/v4.2.4...v4.2.5
[4.2.4]: https://github.com/Frodo45127/rpfm/compare/v4.2.3...v4.2.4
[4.2.3]: https://github.com/Frodo45127/rpfm/compare/v4.2.2...v4.2.3
[4.2.2]: https://github.com/Frodo45127/rpfm/compare/v4.2.1...v4.2.2
[4.2.1]: https://github.com/Frodo45127/rpfm/compare/v4.2.0...v4.2.1
[4.2.0]: https://github.com/Frodo45127/rpfm/compare/v4.1.3...v4.2.0
[4.1.3]: https://github.com/Frodo45127/rpfm/compare/v4.1.2...v4.1.3
[4.1.2]: https://github.com/Frodo45127/rpfm/compare/v4.1.1...v4.1.2
[4.1.1]: https://github.com/Frodo45127/rpfm/compare/v4.1.0...v4.1.1
[4.1.0]: https://github.com/Frodo45127/rpfm/compare/v4.0.22...v4.1.0
[4.0.22]: https://github.com/Frodo45127/rpfm/compare/v4.0.21...v4.0.22
[4.0.21]: https://github.com/Frodo45127/rpfm/compare/v4.0.20...v4.0.21
[4.0.20]: https://github.com/Frodo45127/rpfm/compare/v4.0.19...v4.0.20
[4.0.19]: https://github.com/Frodo45127/rpfm/compare/v4.0.18...v4.0.19
[4.0.18]: https://github.com/Frodo45127/rpfm/compare/v4.0.17...v4.0.18
[4.0.17]: https://github.com/Frodo45127/rpfm/compare/v4.0.16...v4.0.17
[4.0.16]: https://github.com/Frodo45127/rpfm/compare/v4.0.15...v4.0.16
[4.0.15]: https://github.com/Frodo45127/rpfm/compare/v4.0.14...v4.0.15
[4.0.14]: https://github.com/Frodo45127/rpfm/compare/v4.0.13...v4.0.14
[4.0.13]: https://github.com/Frodo45127/rpfm/compare/v4.0.12...v4.0.13
[4.0.12]: https://github.com/Frodo45127/rpfm/compare/v4.0.11...v4.0.12
[4.0.11]: https://github.com/Frodo45127/rpfm/compare/v4.0.10...v4.0.11
[4.0.10]: https://github.com/Frodo45127/rpfm/compare/v4.0.9...v4.0.10
[4.0.9]: https://github.com/Frodo45127/rpfm/compare/v4.0.8...v4.0.9
[4.0.8]: https://github.com/Frodo45127/rpfm/compare/v4.0.7...v4.0.8
[4.0.7]: https://github.com/Frodo45127/rpfm/compare/v4.0.6...v4.0.7
[4.0.6]: https://github.com/Frodo45127/rpfm/compare/v4.0.5...v4.0.6
[4.0.5]: https://github.com/Frodo45127/rpfm/compare/v4.0.4...v4.0.5
[4.0.4]: https://github.com/Frodo45127/rpfm/compare/v4.0.3...v4.0.4
[4.0.3]: https://github.com/Frodo45127/rpfm/compare/v4.0.2...v4.0.3
[4.0.2]: https://github.com/Frodo45127/rpfm/compare/v4.0.1...v4.0.2
[4.0.1]: https://github.com/Frodo45127/rpfm/compare/v4.0.0...v4.0.1
[4.0.0]: https://github.com/Frodo45127/rpfm/compare/v3.0.16...v4.0.0
[3.0.16]: https://github.com/Frodo45127/rpfm/compare/v3.0.15...v3.0.16
[3.0.15]: https://github.com/Frodo45127/rpfm/compare/v3.0.14...v3.0.15
[3.0.14]: https://github.com/Frodo45127/rpfm/compare/v3.0.13...v3.0.14
[3.0.13]: https://github.com/Frodo45127/rpfm/compare/v3.0.12...v3.0.13
[3.0.12]: https://github.com/Frodo45127/rpfm/compare/v3.0.11...v3.0.12
[3.0.11]: https://github.com/Frodo45127/rpfm/compare/v3.0.10...v3.0.11
[3.0.10]: https://github.com/Frodo45127/rpfm/compare/v3.0.9...v3.0.10
[3.0.9]: https://github.com/Frodo45127/rpfm/compare/v3.0.8...v3.0.9
[3.0.8]: https://github.com/Frodo45127/rpfm/compare/v3.0.7...v3.0.8
[3.0.7]: https://github.com/Frodo45127/rpfm/compare/v3.0.6...v3.0.7
[3.0.6]: https://github.com/Frodo45127/rpfm/compare/v3.0.5...v3.0.6
[3.0.5]: https://github.com/Frodo45127/rpfm/compare/v3.0.4...v3.0.5
[3.0.4]: https://github.com/Frodo45127/rpfm/compare/v3.0.3...v3.0.4
[3.0.3]: https://github.com/Frodo45127/rpfm/compare/v3.0.2...v3.0.3
[3.0.2]: https://github.com/Frodo45127/rpfm/compare/v3.0.1...v3.0.2
[3.0.1]: https://github.com/Frodo45127/rpfm/compare/v3.0.0...v3.0.1
[3.0.0]: https://github.com/Frodo45127/rpfm/compare/v2.6.6...v3.0.0
[2.6.6]: https://github.com/Frodo45127/rpfm/compare/v2.6.5...v2.6.6
[2.6.5]: https://github.com/Frodo45127/rpfm/compare/v2.6.4...v2.6.5
[2.6.4]: https://github.com/Frodo45127/rpfm/compare/v2.6.3...v2.6.4
[2.6.3]: https://github.com/Frodo45127/rpfm/compare/v2.6.2...v2.6.3
[2.6.2]: https://github.com/Frodo45127/rpfm/compare/v2.6.1...v2.6.2
[2.6.1]: https://github.com/Frodo45127/rpfm/compare/v2.6.0...v2.6.1
[2.6.0]: https://github.com/Frodo45127/rpfm/compare/v2.5.4...v2.6.0
[2.5.4]: https://github.com/Frodo45127/rpfm/compare/v2.5.3...v2.5.4
[2.5.3]: https://github.com/Frodo45127/rpfm/compare/v2.5.2...v2.5.3
[2.5.2]: https://github.com/Frodo45127/rpfm/compare/v2.5.1...v2.5.2
[2.5.1]: https://github.com/Frodo45127/rpfm/compare/v2.5.0...v2.5.1
[2.5.0]: https://github.com/Frodo45127/rpfm/compare/v2.4.3...v2.5.0
[2.4.3]: https://github.com/Frodo45127/rpfm/compare/v2.4.2...v2.4.3
[2.4.2]: https://github.com/Frodo45127/rpfm/compare/v2.4.1...v2.4.2
[2.4.1]: https://github.com/Frodo45127/rpfm/compare/v2.4.0...v2.4.1
[2.4.0]: https://github.com/Frodo45127/rpfm/compare/v2.3.4...v2.4.0
[2.3.4]: https://github.com/Frodo45127/rpfm/compare/v2.3.3...v2.3.4
[2.3.3]: https://github.com/Frodo45127/rpfm/compare/v2.3.2...v2.3.3
[2.3.2]: https://github.com/Frodo45127/rpfm/compare/v2.3.2...v2.3.2
[2.3.1]: https://github.com/Frodo45127/rpfm/compare/v2.3.0...v2.3.1
[2.3.0]: https://github.com/Frodo45127/rpfm/compare/v2.2.1...v2.3.0
[2.2.1]: https://github.com/Frodo45127/rpfm/compare/v2.2.0...v2.2.1
[2.2.0]: https://github.com/Frodo45127/rpfm/compare/v2.1.5...v2.2.0
[2.1.5]: https://github.com/Frodo45127/rpfm/compare/v2.1.4...v2.1.5
[2.1.4]: https://github.com/Frodo45127/rpfm/compare/v2.1.3...v2.1.4
