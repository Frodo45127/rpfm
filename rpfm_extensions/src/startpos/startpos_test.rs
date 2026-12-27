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
use rpfm_lib::files::esf::{NodeType, RecordNode, ESF};
use rpfm_lib::games::supported_games::{SupportedGames, KEY_ATTILA};
use rpfm_lib::schema::Schema;

use super::*;

/// Returns the path of a file of the startpos test data folder: the one of `rpfm_startpos`'s tests, with Attila's
/// dependencies cache as `att.pak` and its folder as `game`.
fn test_data_path(file_name: &str) -> PathBuf {
    let folder = std::env::var("RPFM_STARTPOS_TEST_DATA").expect("set RPFM_STARTPOS_TEST_DATA to run this test");
    PathBuf::from(folder).join(file_name)
}

/// Returns the child records of a record, in order.
fn child_records(record: &RecordNode) -> impl Iterator<Item = &RecordNode> {
    record.children().iter().flatten().filter_map(|node| match node {
        NodeType::Record(child) => Some(child.as_ref()),
        _ => None,
    })
}

/// Returns the script variables of a startpos, in order.
fn startpos_script_values(startpos: &ESF) -> Vec<(String, ScriptValue)> {
    let NodeType::Record(root) = startpos.root_node() else { panic!("the startpos root isn't a record") };
    let restrictions = ["CAMPAIGN_ENV", "CAMPAIGN_MODEL", "EPISODIC_RESTRICTIONS", "SCRIPT_VARIABLES"].iter()
        .fold(root.as_ref(), |record, name| child_records(record).find(|child| child.name() == name).unwrap());
    child_records(restrictions).map(|variable| {
        let value = match &variable.children()[0][1] {
            NodeType::Bool(value) => ScriptValue::Bool(*value.value()),
            NodeType::I32(value) => ScriptValue::Integer(*value.value()),
            NodeType::Ascii(value) => ScriptValue::String(value.to_owned()),
            other => panic!("unexpected script variable {other:?}"),
        };
        (variable.name().to_owned(), value)
    }).collect()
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

        assert_eq!(ours, startpos_script_values(&theirs), "{campaign}");
    }
}

