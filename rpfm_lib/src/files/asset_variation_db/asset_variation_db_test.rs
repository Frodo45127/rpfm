//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for decoding/encoding `AssetVariationDb` files.

use std::io::Cursor;

use crate::files::*;

use super::*;

const PATH_BIN: &str = "../test_files/asset_variation_db/test_decode_att.bin";
const PATH_XML: &str = "../test_files/asset_variation_db/test_decode_att.xml";
const PATH_XML_V3: &str = "../test_files/asset_variation_db/test_decode_v3.xml";
const PATH_ENVIRONMENT_MAP: &str = "../test_files/asset_variation_db/environment_map_att.xml";

fn load() -> AssetVariationDb {
    AssetVariationDb::decode(&mut Cursor::new(std::fs::read(PATH_BIN).unwrap()), &None).unwrap()
}

/// Every combination of one value per category, with the names of the files that match it.
fn matches_of_every_condition(db: &AssetVariationDb) -> Vec<(VariationQuery, Vec<String>)> {
    let mut queries = vec![VariationQuery::new()];
    for category in db.categories() {
        queries = queries.iter().flat_map(|query| category.values().iter().map(move |value| {
            let mut query = query.clone();
            query.insert(category.name().to_owned(), value.to_owned());
            query
        })).collect();
    }

    queries.into_iter()
        .map(|query| {
            let names = db.matches("environment", &query).variations.iter().map(|variation| variation.filename().to_owned()).collect();
            (query, names)
        })
        .collect()
}

#[test]
fn test_encode_asset_variation_db() {
    let before = std::fs::read(PATH_BIN).unwrap();
    let mut db = AssetVariationDb::decode(&mut Cursor::new(&before), &None).unwrap();

    let mut after = vec![];
    db.encode(&mut after, &None).unwrap();
    assert_eq!(before, after);
}

#[test]
fn test_decode_asset_variation_db_counts_bigger_than_the_file() {

    // Up to the count of categories, up to the one of entries, and up to the one of variations of an entry with an empty key.
    for fields in [&[1u16][..], &[1, 0, 0], &[1, 0, 0, 1, 0, 0, 1]] {
        let mut bytes = SIGNATURE.to_vec();
        bytes.extend(fields.iter().flat_map(|field| field.to_le_bytes()));
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());

        let result = AssetVariationDb::decode(&mut Cursor::new(&bytes), &None);
        assert!(matches!(result, Err(RLibError::IOError(_) | RLibError::DecodingStringSizeError(_))), "{fields:?}");
    }
}

#[test]
fn test_xml_asset_variation_db() {
    let db = load();
    let xml = std::fs::read_to_string(PATH_XML).unwrap();

    assert_eq!(AssetVariationDb::from_xml(&xml).unwrap(), db);
    assert_eq!(db.to_xml(), xml);
}

#[test]
fn test_xml_asset_variation_db_errors() {
    assert!(AssetVariationDb::from_xml("<other serialise_version='1'/>").is_err());
    assert!(AssetVariationDb::from_xml("<warscape_asset_variation_db serialise_version='1'>").is_err());

    let xml = load().to_xml();
    assert!(AssetVariationDb::from_xml(&xml.replacen("flags='", "flags='-", 1)).is_err());
    assert!(AssetVariationDb::from_xml(&xml.replacen("serialise_version='1'", "serialise_version='2'", 1)).is_err());
}

#[test]
fn test_matches_asset_variation_db() {
    let db = load();
    assert!(db.validate().is_empty());

    let mut query = VariationQuery::new();
    query.insert("map".to_owned(), "an_unlisted_map".to_owned());
    query.insert("precipitation".to_owned(), "snow".to_owned());

    // A value in no list makes the game's first query match nothing, so it asks again with the default map.
    let matches = db.matches("environment", &query);
    assert!(db.query_mask(&query).is_none());
    assert!(matches.used_default_map);
    assert!(!matches.variations.is_empty());
    assert!(matches.variations.iter().all(|variation| variation.flags() == &0 || variation.flags() & db.bit("precipitation", "snow") != 0));

    query.insert("map".to_owned(), "default_map".to_owned());
    assert_eq!(db.matches("environment", &query).variations, matches.variations);

    // An unknown value of any other category is not rescued by the default map.
    query.insert("precipitation".to_owned(), "an_unlisted_weather".to_owned());
    assert!(db.matches("environment", &query).variations.is_empty());

    // The game finds a value by name, whatever category the query puts it under.
    assert_eq!(db.value_bit("snow"), Some(db.bit("precipitation", "snow")));
    let mut moved = VariationQuery::new();
    moved.insert("season".to_owned(), "snow".to_owned());
    assert_eq!(db.query_mask(&moved), Some(db.bit("precipitation", "snow")));
}

#[test]
fn test_edit_categories_asset_variation_db() {
    let original = load();
    let mut db = original.clone();

    // A value in two categories: the game only ever uses the first.
    assert!(db.add_value("season", "snow").is_err());
    assert!(db.rename_value("season", "sp", "snow").is_err());

    // A clone allows exactly what its source allows.
    db.clone_value("climate", "ROME_Med", "TEST_Climate").unwrap();
    for variation in db.entries()[0].variations().iter().filter(|variation| variation.flags() != &0) {
        assert_eq!(variation.flags() & db.bit("climate", "ROME_Med") != 0, variation.flags() & db.bit("climate", "TEST_Climate") != 0);
    }

    db.remove_value("climate", "TEST_Climate").unwrap();
    assert_eq!(db, original);

    db.add_category("test_category").unwrap();
    db.add_value("test_category", "test_value").unwrap();
    db.rename_category("test_category", "renamed").unwrap();
    assert!(db.add_category("renamed").is_err());
    db.remove_category("renamed").unwrap();
    assert_eq!(db, original);
}

#[test]
fn test_edit_asset_variation_db() {
    let original = load();
    let before = matches_of_every_condition(&original);

    let mut db = original.clone();
    db.add_value("season", "test_season").unwrap();
    assert_eq!(db.category("season").unwrap().values().last().unwrap(), "test_season");

    // Conditions that don't use the new value keep their matches.
    let after = matches_of_every_condition(&db).into_iter()
        .filter(|(query, _)| query.get("season").is_none_or(|season| season != "test_season"))
        .collect::<Vec<_>>();
    assert_eq!(after, before);

    db.remove_value("season", "test_season").unwrap();
    assert_eq!(db, original);

    db.rename_value("season", "sp", "spring").unwrap();
    db.rename_value("season", "spring", "sp").unwrap();
    assert_eq!(db, original);

    assert!(db.add_value("season", "sp").is_err());
    assert!(db.add_value("not_a_category", "value").is_err());
    assert!(db.remove_value("map", "default_map").is_err());
    assert!(db.rename_value("season", "sp", "su").is_err());
}

#[test]
fn test_environment_map_asset_variation_db() {
    let xml = std::fs::read_to_string(PATH_ENVIRONMENT_MAP).unwrap();
    let db = AssetVariationDb::from_environment_map(&xml).unwrap();

    assert!(db.validate().is_empty());
    assert_eq!(db.categories().len(), 8);

    let entry = db.entry("environment").unwrap();
    assert_eq!(entry.variations().len(), xml.matches("<environment_file ").count());
    assert!(entry.variations().iter().all(|variation| !variation.filename().is_empty() && *variation.flags() != 0));
}

fn push_str(bytes: &mut Vec<u8>, string: &str) {
    bytes.extend_from_slice(&(string.len() as u16).to_le_bytes());
    bytes.extend_from_slice(string.as_bytes());
}

/// Filename, flags, display name and display colour of a variation.
type FakeVariation = (&'static str, u64, &'static str, [u8; 3]);

/// Returns a version 3 database, the same one the XML of version 3 has.
fn fake_v3() -> Vec<u8> {
    let categories: [(&str, &[&str]); 2] = [
        ("season", &["summer", "winter"]),
        ("weather", &["dry", "rain", "snow & ice"]),
    ];

    let mut bytes = SIGNATURE.to_vec();
    bytes.extend_from_slice(&3u16.to_le_bytes());
    bytes.extend_from_slice(&(-1234567i32).to_le_bytes());

    bytes.extend_from_slice(&(categories.len() as u32).to_le_bytes());
    for (name, values) in categories {
        bytes.extend_from_slice(&1u16.to_le_bytes());
        push_str(&mut bytes, name);
        bytes.extend_from_slice(&(values.len() as u32).to_le_bytes());
        for value in values {
            push_str(&mut bytes, value);
        }
    }

    let entries: [(&str, &[FakeVariation]); 2] = [
        ("battle", &[
            ("weather/test_winter.environment", 0b11110, "Test's winter", [255, 128, 1]),
            ("weather/test_summer.environment", 0b01101, "", [0, 0, 0]),
        ]),
        ("tiles\\test_tile\\", &[("tiles/test_tile/any.environment", 0b11111, "", [0, 0, 0])]),
    ];

    bytes.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (namespace, variations) in entries {
        bytes.extend_from_slice(&1u16.to_le_bytes());
        push_str(&mut bytes, namespace);
        push_str(&mut bytes, "environment");
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&(variations.len() as u32).to_le_bytes());
        for (filename, flags, display_name, display_colour) in variations {
            bytes.extend_from_slice(&4u16.to_le_bytes());
            push_str(&mut bytes, filename);
            bytes.extend_from_slice(&flags.to_le_bytes());
            push_str(&mut bytes, display_name);
            bytes.extend_from_slice(display_colour);
        }
    }

    bytes
}

/// Returns a version 3 database with a category of `count` values, `value_0` onwards, and a variation per value that only allows it.
fn one_variation_per_value(count: usize) -> AssetVariationDb {
    AssetVariationDb {
        serialise_version: 3,
        categories: vec![VariationCategory {
            name: "category".to_owned(),
            values: (0..count).map(|index| format!("value_{index}")).collect(),
        }],
        entries: vec![VariationEntry {
            namespace: "battle".to_owned(),
            key: "environment".to_owned(),
            variations: (0..count).map(|index| Variation { filename: format!("file_{index}"), flags: 1 << index, ..Default::default() }).collect(),
        }],
        ..Default::default()
    }
}

#[test]
fn test_encode_asset_variation_db_v3() {
    let before = fake_v3();
    let mut db = AssetVariationDb::decode(&mut Cursor::new(&before), &None).unwrap();

    assert_eq!(*db.serialise_version(), 3);
    assert_eq!(*db.meta_data_checksum(), -1234567);
    assert_eq!(db.categories().len(), 2);
    assert_eq!(db.category("weather").unwrap().values(), &["dry", "rain", "snow & ice"]);
    assert_eq!(db.entries().len(), 2);
    assert_eq!(db.entries()[0].namespace(), "battle");
    assert_eq!(db.entries()[0].key(), "environment");

    let variation = &db.entries()[0].variations()[0];
    assert_eq!(variation.filename(), "weather/test_winter.environment");
    assert_eq!(*variation.flags(), 0b11110);
    assert_eq!(variation.display_name(), "Test's winter");
    assert_eq!(*variation.display_colour(), [255, 128, 1]);
    assert!(db.validate().is_empty());

    let mut after = vec![];
    db.encode(&mut after, &None).unwrap();
    assert_eq!(before, after);
}

#[test]
fn test_decode_asset_variation_db_v3_bad() {
    let bytes = fake_v3();
    for size in 0..bytes.len() {
        assert!(AssetVariationDb::decode(&mut Cursor::new(&bytes[..size]), &None).is_err(), "{size} bytes");
    }

    let mut left_over = bytes.clone();
    left_over.push(0);
    assert!(AssetVariationDb::decode(&mut Cursor::new(&left_over), &None).is_err());

    let find = |string: &str| bytes.windows(string.len()).position(|window| window == string.as_bytes()).unwrap();
    let key = find("battle") - 4;
    let entry = find("environment") + "environment".len();
    let variation = find("weather/test_winter.environment") - 4;

    // The count of categories, and the versions of the first category, key, entry and variation.
    for (offset, wrong) in [(14, u32::MAX.to_le_bytes().as_slice()), (18, &[2, 0]), (key, &[2, 0]), (entry, &[2, 0]), (variation, &[6, 0])] {
        let mut bytes = bytes.clone();
        bytes[offset..offset + wrong.len()].copy_from_slice(wrong);
        assert!(AssetVariationDb::decode(&mut Cursor::new(&bytes), &None).is_err(), "offset {offset}");
    }
}

#[test]
fn test_xml_asset_variation_db_v3() {
    let db = AssetVariationDb::decode(&mut Cursor::new(fake_v3()), &None).unwrap();
    let xml = std::fs::read_to_string(PATH_XML_V3).unwrap();

    assert_eq!(AssetVariationDb::from_xml(&xml).unwrap(), db);
    assert_eq!(db.to_xml(), xml);
}

#[test]
fn test_xml_asset_variation_db_v3_errors() {
    let xml = std::fs::read_to_string(PATH_XML_V3).unwrap();
    let wrong = [
        ("meta_data_checksum='-1234567'", ""),
        ("<value>rain</value>", "<other>rain</other>"),
        ("namespace='battle'", ""),
        ("<variation serialise_version='4'", "<variation serialise_version='1'"),
        ("flags='30'", "flags='+30'"),
        ("flags='30'", "flags='18446744073709551616'"),
        ("display_r='255'", "display_r='256'"),
    ];

    for (from, to) in wrong {
        assert!(xml.contains(from), "{from}");
        assert!(AssetVariationDb::from_xml(&xml.replacen(from, to, 1)).is_err(), "{from} as {to}");
    }

    let error = AssetVariationDb::from_xml(&xml.replacen("flags='30'", "flags='none'", 1)).unwrap_err();
    assert!(error.to_string().contains("weather/test_winter.environment"));
}

#[test]
fn test_matches_asset_variation_db_v3() {
    let db = AssetVariationDb::decode(&mut Cursor::new(fake_v3()), &None).unwrap();
    let names = |namespace: &str, weather: &str| {
        let query = VariationQuery::from([("season".to_owned(), "summer".to_owned()), ("weather".to_owned(), weather.to_owned())]);
        let matches = db.matches_in(namespace, "environment", &query);

        // There's no category for maps, so there's no default map to ask for.
        assert!(!matches.used_default_map);
        matches.variations.iter().map(|variation| variation.filename().to_owned()).collect::<Vec<_>>()
    };

    assert_eq!(names("battle", "rain"), ["weather/test_summer.environment"]);
    assert!(names("battle", "snow & ice").is_empty());
    assert_eq!(names("tiles\\test_tile\\", "snow & ice"), ["tiles/test_tile/any.environment"]);
    assert!(names("campaign", "rain").is_empty());
}

#[test]
fn test_flag_bits_asset_variation_db_v3() {
    let mut db = one_variation_per_value(40);
    let names = |db: &AssetVariationDb, value: &str| {
        let query = VariationQuery::from([("category".to_owned(), value.to_owned())]);
        db.matches("environment", &query).variations.iter().map(|variation| variation.filename().to_owned()).collect::<Vec<_>>()
    };

    assert_eq!(db.flag_bits(), 64);
    assert_eq!(names(&db, "value_1"), ["file_1"]);
    assert_eq!(names(&db, "value_33"), ["file_33"]);
    assert_eq!(db.bit("category", "value_33"), 1 << 33);
    assert_eq!(db.allowed_values(1 << 33), [("category", vec!["value_33"])]);
    assert_eq!(db.flags_for(&BTreeMap::from([("category".to_owned(), vec!["value_33".to_owned()])])), 1 << 33);
    assert!(db.validate().is_empty());

    let mut bytes = vec![];
    db.encode(&mut bytes, &None).unwrap();
    assert_eq!(AssetVariationDb::decode(&mut Cursor::new(&bytes), &None).unwrap(), db);
    assert_eq!(AssetVariationDb::from_xml(&db.to_xml()).unwrap(), db);

    // Values after a removed one keep their files.
    db.remove_value("category", "value_0").unwrap_err();
    db.entries_mut()[0].variations_mut().remove(0);
    db.remove_value("category", "value_0").unwrap();
    assert_eq!(names(&db, "value_39"), ["file_39"]);

    for index in 40..65 {
        db.add_value("category", &format!("value_{index}")).unwrap();
    }

    assert_eq!(db.value_count(), 64);
    assert!(db.add_value("category", "one_too_many").is_err());

    // A file can have more values than bits.
    db.categories_mut()[0].values_mut().push("one_too_many".to_owned());
    assert_eq!(db.validate().len(), 1);
    assert_eq!(AssetVariationDb::from_xml(&db.to_xml()).unwrap(), db);
}

#[test]
fn test_validate_asset_variation_db_category_without_allowed_values() {
    let problems = |mut db: AssetVariationDb| {
        db.entries_mut()[0].variations_mut()[0].set_flags(1);
        db.validate().len()
    };

    assert_eq!(problems(load()), 1);
    assert_eq!(problems(AssetVariationDb::decode(&mut Cursor::new(fake_v3()), &None).unwrap()), 0);
}

#[test]
fn test_encode_asset_variation_db_v1_flags_too_big() {
    let mut db = load();
    db.entries_mut()[0].variations_mut()[0].set_flags(1 << 32);

    assert!(db.encode(&mut vec![], &None).is_err());
}
