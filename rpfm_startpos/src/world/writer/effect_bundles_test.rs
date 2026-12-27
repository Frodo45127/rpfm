//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use super::*;
use crate::startpos_test::test_startpos;
use crate::world::world_test::{add_table, fixture_tables, FIXTURE_CAMPAIGN};
use crate::world::writer::factions::FACTION_PATH;
use crate::world::CampaignIndex;

#[test]
fn test_factions_start_with_the_bundles_of_their_rows() {
    let mut tables = fixture_tables();
    add_table(&mut tables, "effect_bundles", &["key"], &[&["bundle_a"], &["bundle_b"]]);
    add_table(&mut tables, "start_pos_faction_effect_bundles", &["start_pos_faction", "effect_bundle", "duration"], &[
        &["1", "bundle_b", "5"],
        &["2", "bundle_a", "3"],
        &["1", "missing", "5"],
        &["1", "bundle_a", "0"],
    ]);
    let index = CampaignIndex::new(&tables, FIXTURE_CAMPAIGN).unwrap();

    let bundles = faction_effect_bundles(&tables, index.faction("fact_a").unwrap()).unwrap();

    assert_eq!(bundles, [("bundle_b".to_owned(), 5), ("bundle_a".to_owned(), 0)]);
}

#[test]
fn test_games_without_the_table_have_no_bundles() {
    let tables = fixture_tables();
    let index = CampaignIndex::new(&tables, FIXTURE_CAMPAIGN).unwrap();

    assert!(faction_effect_bundles(&tables, index.faction("fact_a").unwrap()).unwrap().is_empty());
}

#[test]
fn test_written_bundles_are_extracted_back() {
    let layout = StartposLayout::from_esf(test_startpos()).unwrap();
    let bundles = vec![("bundle_a".to_owned(), 5), ("bundle_b".to_owned(), 0)];

    let record = write_effect_bundles(&layout, FACTION_PATH, &bundles).unwrap();

    let NodeType::Record(block) = &record.children()[0][0] else { panic!("no block") };
    assert_eq!(block.children().len(), 2);
    assert_eq!(extract_effect_bundles(block), bundles);
}
