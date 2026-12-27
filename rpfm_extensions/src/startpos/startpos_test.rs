//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use rpfm_lib::files::Decodeable;
use rpfm_lib::files::esf::ESF;
use rpfm_lib::games::supported_games::{SupportedGames, KEY_ATTILA};
use rpfm_lib::schema::Schema;

use rpfm_startpos::extract::script_values;

use super::*;

/// Returns the path of a file of the startpos test data folder: the one of `rpfm_startpos`'s tests, with Attila's
/// dependencies cache as `att.pak` and its folder as `game`.
fn test_data_path(file_name: &str) -> PathBuf {
    let folder = std::env::var("RPFM_STARTPOS_TEST_DATA").expect("set RPFM_STARTPOS_TEST_DATA to run this test");
    PathBuf::from(folder).join(file_name)
}

#[test]
#[ignore = "needs the game data, see test_data_path"]
fn test_script_values_match_the_game_startposes() {
    let games = SupportedGames::default();
    let game = games.game(KEY_ATTILA).unwrap();
    let schema = Schema::load(&test_data_path("schema.ron"), None).unwrap();
    let mut dependencies = Dependencies::load(&test_data_path("att.pak"), &Some(schema.clone())).unwrap();
    dependencies.rebuild(&Some(schema.clone()), &[], None, game, &test_data_path("game"), Path::new("")).unwrap();

    // cha_attila's scripts are in charlemagne.pack, passed directly so the test doesn't depend on the cache having it.
    // bel_attila's aren't in any installed pack.
    let charlemagne = test_data_path("game").join("data").join("charlemagne.pack");
    let charlemagne = Pack::read_and_merge(&[charlemagne], game, true, false, false).unwrap();
    for (campaign, pack) in [("main_attila", &Pack::default()), ("pro_attila", &Pack::default()), ("cha_attila", &charlemagne)] {
        let theirs = ESF::decode(&mut BufReader::new(File::open(test_data_path("game").join("data").join(CAMPAIGNS_FOLDER).join(campaign).join("startpos.esf")).unwrap()), &None).unwrap();

        let ours = PackAndGame::new(pack, &dependencies).script_values(campaign).unwrap();

        assert_eq!(ours, script_values(&theirs).unwrap(), "{campaign}");
    }
}

