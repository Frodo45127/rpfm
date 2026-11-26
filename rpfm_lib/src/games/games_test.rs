//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for game install detection.

use std::fs::{create_dir_all, write};

use super::*;

#[test]
fn detects_warhammer_3_macos_steam_layout() {
    let temp_dir = tempfile::tempdir().unwrap();
    let game_path = temp_dir.path();

    create_dir_all(game_path.join("Total War WARHAMMER III.app/Contents/MacOS")).unwrap();
    create_dir_all(game_path.join("TotalWarhammer3Data/data/localisation/en")).unwrap();
    write(game_path.join("TotalWarhammer3Data/data/manifest.txt"), "").unwrap();

    let games = SupportedGames::default();
    let game = games.game(KEY_WARHAMMER_3).unwrap();

    assert_eq!(game.install_type(game_path).unwrap(), InstallType::MacSteam);
    assert_eq!(game.data_path(game_path).unwrap(), game_path.join("TotalWarhammer3Data/data"));
    assert_eq!(game.language_path(game_path).unwrap(), game_path.join("TotalWarhammer3Data/data/localisation/en"));
    assert_eq!(game.local_mods_path(game_path).unwrap(), game_path.join("TotalWarhammer3Data/data"));
    assert_eq!(game.steam_id(game_path).unwrap(), 1_142_710);
    assert_eq!(game.game_launch_command(game_path).unwrap(), "steam://rungameid/1142710");
}
