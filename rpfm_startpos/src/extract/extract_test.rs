//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use rpfm_lib::files::table::DecodedData;
use rpfm_lib::schema::{Definition, Field, FieldType};

use super::*;
use super::compare::{compare_tables, TableComparison};
use crate::startpos_test::{test_data_esf, test_data_path, test_data_tables, test_region_map, test_startpos, TEST_CAMPAIGN};
use crate::tables::Table;
use crate::world::legacy::legacy_test::overrides_from_pack;
use crate::writer::writer_test::write_test_startpos;

/// Share of the original values each extracted table must get back. Raised as the extraction covers more. The lowest
/// tables lose values the startpos doesn't keep: settlement links of dead characters, and clamped loyalties.
const MIN_TABLE_MATCH_RATIO: f64 = 0.93;

/// Tables of a generated startpos that differ from the game's, with the share of their values that must match. The
/// others must match fully. The differences come from the game's RNG (the loyalty of the dead).
const GENERATED_MATCH_RATIOS: [(&str, f64); 1] = [("start_pos_characters", 0.997)];

/// Extracts the tables of a startpos and compares them with the test data's tables.
fn extract_and_compare(startpos: &ESF, layout: &StartposLayout) -> Vec<TableComparison> {
    let schema = Schema::load(&test_data_path("schema.ron"), None).unwrap();
    let extracted = extract_tables(startpos, layout, test_data_tables(), test_region_map()).unwrap();
    assert_eq!(extracted.campaign(), TEST_CAMPAIGN);
    compare_tables(test_data_tables(), &extracted, &schema).unwrap()
}

/// Checks that every table gets back enough of the original values, and no rows the original tables lack.
pub(crate) fn assert_matches(comparisons: &[TableComparison]) {
    let report = comparisons.iter().map(ToString::to_string).collect::<String>();
    for comparison in comparisons {
        assert!(comparison.match_ratio() >= MIN_TABLE_MATCH_RATIO, "{} gets back too few values:\n{report}", comparison.table());
        assert!(comparison.extra_rows().is_empty(), "{} has rows the tables lack:\n{report}", comparison.table());
    }
}

#[test]
fn test_rows_become_dbs_with_defaults_for_the_other_columns() {
    let mut definition = Definition::new(1, None);
    definition.set_fields(vec![
        Field { name: "key".to_owned(), field_type: FieldType::StringU8, is_key: true, ..Default::default() },
        Field { name: "value".to_owned(), field_type: FieldType::I32, ..Default::default() },
        Field { name: "flag".to_owned(), field_type: FieldType::Boolean, ..Default::default() },
    ]);
    let mut schema = Schema::default();
    schema.add_definition("start_pos_test_tables", &definition);

    let mut rows = TableRows::new(&["key", "flag", "unknown"]);
    rows.push(vec!["a".to_owned(), "true".to_owned(), "ignored".to_owned()]);
    let mut extracted = ExtractedTables { campaign: TEST_CAMPAIGN.to_owned(), ..Default::default() };
    extracted.insert("start_pos_test", rows);

    let dbs = extracted.to_dbs(&schema).unwrap();

    assert_eq!(dbs.len(), 1);
    assert_eq!(dbs[0].table_name(), "start_pos_test_tables");
    assert_eq!(dbs[0].data().to_vec(), vec![vec![DecodedData::StringU8("a".to_owned()), DecodedData::I32(0), DecodedData::Boolean(true)]]);
}

#[test]
fn test_tables_with_rows_and_without_definition_are_an_error() {
    let mut rows = TableRows::new(&["key"]);
    rows.push(vec!["a".to_owned()]);
    let mut extracted = ExtractedTables { campaign: TEST_CAMPAIGN.to_owned(), ..Default::default() };
    extracted.insert("start_pos_test", rows);

    assert!(extracted.to_dbs(&Schema::default()).is_err());
}

#[test]
fn test_empty_tables_without_definition_are_left_out() {
    let mut extracted = ExtractedTables { campaign: TEST_CAMPAIGN.to_owned(), ..Default::default() };
    extracted.insert("start_pos_test", TableRows::new(&["key"]));

    assert!(extracted.to_dbs(&Schema::default()).unwrap().is_empty());
}

#[test]
#[ignore = "needs the game data, see startpos_test.rs"]
fn test_tables_extracted_from_the_game_startpos_match_its_tables() {
    let layout = StartposLayout::from_esf(test_startpos()).unwrap();
    assert_matches(&extract_and_compare(test_startpos(), &layout));
}

#[test]
fn test_new_ids_skip_the_kept_ones() {
    let mut ids = Ids::default();
    ids.reserve(&["2".to_owned(), "3".to_owned()]);

    assert_eq!([ids.next(), ids.next(), ids.next()], ["1", "4", "5"]);
}

#[test]
#[ignore = "needs the game data, see startpos_test.rs"]
fn test_generals_naming_their_force_keep_their_id() {
    let layout = StartposLayout::from_esf(test_startpos()).unwrap();
    let extracted = extract_tables(test_startpos(), &layout, test_data_tables(), test_region_map()).unwrap();
    let names = |table: &Table| table.rows().map(|row| (row.str("ID").unwrap().into_owned(), row.str("Name").unwrap().into_owned())).collect::<HashMap<_, _>>();
    let original = names(test_data_tables().table("start_pos_characters").unwrap());
    let schema = Schema::load(&test_data_path("schema.ron"), None).unwrap();
    let extracted_tables = extracted.to_tables(&schema).unwrap();
    let extracted_names = names(extracted_tables.table("start_pos_characters").unwrap());

    let overrides = overrides_from_pack();
    assert!(!overrides.is_empty());
    let commanding = overrides.iter().filter(|id| extracted_names.get(*id).is_some_and(|name| *name == original[*id])).count();
    assert_eq!(commanding, overrides.len());
}

#[test]
#[ignore = "needs the game data, see startpos_test.rs"]
fn test_tables_extracted_from_a_generated_startpos_match_its_tables() {
    let (startpos, layout) = write_test_startpos();
    assert_matches(&extract_and_compare(&startpos, &layout));
}

#[test]
#[ignore = "needs the game data, see startpos_test.rs"]
fn test_tables_are_extracted_from_every_game_startpos() {
    let campaigns = std::fs::read_dir(test_data_path("game/data/campaigns")).unwrap().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect::<Vec<_>>();
    assert!(!campaigns.is_empty());
    for campaign in campaigns {
        let startpos = test_data_esf(&format!("game/data/campaigns/{campaign}/startpos.esf"));
        let layout = StartposLayout::from_esf(&startpos).unwrap();

        let extracted = extract_tables(&startpos, &layout, test_data_tables(), test_region_map()).unwrap();

        assert_eq!(*extracted.campaign(), campaign);
        for table in ["start_pos_factions", "start_pos_regions", "start_pos_settlements", "start_pos_characters"] {
            assert!(!extracted.table(table).unwrap().rows().is_empty(), "{table} of {} is empty", extracted.campaign());
        }
    }
}

#[test]
#[ignore = "needs the game data, see startpos_test.rs"]
fn test_tables_of_a_generated_startpos_match_the_ones_of_the_game_startpos() {
    let schema = Schema::load(&test_data_path("schema.ron"), None).unwrap();
    let game_layout = StartposLayout::from_esf(test_startpos()).unwrap();
    let mut game_tables = extract_tables(test_startpos(), &game_layout, test_data_tables(), test_region_map()).unwrap().to_tables(&schema).unwrap();

    // The province of each region, to compare the values the build sums by province.
    let junctions = test_data_tables().table("region_to_province_junctions").unwrap();
    let rows = junctions.rows().map(|row| ["region", "province"].iter().map(|column| DecodedData::StringU8(row.str(column).unwrap().into_owned())).collect()).collect::<Vec<_>>();
    game_tables.add_rows("region_to_province_junctions", &["region", "province"], &rows).unwrap();

    let (startpos, layout) = write_test_startpos();
    let generated = extract_tables(&startpos, &layout, test_data_tables(), test_region_map()).unwrap();
    let comparisons = compare_tables(&game_tables, &generated, &schema).unwrap();

    let report = comparisons.iter().map(ToString::to_string).collect::<String>();
    for comparison in &comparisons {
        let minimum = GENERATED_MATCH_RATIOS.iter().find(|(table, _)| table == comparison.table()).map_or(1.0, |(_, ratio)| *ratio);
        assert!(comparison.match_ratio() >= minimum, "{} of the generated startpos differs from the game's:\n{report}", comparison.table());
    }
}
