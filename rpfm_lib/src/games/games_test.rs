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

#[test]
fn detects_feral_macos_steam_layouts() {
    let layouts = [
        (KEY_TROY, "A Total War Saga TROY.app", "TroyData/data", 1_099_410),
        (KEY_THREE_KINGDOMS, "Three Kingdoms.app", "ThreeKingdomsData/data", 779_340),
        (KEY_WARHAMMER_2, "Total War WARHAMMER II.app", "TotalWarhammer2Data/data", 594_570),
        (KEY_WARHAMMER, "Total War Warhammer.app", "TotalWarhammerData/data", 364_360),
        (KEY_THRONES_OF_BRITANNIA, "Thrones of Britannia.app", "ThronesOfBritanniaData/data", 712_100),
        (KEY_ATTILA, "Total War ATTILA.app", "TotalWarAttilaData/data", 325_610),
        (KEY_ROME_2, "Total War ROME II.app", "TotalWarRome2Data/data", 214_950),
        (KEY_SHOGUN_2, "Total War SHOGUN 2.app", "Shogun2Data/Data", 34_330),
        (KEY_NAPOLEON, "Napoleon Total War.app", "NapoleonData/Data", 34_030),
        (KEY_EMPIRE, "Empire Total War.app", "EmpireData/data", 10_500),
    ];

    let games = SupportedGames::default();
    for (key, app, data_path, steam_id) in layouts {
        let temp_dir = tempfile::tempdir().unwrap();
        let game_path = temp_dir.path();
        create_dir_all(game_path.join(app).join("Contents/MacOS")).unwrap();
        create_dir_all(game_path.join(data_path)).unwrap();

        let game = games.game(key).unwrap();
        assert_eq!(game.install_type(game_path).unwrap(), InstallType::MacSteam, "{key}");
        assert_eq!(game.data_path(game_path).unwrap(), game_path.join(data_path), "{key}");
        assert_eq!(game.local_mods_path(game_path).unwrap(), game_path.join(data_path), "{key}");
        assert_eq!(game.steam_id(game_path).unwrap(), steam_id, "{key}");
        assert!(game.language_path(game_path).unwrap().starts_with(game_path.join(data_path)), "{key}");
    }
}

#[test]
fn macos_install_data_shares_everything_but_paths_with_its_base() {
    let games = SupportedGames::default();
    let game = games.game(KEY_WARHAMMER_2).unwrap();
    let linux = game.install_data.get(&InstallType::LnxSteam).unwrap();
    let mac = game.install_data.get(&InstallType::MacSteam).unwrap();

    assert_eq!(mac.vanilla_packs(), linux.vanilla_packs());
    assert_eq!(mac.use_manifest(), linux.use_manifest());
    assert_eq!(mac.store_id(), linux.store_id());
    assert_eq!(mac.store_id_ak(), linux.store_id_ak());
    assert_eq!(mac.downloaded_mods_path(), linux.downloaded_mods_path());
    assert_eq!(mac.language_path(), "TotalWarhammer2Data/data/localisation");
    assert_eq!(mac.config_folder(), &None);
}
