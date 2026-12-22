//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for the `Bmd` files of Three Kingdoms, which are decoded as a tree.

use std::io::Cursor;
use std::path::Path;

use crate::files::{Decodeable, Encodeable};
use crate::files::bmd::Bmd;

use super::*;

/// Elements whose layout is unknown, as no file has any.
const UNKNOWN_ELEMENTS: [&str; 7] = [
    "BMD_OUTLINE", "BMD_ROAD_SPLINE", "DIRECTED_POINT", "LINE", "LITE_BUILDING_OUTLINE", "TERRAIN_BLEND_TRIANGLE", "ZONE_LINE",
];

/// Bytes of a list without elements.
const EMPTY: &[u8] = &[0, 0, 0, 0];

/// Bytes of a list of version 1 without elements.
const EMPTY_V1: &[u8] = &[1, 0, 0, 0, 0, 0];

/// Bytes of the meta tags of an element without any of them.
const META_TAGS: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// Lists of a file, in order: their tag, the first version of the file with them, and their bytes without elements.
const LISTS: [(&str, u16, &[u8]); 40] = [
    ("META_TAG_KEYS", 29, &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    ("META_DATA_KEYS", 28, EMPTY_V1),
    ("PREMERGE_DATA", 31, &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    ("BATTLEFIELD_BUILDING_LIST", 27, EMPTY_V1),
    ("BATTLEFIELD_BUILDING_LIST_FAR", 27, EMPTY_V1),
    ("CAPTURE_LOCATION_SET", 27, &[3, 0, 0, 0, 0, 0]),
    ("EF_LINE_LIST", 27, EMPTY),
    ("GO_OUTLINES", 27, EMPTY),
    ("NON_TERRAIN_OUTLINES", 27, EMPTY),
    ("ZONES_TEMPLATE_LIST", 27, &[2, 0, 0, 0, 0, 0]),
    ("PREFAB_INSTANCE_LIST", 27, EMPTY_V1),
    ("BMD_OUTLINE_LIST", 27, EMPTY_V1),
    ("TERRAIN_OUTLINES", 27, EMPTY),
    ("LITE_BUILDING_OUTLINES", 27, EMPTY),
    ("CAMERA_ZONES", 27, EMPTY_V1),
    ("CIVILIAN_DEPLOYMENT_LIST", 27, EMPTY),
    ("CIVILIAN_SHELTER_LIST", 27, EMPTY),
    ("PROP_LIST", 27, &[2, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    ("PARTICLE_EMITTER_LIST", 27, EMPTY_V1),
    ("AI_HINTS", 27, &[1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]),
    ("LIGHT_PROBE_LIST", 27, EMPTY_V1),
    ("TERRAIN_STENCIL_TRIANGLE_LIST", 27, EMPTY_V1),
    ("POINT_LIGHT_LIST", 27, EMPTY_V1),
    ("BUILDING_PROJECTILE_EMITTER_LIST", 27, EMPTY_V1),
    ("PLAYABLE_AREA", 27, &[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1]),
    ("CUSTOM_MATERIAL_MESH_LIST", 27, EMPTY_V1),
    ("TERRAIN_STENCIL_BLEND_TRIANGLE_LIST", 27, EMPTY_V1),
    ("SPOT_LIGHT_LIST", 27, EMPTY_V1),
    ("SOUND_SHAPE_LIST", 27, EMPTY_V1),
    ("COMPOSITE_SCENE_LIST", 27, EMPTY_V1),
    ("BUILDING_SLOT_LIST", 27, EMPTY_V1),
    ("DEPLOYMENT_LIST", 27, EMPTY_V1),
    ("BMD_CATCHMENT_AREA_LIST", 27, EMPTY_V1),
    ("LF_FLATTEN_TRIANGLE_LIST", 27, &[2, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
    ("LF_FLATTEN_TRIANGLE_LIST_LIST", 35, EMPTY_V1),
    ("ENVIRONMENT_LIST", 35, EMPTY_V1),
    ("BMD_ROAD_SPLINE_LIST", 33, EMPTY_V1),
    ("LAYER_INSTANCE_LIST", 32, EMPTY_V1),
    ("TREE_LIST_REFERENCE_LIST", 27, EMPTY_V1),
    ("GRASS_LIST_REFERENCE_LIST", 27, EMPTY_V1),
];

/// Builds a file with the provided lists, and the rest of the lists of its version empty.
fn fake_file(version: u16, lists: &[(&str, &[u8])]) -> Vec<u8> {
    let mut data = b"FASTBIN0".to_vec();
    data.write_u16(version).unwrap();

    for (tag, first_version, empty) in LISTS {
        match lists.iter().find(|(known, _)| *known == tag) {
            Some((_, list)) => data.extend_from_slice(list),
            None if version >= first_version => data.extend_from_slice(empty),
            None => {}
        }
    }

    data
}

/// Bytes of the 12 values of a matrix: 0.5, 1.5, 2.5...
fn fake_transform() -> Vec<u8> {
    (0..12u8).flat_map(|value| (f32::from(value) + 0.5).to_le_bytes()).collect()
}

/// Bytes of a list with a building of version 14.
fn fake_buildings_v14() -> Vec<u8> {
    let mut data = vec![1, 0, 1, 0, 0, 0];
    data.write_u16(14).unwrap();
    data.write_sized_string_u8("gate_1").unwrap();
    data.extend_from_slice(META_TAGS);

    // The parent building: its version, and an index.
    data.write_u16(1).unwrap();
    data.write_i32(-1).unwrap();

    data.write_sized_string_u8("test_gate").unwrap();
    data.write_sized_string_u8("CENTRE").unwrap();
    data.extend_from_slice(&fake_transform());

    // The properties: their version, the building's id, the starting damage and 13 bools, of which only the seventh one is set.
    data.write_u16(7).unwrap();
    data.write_sized_string_u8("gate_1").unwrap();
    data.write_f32(0.25).unwrap();
    data.extend_from_slice(&[0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]);

    data.write_sized_string_u8("TERRAIN").unwrap();

    // The tint, the faction's colour, the alpha, and if the destruction is linked.
    data.extend_from_slice(&[1, 2, 3, 4]);
    data.extend_from_slice(&[5, 6, 7, 8]);
    data.extend_from_slice(&[9, 1]);
    data
}

/// Bytes of a list with a building of version 8, the one the oldest files have.
fn fake_buildings_v8() -> Vec<u8> {
    let mut data = vec![1, 0, 1, 0, 0, 0];
    data.write_u16(8).unwrap();
    data.write_sized_string_u8("gate_1").unwrap();
    data.write_u16(u16::MAX).unwrap();
    data.write_sized_string_u8("test_gate").unwrap();
    data.write_sized_string_u8("CENTRE").unwrap();
    data.extend_from_slice(&fake_transform());

    // The properties: their version, the building's id, the starting damage and 10 bools.
    data.write_u16(4).unwrap();
    data.write_sized_string_u8("gate_1").unwrap();
    data.write_f32(0.25).unwrap();
    data.extend_from_slice(&[0; 10]);

    data.write_sized_string_u8("TERRAIN").unwrap();
    data
}

/// Bytes of a list with a building slot, whose matrix has the bytes of the last lists of a version 27 file of Warhammer, all of them empty.
fn fake_building_slots() -> Vec<u8> {
    let mut data = vec![1, 0, 1, 0, 0, 0];
    data.write_u16(1).unwrap();
    data.write_u32(0).unwrap();
    data.write_sized_string_u8("").unwrap();

    // The versions and the counts of Warhammer's lists, then zeros up to the end of the matrix.
    for version in [1, 5, 1, 1, 1] {
        data.write_u16(version).unwrap();
        data.write_u32(0).unwrap();
    }

    data.extend_from_slice(&[0; 34]);
    data.write_sized_string_u8("TERRAIN").unwrap();
    data
}

/// Bytes of a list with a prop of version 20. The value of its `decal_tiling` is the one of the provided bits.
fn fake_props_v20(decal_tiling: u32) -> Vec<u8> {
    let mut data = vec![2, 0, 1, 0, 0, 0];
    data.write_sized_string_u8("test/tree.rigid_model_v2").unwrap();
    data.write_u32(1).unwrap();

    data.write_u16(20).unwrap();
    data.write_i32(0).unwrap();

    // The meta tags: their version, the flags and the mask.
    data.write_u16(1).unwrap();
    data.write_u64(1 << 40).unwrap();
    data.write_u64(u64::MAX).unwrap();
    data.extend_from_slice(&fake_transform());

    // From decal to animated, then the ones of the decals.
    data.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 1]);
    data.write_f32(-2.0).unwrap();
    data.write_u32(decal_tiling).unwrap();
    data.write_bool(false).unwrap();

    // The flags: their version, 3 bools, the meta datas with their own version, and another bool.
    data.write_u16(4).unwrap();
    data.extend_from_slice(&[0, 1, 0]);
    data.write_u16(1).unwrap();
    data.write_u32(3_000_000_000).unwrap();
    data.write_bool(true).unwrap();

    data.extend_from_slice(&[0, 0, 1, 0]);
    data.write_sized_string_u8("TERRAIN").unwrap();
    data.write_i32(-1).unwrap();
    data.extend_from_slice(&[1, 0]);

    // The tint, the faction's colour, the alpha, the parent building and the last 3 bools.
    data.extend_from_slice(&[1, 2, 3, 4]);
    data.extend_from_slice(&[5, 6, 7, 8]);
    data.write_u8(9).unwrap();
    data.write_u16(1).unwrap();
    data.write_i32(5).unwrap();
    data.extend_from_slice(&[0, 0, 1]);
    data
}

/// Bytes of a list with an outline of two points.
fn fake_outlines() -> Vec<u8> {
    let mut data = vec![1, 0, 0, 0, 2, 0, 0, 0];
    for value in [1.0, 2.0, 3.0, -4.0] {
        data.write_f32(value).unwrap();
    }
    data
}

/// Bytes of a list with a mesh of a vertex and an index.
fn fake_meshes() -> Vec<u8> {
    let mut data = vec![1, 0, 1, 0, 0, 0];
    data.write_u16(4).unwrap();
    data.write_u32(1).unwrap();
    for value in [1.0, 2.0, 3.0] {
        data.write_f32(value).unwrap();
    }
    data.write_u32(1).unwrap();
    data.write_u16(300).unwrap();
    data.write_sized_string_u8("test/ground.xml.material").unwrap();
    data.write_sized_string_u8("TERRAIN").unwrap();
    data.extend_from_slice(META_TAGS);
    data.write_u32(6).unwrap();
    data
}

/// Bytes of a file of version 35 with a building, a prop, an outline and a mesh.
fn fake_file_v35(decal_tiling: u32) -> Vec<u8> {
    fake_file(35, &[
        ("BATTLEFIELD_BUILDING_LIST", &fake_buildings_v14()),
        ("NON_TERRAIN_OUTLINES", &fake_outlines()),
        ("PROP_LIST", &fake_props_v20(decal_tiling)),
        ("CUSTOM_MATERIAL_MESH_LIST", &fake_meshes()),
    ])
}

/// Decodes a file.
fn decode(data: &[u8]) -> Result<Bmd> {
    Bmd::decode(&mut Cursor::new(data), &None)
}

/// Returns the tree of a file, after checking that it's written back as it was, and that its lists are empty.
fn round_trip(before: &[u8]) -> BmdNode {
    let mut bmd = decode(before).unwrap();
    let mut after = vec![];
    bmd.encode(&mut after, &None).unwrap();
    assert_eq!(before, after);

    let tree = bmd.tree_mut().take().unwrap();
    assert_eq!(bmd, Bmd { serialise_version: *bmd.serialise_version(), ..Default::default() });
    tree
}

/// Returns the only element with the provided tag.
fn only<'a>(tree: &'a BmdNode, tag: &str) -> &'a BmdNode {
    let mut found = vec![];
    tree.descendants(tag, &mut found);
    assert_eq!(found.len(), 1, "{tag}");
    found[0]
}

/// Checks that an element can't have another one like itself inside, as a broken file could nest them without end.
fn check_nesting(key: &'static str, parents: &[&str]) {
    assert!(!parents.contains(&key), "{key} is inside itself");

    let parents = [parents, &[key]].concat();
    for operation in LAYOUTS.get(key).into_iter().flat_map(|layouts| &layouts.versions).flat_map(|(_, operations)| operations) {
        if let Operation::Element(key) | Operation::List(_, key) | Operation::Items(key) = operation {
            check_nesting(key, &parents);
        }
    }
}

#[test]
fn test_layout_table() {
    let mut unknown = vec![];
    for (key, layouts) in LAYOUTS.iter() {
        let with_version = layouts.versions.iter().filter(|(version, _)| version.is_some()).count();
        assert!(with_version == layouts.versions.len() || layouts.versions.len() == 1, "{key} has layouts with and without version");

        for (_, operations) in &layouts.versions {
            assert!(!operations.is_empty(), "{key} is empty, so its list could be read without end");

            for operation in operations {
                match operation {
                    Operation::Element(child) => assert!(LAYOUTS.contains_key(child), "{child}, inside {key}, has no layout"),
                    Operation::List(_, item) | Operation::Items(item) if !LAYOUTS.contains_key(item) => unknown.push(*item),
                    Operation::List(..) | Operation::Items(_) | Operation::Attribute(..) | Operation::Text(_) => {}
                }
            }
        }
    }

    unknown.sort();
    unknown.dedup();
    assert_eq!(unknown, UNKNOWN_ELEMENTS);
    check_nesting(ROOT, &[]);
}

#[test]
fn test_encode_empty_file_of_every_version() {
    for version in [27, 28, 29, 30, 31, 32, 33, 35] {
        let tree = round_trip(&fake_file(version, &[]));
        assert_eq!(tree.attribute(SERIALISE_VERSION), Some(&BmdValue::U16(version)));

        let tags = tree.children().iter().map(|list| list.tag().as_str()).collect::<Vec<_>>();
        let expected = LISTS.iter().filter(|(_, first_version, _)| *first_version <= version).map(|(tag, _, _)| *tag).collect::<Vec<_>>();
        assert_eq!(tags, expected);
    }
}

#[test]
fn test_encode_v30_with_both_layouts() {
    let without_roads = round_trip(&fake_file(30, &[]));
    assert!(without_roads.child("BMD_ROAD_SPLINE_LIST").is_none());

    let with_roads = round_trip(&fake_file(30, &[("BMD_ROAD_SPLINE_LIST", EMPTY_V1)]));
    assert!(with_roads.child("BMD_ROAD_SPLINE_LIST").is_some());
    assert_eq!(with_roads.children().len(), without_roads.children().len() + 1);
}

#[test]
fn test_encode_v35() {
    let decal_tiling = f32::NAN.to_bits() | 0x1234;
    let tree = round_trip(&fake_file_v35(decal_tiling));

    let building = only(&tree, "BUILDING");
    assert_eq!(building.attribute(SERIALISE_VERSION), Some(&BmdValue::U16(14)));
    assert_eq!(building.attribute("building_key").and_then(BmdValue::as_str), Some("test_gate"));
    assert_eq!(building.attribute("alpha"), Some(&BmdValue::U8(9)));
    assert_eq!(building.attribute("destruction_is_linked"), Some(&BmdValue::Bool(true)));
    assert_eq!(building.attribute("parent_building_index"), None);
    assert_eq!(building.child("parent_building_reference").unwrap().attribute("building_index"), Some(&BmdValue::I32(-1)));
    assert_eq!(building.child("transform").unwrap().attribute("m32").and_then(BmdValue::as_f32), Some(11.5));
    assert_eq!(building.child("faction_colour").unwrap().attribute("r"), Some(&BmdValue::U8(5)));

    let properties = building.child("properties").unwrap();
    assert_eq!(properties.attribute("toggleable"), Some(&BmdValue::Bool(true)));
    assert_eq!(properties.attributes().iter().filter(|(_, value)| *value == BmdValue::Bool(true)).count(), 1);

    assert_eq!(only(&tree, "KEY").text().as_ref().and_then(BmdValue::as_str), Some("test/tree.rigid_model_v2"));
    let prop = only(&tree, "PROP");
    assert_eq!(prop.attribute("key_index").and_then(BmdValue::as_u64), Some(0));
    assert_eq!(prop.attribute("pdlc_mask"), Some(&BmdValue::I32(-1)));
    assert_eq!(prop.attribute("pdlc_mask").and_then(BmdValue::as_u64), None);
    assert_eq!(prop.attribute("decal_parallax_scale"), Some(&BmdValue::F32(-2.0)));
    assert_eq!(prop.attribute("decal_tiling").and_then(BmdValue::as_f32).map(f32::to_bits), Some(decal_tiling));
    assert_eq!(prop.attribute("apply_height_patch"), Some(&BmdValue::Bool(true)));
    assert_eq!(prop.child("meta_tags").unwrap().attribute("flags"), Some(&BmdValue::U64(1 << 40)));
    assert_eq!(only(prop, "meta_datas").attribute("meta_datas"), Some(&BmdValue::U32(3_000_000_000)));

    let positions = only(&tree, "EMPIRE_OUTLINE").child("OUTLINE").unwrap().children();
    assert_eq!(positions.len(), 2);
    assert_eq!(positions[1].attributes(), &[("x".to_owned(), BmdValue::F32(3.0)), ("y".to_owned(), BmdValue::F32(-4.0))]);

    assert_eq!(only(&tree, "index").text(), &Some(BmdValue::U16(300)));
    assert_eq!(only(&tree, "CUSTOM_MATERIAL_MESH").attribute("flag_bits"), Some(&BmdValue::U32(6)));
}

#[test]
fn test_encode_v27_with_old_elements() {
    let tree = round_trip(&fake_file(27, &[
        ("BATTLEFIELD_BUILDING_LIST", &fake_buildings_v8()),
        ("CAPTURE_LOCATION_SET", &[2, 0, 0, 0, 0, 0]),
        ("ZONES_TEMPLATE_LIST", EMPTY_V1),
    ]));

    let building = only(&tree, "BUILDING");
    assert_eq!(building.attribute("parent_building_index"), Some(&BmdValue::U16(u16::MAX)));
    assert_eq!(building.attribute("height_mode").and_then(BmdValue::as_str), Some("TERRAIN"));
    assert!(building.child("meta_tags").is_none());
}

#[test]
fn test_encode_v27_with_the_start_of_a_warhammer_file() {
    let tree = round_trip(&fake_file(27, &[
        ("CAPTURE_LOCATION_SET", &[2, 0, 0, 0, 0, 0]),
        ("BUILDING_SLOT_LIST", &fake_building_slots()),
    ]));

    assert_eq!(only(&tree, "BUILDING_SLOT").attribute("height_mode").and_then(BmdValue::as_str), Some("TERRAIN"));
}

#[test]
fn test_decode_broken_files() {
    let data = fake_file_v35(0);
    for size in 0..data.len() {
        assert!(decode(&data[..size]).is_err(), "{size}");
    }

    let left_over = decode(&[&data[..], &[0]].concat());
    assert!(matches!(left_over, Err(RLibError::DecodingMismatchSizeError(..))));

    let not_a_bool = decode(&fake_file(35, &[("PREMERGE_DATA", &[1, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0])]));
    assert!(matches!(not_a_bool, Err(RLibError::DecodingBoolError(2))));

    let not_utf_8 = decode(&fake_file(35, &[("META_DATA_KEYS", &[1, 0, 1, 0, 0, 0, 1, 0, 0xFF])]));
    assert!(matches!(not_utf_8, Err(RLibError::DecodeUTF8Error(_))));

    let count_too_big = decode(&fake_file(35, &[("GO_OUTLINES", &[0xFF; 4])]));
    assert!(matches!(count_too_big, Err(RLibError::IOError(_))));
}

#[test]
fn test_decode_unknown_layouts() {
    for version in [34, 36] {
        let unknown = decode(&fake_file(version, &[]));
        assert!(matches!(unknown, Err(RLibError::DecodingFastBinUnsupportedVersion(tag, known)) if tag == "Bmd" && known == version));
    }

    let unknown_version = decode(&fake_file(35, &[("BMD_OUTLINE_LIST", &[2, 0, 0, 0, 0, 0])]));
    assert!(matches!(unknown_version, Err(RLibError::DecodingFastBinUnsupportedVersion(tag, 2)) if tag == "BMD_OUTLINE_LIST"));

    let unknown_element = decode(&fake_file(35, &[("EF_LINE_LIST", &[1, 0, 0, 0])]));
    assert!(matches!(unknown_element, Err(RLibError::DecodingFastBinUnknownSection(tag)) if tag == "LINE"));
}

#[test]
fn test_encode_tree_which_does_not_fit() {

    /// The list with the building of a tree.
    fn buildings(tree: &mut BmdNode) -> &mut BmdNode {
        &mut tree.children[3].children[0]
    }

    /// The building of a tree.
    fn building(tree: &mut BmdNode) -> &mut BmdNode {
        &mut buildings(tree).children[0]
    }

    /// The key of the prop of a tree.
    fn key(tree: &mut BmdNode) -> &mut BmdNode {
        let props = tree.children.iter_mut().find(|list| list.tag == "PROP_LIST").unwrap();
        &mut props.children[0].children[0]
    }

    let edits: [fn(&mut BmdNode); 17] = [
        |tree| tree.tag = "BUILDING".to_owned(),
        |tree| tree.attributes[0].1 = BmdValue::U16(33),
        |tree| { tree.children.pop(); },
        |tree| tree.children.swap(0, 1),
        |tree| buildings(tree).tag = "PROPS".to_owned(),
        |tree| buildings(tree).attributes.push(("extra".to_owned(), BmdValue::U8(1))),
        |tree| buildings(tree).text = Some(BmdValue::U8(1)),
        |tree| building(tree).tag = "PROP".to_owned(),
        |tree| building(tree).attributes[0].1 = BmdValue::U16(11),
        |tree| building(tree).attributes[1].0 = "id".to_owned(),
        |tree| building(tree).attributes[1].1 = BmdValue::U32(1),
        |tree| building(tree).attributes.push(("extra".to_owned(), BmdValue::U8(1))),
        |tree| building(tree).children.push(BmdNode::default()),
        |tree| { building(tree).children.pop(); },
        |tree| building(tree).text = Some(BmdValue::U8(1)),
        |tree| key(tree).text = Some(BmdValue::U8(1)),
        |tree| key(tree).text = None,
    ];

    for (index, edit) in edits.iter().enumerate() {
        let mut bmd = decode(&fake_file_v35(0)).unwrap();
        let tree = bmd.tree_mut().as_mut().unwrap();
        assert_eq!(building(tree).tag(), "BUILDING");
        assert_eq!(key(tree).tag(), "KEY");

        edit(tree);
        assert!(matches!(bmd.encode(&mut vec![], &None), Err(RLibError::EncodingBmdInvalidElement(..))), "{index}");
    }
}

#[test]
fn test_encode_without_tree() {
    let mut bmd = decode(&fake_file(35, &[])).unwrap();
    bmd.set_tree(None);

    assert!(matches!(bmd.encode(&mut vec![], &None), Err(RLibError::EncodingFastBinUnsupportedVersion(..))));
}

#[test]
fn test_encode_tree_with_another_file_version() {
    for version in [26, 27, 33] {
        let mut bmd = decode(&fake_file_v35(0)).unwrap();
        bmd.set_serialise_version(version);

        assert!(matches!(bmd.encode(&mut vec![], &None), Err(RLibError::EncodingBmdInvalidElement(..))), "{version}");
    }
}

#[test]
fn test_export_tree_to_layer() {
    let bmd = decode(&fake_file_v35(0)).unwrap();

    let result = bmd.export_prefab_to_raw_data("test_tree", None, Path::new("../test_files/fastbin/not_a_folder"));
    assert!(matches!(result, Err(RLibError::ExportingBmdTree)));
}
