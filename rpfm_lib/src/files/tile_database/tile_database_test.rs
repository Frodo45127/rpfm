//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for decoding/encoding `TileDatabase` files.

use std::io::{BufReader, BufWriter, Write};
use std::fs::File;

use crate::binary::ReadBytes;
use crate::files::*;

use super::TileDatabase;

#[test]
fn test_tile_database_att() {
    let path_1 = "../test_files/test_decode_tile_database.bin";
    let path_2 = "../test_files/test_encode_tile_database.bin";
    let mut reader = BufReader::new(File::open(path_1).unwrap());

    let mut decodeable_extra_data = DecodeableExtraData::default();
    decodeable_extra_data.file_name = Some("test_decode_tile_database.bin");

    let data_len = reader.len().unwrap();
    let before = reader.read_slice(data_len as usize, true).unwrap();
    let mut data = TileDatabase::decode(&mut reader, &Some(decodeable_extra_data)).unwrap();

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();

    let mut writer = BufWriter::new(File::create(path_2).unwrap());
    writer.write_all(&after).unwrap();

    assert_eq!(before, after);
}

/// Reads the Assembly Kit sample: its settings, and its tiles in file name order.
fn assembly_kit_sample() -> (String, Vec<String>) {
    let dir = "../test_files/tile_database_ak";
    let settings = std::fs::read_to_string(format!("{dir}/_settings.xml")).unwrap();
    let mut paths = std::fs::read_dir(format!("{dir}/TILES")).unwrap().map(|entry| entry.unwrap().path()).collect::<Vec<_>>();
    paths.sort();

    (settings, paths.iter().map(|path| std::fs::read_to_string(path).unwrap()).collect())
}

#[test]
fn test_tile_database_from_assembly_kit() {
    let (settings, tiles) = assembly_kit_sample();
    let tiles = tiles.iter().map(|tile| tile.as_str()).collect::<Vec<_>>();
    let mut database = TileDatabase::from_assembly_kit(&settings, &tiles, None, true).unwrap();

    // Larger tiles first.
    let locations = database.tiles().iter().map(|tile| tile.location().rsplit('\\').next().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(locations, ["8x8", "4x4", "3x1"]);
    assert_eq!(database.tile_sets().last().unwrap().name(), "user");

    // What BOB writes from the same sources.
    let mut encoded = vec![];
    database.encode(&mut encoded, &None).unwrap();
    assert_eq!(encoded, std::fs::read("../test_files/tile_database_ak/expected_tile_database.bin").unwrap());
}

#[test]
fn test_tile_database_from_assembly_kit_order() {
    let (settings, tiles) = assembly_kit_sample();
    let tiles = tiles.iter().map(|tile| tile.as_str()).collect::<Vec<_>>();
    let database = TileDatabase::from_assembly_kit(&settings, &tiles, None, false).unwrap();
    assert!(database.tile_sets().iter().all(|tile_set| tile_set.name() != "user"));

    let mut order = database.tiles().iter().map(|tile| tile.location().to_owned()).collect::<Vec<_>>();
    order.reverse();
    let reversed = TileDatabase::from_assembly_kit(&settings, &tiles, Some(&order), false).unwrap();
    assert_eq!(reversed.tiles().iter().map(|tile| tile.location().to_owned()).collect::<Vec<_>>(), order);

    order.pop();
    assert!(TileDatabase::from_assembly_kit(&settings, &tiles, Some(&order), false).is_err());
    assert!(TileDatabase::from_assembly_kit("<TILE_DATABASE>", &tiles, None, false).is_err());
}

/// Removes every `name="..."` attribute from an XML text.
fn without_attribute(xml: &str, name: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    let start = format!(" {name}=\"");
    while let Some(at) = rest.find(&start) {
        out.push_str(&rest[..at]);
        let value_end = rest[at + start.len()..].find('"').unwrap();
        rest = &rest[at + start.len() + value_end + 1..];
    }

    out.push_str(rest);
    out
}

/// Applies `edit` to the start tag of every `<tag ...>` element of an XML text.
fn edit_elements(xml: &str, tag: &str, edit: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut rest = xml;
    let start = format!("<{tag} ");
    while let Some(at) = rest.find(&start) {
        out.push_str(&rest[..at]);
        let end = at + rest[at..].find('>').unwrap();
        out.push_str(&edit(&rest[at..end]));
        rest = &rest[end..];
    }

    out.push_str(rest);
    out
}

#[test]
fn test_tile_database_from_assembly_kit_campaign_versions() {
    let (settings, tiles) = assembly_kit_sample();
    let tiles = tiles.iter().map(|tile| tile.as_str()).collect::<Vec<_>>();

    // The campaign kits' settings: render params version 3 and climates version 1, without the attributes later versions added.
    let added = ["campaign_sea_transparency_scale", "campaign_sea_uv_scale", "campaign_lake_transparency_scale", "near_distance_detail_distance",
        "near_distance_detail_scale", "near_distance_detail_strength", "mid_distance_detail_near_lq", "grass_alpha_add", "grass_alpha_mul",
        "destruction_climate"];
    let mut campaign = edit_elements(&settings, "RENDER_PARAMS", |element| {
        without_attribute(element, "serialise_version").replacen("<RENDER_PARAMS ", "<RENDER_PARAMS serialise_version=\"3\" ", 1)
    });
    campaign = edit_elements(&campaign, "CLIMATE", |element| {
        without_attribute(element, "serialise_version").replacen("<CLIMATE ", "<CLIMATE serialise_version=\"1\" ", 1)
    });
    for name in added {
        campaign = without_attribute(&campaign, name);
    }

    let database = TileDatabase::from_assembly_kit(&campaign, &tiles, None, false).unwrap();
    assert_eq!(*database.render_params().serialise_version(), 3);
    assert_eq!(*database.render_params().campaign_sea_uv_scale(), 0.0);
    assert!(database.climates().iter().all(|climate| *climate.serialise_version() == 1 && climate.destruction_climate().is_empty()));
    assert_eq!(database.tiles().len(), tiles.len());

    // At the battle kits' versions the attributes are required.
    let battle = without_attribute(&settings, "campaign_sea_uv_scale");
    assert!(TileDatabase::from_assembly_kit(&battle, &tiles, None, false).is_err());
    let battle = without_attribute(&settings, "grass_alpha_add");
    assert!(TileDatabase::from_assembly_kit(&battle, &tiles, None, false).is_err());
}
