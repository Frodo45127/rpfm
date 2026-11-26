# macOS Build Plan

Working plan for producing a macOS build of RPFM from the current `master`. Nothing here is verified yet; each step records what it expects to find and how to check it. Update this file as steps are completed or assumptions turn out wrong.

## Starting point

Findings that shape the plan, checked on 2026-11-26:

- There is no KDE Frameworks 6 package for macOS anywhere. Homebrew core has no `kf6-*` formulae, the `KDE-mac/homebrew-kde` tap no longer exists, and MacPorts only has KF5. The `brew install ... kf6-ktexteditor ...` line in `README.md` cannot be followed. Getting real KTextEditor means building KF6 from source (step 7), so a Qt-only build (steps 1 to 5) comes first.
- The community fork `gyasigit/rpfm-macos` (branch `macos-compat`, tag `macos-v5.0.5`) has a working no-KDE macOS build. Its single commit `e6b6c31` is a squashed import of the whole repo; diffing it against upstream `v5.0.5` recovers the actual change: 26 files, about 1000 lines. Frodo has seen it (issue #351) and invited a PR.
- Applying that diff to current `master` (`576f3973`) with `git apply --3way`: 23 files apply cleanly, 3 conflict (`rpfm_ui/src/updater_ui/mod.rs`, `docs/building.md`, `3rdparty/src/qt_rpfm_extensions/src/text_editor.cpp`).
- `rpfm_ui/build.rs` already has a `target_os = "macos"` branch that runs `gmake`. The gap is `qt_rpfm_extensions.pro`, which only knows Craft paths on Windows and `/usr/include/KF6` on Unix.
- The `.ui` templates in `rpfm_ui/ui_templates` use KDE widget classes (`KLineEdit`, `KComboBox`, `KColorCombo`, `KMessageWidget`, `KTextEdit`, `KCollapsibleGroupBox`). `QUiLoader` cannot instantiate them without the KDE designer plugins.

## Step 1: Toolchain

Already present: Apple Silicon, full Xcode (Apple clang 21), git, Homebrew at `/opt/homebrew` with bottles for the running macOS, `gettext`. MacPorts has been removed, which also removed the only `pkg-config` on the system.

Shell cleanup: `~/.bash_profile`, `~/.profile` and `~/.zprofile` still add `/opt/local/{bin,sbin}` to `PATH` and `/opt/local/share/man` to `MANPATH`. Remove those lines. `brew shellenv` is already sourced, which keeps `/opt/homebrew/bin` on `PATH`; the Ritual build scripts hardcode `qmake6` from `PATH` with no env override.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # stable; MSRV is 1.89
source ~/.cargo/env
rustup component add clippy

brew install pkgconf cmake make ninja qtbase qttools qtsvg

git submodule update --init 3rdparty/src/ritual
```

Why each package:

- `pkgconf`: Homebrew's pkg-config. `openssl-sys` and `libgit2-sys` call it.
- OpenSSL: `openssl-sys` is in `Cargo.lock` without `openssl-src`, so it is not vendored, and macOS ships no OpenSSL headers. `qtbase` depends on `openssl@4`, which Homebrew links into the prefix, and `openssl-sys` 0.9.117 finds it through `pkgconf` and accepts 4.x. No separate OpenSSL install is needed.
- `cmake`: Ritual's `cpp_lib_builder` compiles the C++ glue of every Qt binding crate with CMake.
- `make`: GNU Make as `gmake`, which `rpfm_ui/build.rs` runs on macOS.
- `ninja`: optional here, used by step 7.
- `qtbase qttools qtsvg` instead of `qt`: Homebrew's `qt` is a meta-formula over 38 module formulae including `qtwebengine`. `qtbase` gives `qmake6` and the core frameworks, `qttools` gives `Qt6UiTools` (for the `qt_ui_tools` binding) and `macdeployqt` and pulls `qtdeclarative`, `qtsvg` gives the SVG image plugin. Step 7 adds `qtspeech`.

Layout: the module formulae install straight into `/opt/homebrew`, so `qmake6` is `/opt/homebrew/bin/qmake6`, frameworks are in `/opt/homebrew/lib` and mkspecs in `/opt/homebrew/share/qt/mkspecs`. `/opt/homebrew/opt/qt@6` does not exist unless the meta-formula is installed. The fork's `build.rs` and `build_macos.sh` fall back to `/opt/homebrew/bin/qmake6`, but the script's `brew --prefix qt@6` for `QT_LIB_DIR` must become `qmake6 -query QT_INSTALL_LIBS` (step 2). Ritual detects framework-style Qt on its own and emits `framework=` link flags.

The `ritual` submodule holds the `qt_core`/`qt_gui`/`qt_widgets`/`qt_ui_tools` bindings; the other three submodules are `update = none` and not needed.

Check:

```bash
cargo --version                      # >= 1.89
qmake6 -query QT_VERSION             # 6.12.x
qmake6 -query QT_INSTALL_LIBS        # /opt/homebrew/lib
ls /opt/homebrew/lib/QtUiTools.framework/Headers
gmake --version && cmake --version && pkg-config --version
ls 3rdparty/src/ritual/output/out/qt_gui/c_lib/file3.cpp
cargo build -p rpfm_lib --features integration_git   # exercises openssl-sys, libgit2-sys without Qt
```

`integration_git` is what pulls in `git2`; without it the build never touches OpenSSL. A failure in that last build is a toolchain problem, not a porting problem.

Status: completed and verified 2026-11-26.

## Step 2: Port the fork onto `master`

Recover the fork's diff and apply it on a new branch:

```bash
git clone --branch macos-compat https://github.com/gyasigit/rpfm-macos.git /tmp/rpfm-macos
git -C /tmp/rpfm-macos remote add upstream https://github.com/Frodo45127/rpfm.git
git -C /tmp/rpfm-macos fetch upstream tag v5.0.5
git -C /tmp/rpfm-macos diff v5.0.5 e6b6c31 -- . ':!3rdparty/builds' ':!README.md' > /tmp/macos-fork.patch

git checkout -b macos-build master
git apply --3way /tmp/macos-fork.patch
```

Resolve the three conflicts:

- `rpfm_ui/src/updater_ui/mod.rs`: keep upstream's rewritten updater; change each `cfg!(target_os = "linux")` to `cfg!(any(target_os = "linux", target_os = "macos"))`. Self-update is disabled on macOS the same way it is on Linux.
- `docs/building.md`: keep upstream's text, add the macOS section from the fork.
- `3rdparty/src/qt_rpfm_extensions/src/text_editor.cpp`: the header already merged with its `#ifdef RPFM_NO_KDE` / `QPlainTextEdit` branch. The `.cpp` needs no-KDE implementations of `add_text_diagnostic`, `clear_text_diagnostics`, `add_text_hover` and `clear_text_hovers`. Start with no-ops to get a link; then implement diagnostics with `QTextEdit::ExtraSelection` and hovers with a tooltip on `mouseMoveEvent`.

Keep the fork's design as-is so a future upstream PR matches what Frodo already reviewed: `RPFM_NO_KDE` env var read by `build.rs`, passed to qmake as `DEFINES+=RPFM_NO_KDE`, with `#ifdef RPFM_NO_KDE` guards in the extension library.

Status: completed 2026-11-26 on branch `macos-build`, as four commits (library, UI, packaging and docs, plan). Beyond the conflict resolution:

- `text_editor.h` got a Qt-only `TextAnnotations` class, since the KDE one is declared unconditionally. Diagnostics use `QTextEdit::ExtraSelection` with `QTextCursor` selections as moving ranges; hovers use a `QEvent::ToolTip` filter on the viewport. All 33 extension sources pass `clang++ -fsyntax-only -DRPFM_NO_KDE` against Homebrew Qt.
- The fork's inline test in `rpfm_lib/src/games/mod.rs` moved to `games_test.rs`, and its `.unwrap()` became an `expect`. `cargo test -p rpfm_lib games_test` and `cargo clippy -p rpfm_lib -- -D warnings` pass.
- `build_macos.sh` derives `QT_LIB_DIR` from `qmake6 -query QT_INSTALL_LIBS` instead of the qmake path.
- `install/macos/README.md` and `docs/building.md` describe the `qtbase`/`qttools`/`qtsvg` setup.

## Step 3: First compile

Apply the Ritual binding patches, then build:

```bash
# From the fork's build_macos.sh: guards EGL/Wayland functions with __APPLE__
# and fixes a GLint64 width mismatch in qt_gui/c_lib/file1.cpp, file3.cpp, file8.cpp.
./install/macos/build_macos.sh   # or run only its patch_ritual_macos_bindings step

RPFM_NO_KDE=1 cargo build --bin rpfm_server --bin rpfm_ui
```

Expect compile errors in two places:

- The `ritual` submodule has moved since July, so the four patched functions may have shifted or new Linux-only symbols may have appeared. Fix them the same way (`#if !defined(_WIN32) && !defined(__APPLE__)`).
- Code added to `qt_rpfm_extensions` since 5.0.5 (`group_formation_canvas`, diagnostics in `text_editor.cpp`) may include KDE headers outside the existing guards.

Long term, the Ritual fixes belong in `Frodo45127/ritual` itself (regenerated with Apple guards) instead of a `perl` step at build time.

Status: completed 2026-11-26.

- The four Ritual patch sites are unchanged since July and are the only platform guards in the generated bindings. Applied; the submodule now carries them as uncommitted local changes (`git -C 3rdparty/src/ritual diff`).
- `RPFM_NO_KDE=1 cargo build --bin rpfm_server --bin rpfm_ui` succeeds with zero warnings on the first try. Both binaries link against Homebrew Qt frameworks and `openssl@4` only.
- First launch panicked in `add_action_to_menu` with a null `QAction`: the fork's Qt-only `shortcut_collection_init` was a frozen copy of the 5.0.5 action list and was missing 13 actions added since. Fixed by sharing one action list between both builds (commit "Share the shortcut action list between KDE and Qt-only builds").
- After that the UI starts, spawns the server, connects, sets the game selected and logs "Initialization complete." It stays up.
- `QFormBuilder` substitutes `QLineEdit` for `KLineEdit` on its own, with a warning per occurrence. The other KDE classes in the templates have not been exercised yet; see step 4.
- Debug builds run `cargo build -p rpfm_server` on startup, which resolves features differently from the workspace build and takes about 25 s the first time. The UI retries the WebSocket every 5 s until it is up. This is upstream behaviour, not macOS-specific.
- Clippy (`-D warnings`) is clean on `rpfm_ui`, `rpfm_ui_common` and `rpfm_server` apart from one pre-existing `nonstandard_macro_braces` hit in `rpfm_ui_common/src/utils/mod.rs` from 2023.

## Step 4: Templates for dev builds

The fork rewrites `.ui` templates (`KLineEdit` to `QLineEdit`, `KComboBox` to `QComboBox`, `KTextEdit` to `QTextEdit`, `KMessageWidget` to `QLabel`, `KColorCombo` to `QComboBox`, `KCollapsibleGroupBox` to `QGroupBox`) only when copying them into the `.app` bundle. In debug builds `ASSETS_PATH` points at `rpfm_ui/ui_templates` directly, so `cargo run` would fail to load every dialog.

Move the rewrite into `build.rs` under `RPFM_NO_KDE`: write rewritten templates to `target/ui_templates_no_kde` and make `ASSETS_PATH` (in `rpfm_ui_common/src/lib.rs`) point there for debug builds when the env var is set.

Check: `RPFM_NO_KDE=1 cargo run --bin rpfm_ui` opens the main window, Settings dialog and a table view without template errors in the log.

Status: completed 2026-11-26, with a different approach than planned.

- Every KDE class in the templates is declared as a `<customwidget>` with an `<extends>` base, so `QFormBuilder` already falls back to that base class (with a warning per widget). That left two real problems: `KMessageWidget` fell back to `QFrame`, which the fork's Qt-only `kmessage_widget_*` helpers (`dynamic_cast<QLabel*>`) silently ignored, so validation messages never appeared; and `KCollapsibleGroupBox` fell back to `QWidget`, losing its title.
- Instead of rewriting template files, the substitution happens at load time: `qt_rpfm_extensions` gains a `UiLoader` subclass of `QUiLoader` whose `createWidget` maps `KLineEdit`/`KComboBox`/`KColorCombo`/`KTextEdit`/`KMessageWidget`/`KCollapsibleGroupBox` to `QLineEdit`/`QComboBox`/`QComboBox`/`QTextEdit`/`kmessage_widget_new`/`QGroupBox` under `RPFM_NO_KDE` and defers to `QUiLoader` otherwise. `rpfm_ui_common::utils::load_template` uses it through `new_ui_loader`. Dev builds and the bundle load the same unmodified templates, so the perl rewrite in `build_macos.sh` is gone.
- The Qt-only `KMessageWidget` label now draws a coloured border per level (KDE's error/warning/info colours).
- Verified: zero `QFormBuilder` warnings in the log; Settings dialog loads (and auto-detects the WH3 Mac Steam install); New MyMod shows "Error: Mod name cannot contain spaces." in the substituted message widget. The two direct `QUiLoader::new_0a()` call sites in `rpfm_ui` (patch-column view, notes tip) load templates without KDE classes, so they are left alone.
- Not verified: the tools (Faction Painter, Unit Editor, Translator) that use `KColorCombo` and `KCollapsibleGroupBox`. They need the game schema and a dependencies cache first. Opening one without a schema shows the "no Schema" error twice, once as a Qt dialog and once as a native macOS alert; probably upstream behaviour, to be checked later.

## Step 5: Packaging

The fork's `install/macos/build_macos.sh` applies cleanly. It builds both binaries, lays out `target/macos/RPFM.app`, runs `macdeployqt` and ad-hoc signs. Use it unchanged for a first bundle.

Check: `open target/macos/RPFM.app` launches on a machine without Homebrew Qt on the path (or with `DYLD_PRINT_LIBRARIES=1` showing only bundled frameworks).

Status: completed 2026-11-26.

- The script works as-is up to `macdeployqt`, which left two things unresolved with Homebrew's split Qt: `libbrotlidec` kept an `@rpath/libbrotlicommon` reference, and `QtSvg` was never bundled although the SVG icon engine plugin was copied, so every SVG icon (GitHub, Discord, Breeze theme icons) was blank in the bundle. `macdeployqt` only resolves `@rpath` against rpaths it has already used, and nothing in RPFM links `QtSvg` directly.
- Fixed in `build_macos.sh`: the Qt lib dir is added as a temporary rpath on the copied binary so `macdeployqt` can resolve Homebrew's `@rpath` dependencies, and removed again before signing; `libqsvg.dylib` is pre-copied into `PlugIns/imageformats` and passed as `-executable`, which makes `macdeployqt` deploy `QtSvg` and then the icon engine. `macdeployqt.log` is now empty. The script also drops the `qt@6` prefix lookup (that formula is not installed) and points its hints at `qtbase qttools qtsvg` / `pkgconf`.
- Verified: `DYLD_PRINT_LIBRARIES=1` on the bundled binary shows zero libraries from `/opt/homebrew`; `QtSvg`, `libqsvg` and `libqsvgicon` load from the bundle; SVG icons render; Settings opens (templates from `Contents/Resources/ui`); `open target/macos/RPFM.app` launches UI and server; `codesign --verify --deep --strict` passes. Bundle is 199 MB. Release config lives in `~/Library/Application Support/com.FrodoWazEre.rpfm`.
- Not done: no `.icns` app icon (only `icons/rpfm.png` and `rpfm.ico` exist), no DMG, no notarization. The bundle is ad-hoc signed, so Gatekeeper will block it on other machines until the user right-clicks Open.

## Step 6: Mac game paths

The fork only adds Feral's WARHAMMER III path. Frodo's guidance (issue #293): add Mac `InstallData` entries in `rpfm_lib/src/games/supported_games.rs` and extend `install_type` in `rpfm_lib/src/games/mod.rs`. Cover the Steam macOS install locations for the games that have native Mac versions, and the Feral launcher layouts.

Status: completed 2026-11-26.

- Every Feral Mac port on Steam uses the same shape: `<Game>.app` next to a `<Game>Data` folder holding what other platforms keep under `data`. Layouts were taken from the macOS depot file lists on SteamDB (app depot for the bundle name, data depot for the folder); WH3's was verified against the local install. Shogun 2 Complete Edition, Pharaoh, Pharaoh Dynasties and Arena have no Mac depot and get no entry.
- Entries are derived instead of duplicated: `mac_steam_install_data(base, app, data_path)` clones the game's Linux entry (Windows for Troy, Rome 2 and Napoleon, which have no Linux port) and relocates the paths, so pack lists, ids and manifest settings stay in one place. The WH3 entry from the fork was replaced by the derived one.

| Game | Bundle | Data folder |
|---|---|---|
| Warhammer III | `Total War WARHAMMER III.app` | `TotalWarhammer3Data/data` |
| Troy | `A Total War Saga TROY.app` | `TroyData/data` |
| Three Kingdoms | `Three Kingdoms.app` | `ThreeKingdomsData/data` |
| Warhammer II | `Total War WARHAMMER II.app` | `TotalWarhammer2Data/data` |
| Warhammer | `Total War Warhammer.app` | `TotalWarhammerData/data` |
| Thrones of Britannia | `Thrones of Britannia.app` | `ThronesOfBritanniaData/data` |
| Attila | `Total War ATTILA.app` | `TotalWarAttilaData/data` |
| Rome II | `Total War ROME II.app` | `TotalWarRome2Data/data` |
| Shogun 2 | `Total War SHOGUN 2.app` | `Shogun2Data/Data` |
| Napoleon | `Napoleon Total War.app` | `NapoleonData/Data` |
| Empire | `Empire Total War.app` | `EmpireData/data` |

- Mac entries set `config_folder: None`. `GameInfo::config_path` builds the path with `ProjectDirs`, which on macOS does not match Feral's layout (`~/Library/Application Support/Feral Interactive/<Game>/VFS/User/AppData/Roaming/The Creative Assembly/<Game>`), so a wrong path would only mislead the startpos builder. Teaching `config_path` the Feral VFS layout is a follow-up.
- Tests in `rpfm_lib/src/games/games_test.rs` build each layout in a temp dir and check install type, data/mods paths and Steam id, plus one test that the derived entry shares packs, ids and manifest settings with its base. Only WH3 is verified against a real install; the other ten are depot-derived until a Mac user with the game confirms them.

## Step 7 (optional): KDE Frameworks 6 from source

Only start this once steps 1 to 5 produce a working no-KDE binary, so KF6 problems cannot be confused with Ritual or Qt problems.

### Dependency closure

RPFM links six frameworks and includes headers from eight more, but `KTextEditor` requires `KParts`, `KParts` requires `KIO`, and `KIO` pulls in most of the rest. On macOS the closure is 26 frameworks plus `extra-cmake-modules`. Build order, each tier depending only on earlier tiers:

| Tier | Frameworks |
|---|---|
| 0 | `extra-cmake-modules`, `kcoreaddons`, `kconfig`, `kcodecs`, `karchive`, `ki18n`, `kwidgetsaddons`, `kitemviews`, `kguiaddons`, `kwindowsystem`, `breeze-icons`, `syntax-highlighting`, `sonnet`, `solid`, `kcrash`, `knotifications` |
| 1 | `kcolorscheme`, `kcompletion`, `kbookmarks`, `kservice`, `kconfigwidgets` |
| 2 | `kiconthemes`, `kjobwidgets`, `kxmlgui` |
| 3 | `kio` |
| 4 | `kparts` |
| 5 | `ktexteditor` |

Not needed on macOS: `kdbusaddons` and `kglobalaccel` (`USE_DBUS` defaults to OFF on Apple in `kxmlgui`, `kio` and `kiconthemes`), `kauth` (disable in `ktexteditor`), `kdoctools` and `kded` (optional).

### Requirements

- KF 6.32.0 (current release) needs Qt >= 6.10. Homebrew `qtbase` 6.12 satisfies it.
- Qt modules used: Core, Gui, Widgets, Xml, Network, Concurrent, Svg, PrintSupport, Qml, TextToSpeech, plus `Qt6GuiPrivate` headers for `kio`, `kwindowsystem` and `kguiaddons`. On top of step 1: `brew install qtspeech` (Qml comes with `qttools`). Verify private headers exist with `ls /opt/homebrew/lib/QtGui.framework/Headers/$(qmake6 -query QT_VERSION)/QtGui/private`.
- `gettext` (for `ki18n`), Perl (system, for `syntax-highlighting`), `ninja` or `make`.

### Build loop

```bash
export KF6_PREFIX="$HOME/kf6"
export CMAKE_PREFIX_PATH="$(brew --prefix qt):$KF6_PREFIX"

for fw in extra-cmake-modules kcoreaddons kconfig kcodecs karchive ki18n kwidgetsaddons \
          kitemviews kguiaddons kwindowsystem breeze-icons syntax-highlighting sonnet solid \
          kcrash knotifications kcolorscheme kcompletion kbookmarks kservice kconfigwidgets \
          kiconthemes kjobwidgets kxmlgui kio kparts ktexteditor; do
    git clone -q --depth 1 --branch v6.32.0 "https://invent.kde.org/frameworks/$fw.git"
    cmake -S "$fw" -B "$fw/build" -G Ninja \
        -DCMAKE_BUILD_TYPE=Release \
        -DCMAKE_INSTALL_PREFIX="$KF6_PREFIX" \
        -DCMAKE_INSTALL_RPATH="@executable_path/../Frameworks" \
        -DBUILD_TESTING=OFF -DBUILD_QCH=OFF
    cmake --build "$fw/build" && cmake --install "$fw/build"
done
```

Per-framework extras: `breeze-icons` needs `-DWITH_ICON_GENERATION=OFF` (avoids a Python `lxml` dependency); `ktexteditor` needs `-DENABLE_KAUTH=OFF`.

Expect 30 to 60 minutes on Apple Silicon. The frameworks most likely to need a macOS patch are `kwindowsystem`, `kguiaddons` and `kio`; the rest is plain Qt widget code.

Alternative: KDE Craft supports macOS and is how the Windows build gets KF6 (hence the `C:/CraftRoot/include/KF6/...` paths in the `.pro` file). It builds its own Qt, so RPFM would have to use `~/CraftRoot/bin/qmake6` instead of Homebrew's. Multi-hour bootstrap and 20+ GB on disk. Fall back to it only if the loop above keeps breaking.

### RPFM-side changes

- `3rdparty/src/qt_rpfm_extensions/qt_rpfm_extensions.pro`: add a `macx` branch that reads a `KF6_PREFIX` qmake variable and uses `$$KF6_PREFIX/include/KF6/$$mod` for includes and `-L$$KF6_PREFIX/lib` for libraries.
- `rpfm_ui/build.rs`: on macOS, when `KF6_PREFIX` is set, emit `cargo:rustc-link-search=native=$KF6_PREFIX/lib` and pass `KF6_PREFIX=...` to qmake. When unset, keep using the `RPFM_NO_KDE` path.
- `install/macos/build_macos.sh`: `macdeployqt` only follows Qt frameworks. Copy `libKF6*.dylib` into `Contents/Frameworks` (the `CMAKE_INSTALL_RPATH` above makes them resolve without `install_name_tool`). Bundle `$KF6_PREFIX/lib/plugins/kf6/designer/*.dylib` into `Contents/PlugIns/designer` so `QUiLoader` can create the K* widgets in the templates, and the Sonnet `NSSpellChecker` plugin if spellcheck is wanted. `KSyntaxHighlighting` compiles its definitions into the library, so no data files are needed for highlighting.
- Dev runs: set `QT_PLUGIN_PATH=$KF6_PREFIX/lib/plugins` so the designer plugins are found without a bundle.

With KF6 in place the four `text_editor.cpp` stubs from step 2 are dead code on the KDE path, and the template rewrite from step 4 is skipped.

## Trade-offs of the no-KDE build (steps 1 to 5)

- Plain `QPlainTextEdit` instead of KTextEditor: no syntax highlighting, no KDE text editor config dialog.
- No KDE shortcuts editor; the fork provides a basic Qt replacement.
- `KMessageWidget` becomes a `QLabel`, `KColorCombo` a `QComboBox`.
- Ad-hoc signed, not notarized. Users must right-click and Open, or clear the quarantine attribute.
- Not built or tested in CI.
