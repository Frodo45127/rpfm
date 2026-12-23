//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for decoding/encoding FASTBIN0 list files.

use std::io::Cursor;

use crate::files::{Decodeable, Encodeable};


use super::*;

/// Decodes and encodes back a sample, returning the decoded file.
fn round_trip<T: Decodeable + Encodeable>(name: &str) -> T {
    round_trip_bytes(name, &std::fs::read(format!("../test_files/fastbin_att/{name}.bin")).unwrap())
}

/// Decodes and encodes back the bytes of a file, returning the decoded file.
fn round_trip_bytes<T: Decodeable + Encodeable>(name: &str, before: &[u8]) -> T {
    let mut decoded = T::decode(&mut Cursor::new(before), &None).unwrap();

    let mut after = vec![];
    decoded.encode(&mut after, &None).unwrap();
    assert!(before == after, "{name} isn't written back as it was");

    decoded
}

fn push_str(bytes: &mut Vec<u8>, string: &str) {
    bytes.extend_from_slice(&(string.len() as u16).to_le_bytes());
    bytes.extend_from_slice(string.as_bytes());
}

/// Checks that a file isn't read when it's truncated, when it has bytes left over, or when its first count is too big.
fn check_broken<T: Decodeable>(bytes: &[u8]) {
    let is_read = |bytes: &[u8]| T::decode(&mut Cursor::new(bytes), &None).is_ok();
    assert!(is_read(bytes));

    for size in 0..bytes.len() {
        assert!(!is_read(&bytes[..size]), "{size} bytes");
    }

    assert!(!is_read(&[bytes, &[0]].concat()));

    let mut wrong_count = bytes.to_vec();
    wrong_count[10..14].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(!is_read(&wrong_count));
}

/// Position and scale, rotation, and `is_freeform` of a tree.
type FakeTree = ([f32; 4], u8, u8);

/// Returns a tree list file as Three Kingdoms and the Warhammer games have them, with three trees of two models.
fn fake_tree_list_3k(version: u16) -> Vec<u8> {
    let models: [(&str, &[FakeTree]); 2] = [
        ("trees/test_oak.rigid_model_v2", &[([1.5, -2.25, 300.125, 0.75], 72, 1), ([4.0, 5.0, 6.0, 1.25], 255, 0)]),
        ("trees/test_pine.rigid_model_v2", &[([-7.0, 8.0, -9.0, 2.0], 3, 1)]),
    ];

    let mut bytes = SIGNATURE.to_vec();
    bytes.extend_from_slice(&version.to_le_bytes());
    bytes.extend_from_slice(&(models.len() as u32).to_le_bytes());
    for (key, trees) in models {
        push_str(&mut bytes, key);
        bytes.extend_from_slice(&(trees.len() as u32).to_le_bytes());
        for (position_and_scale, rotation, is_freeform) in trees {
            for value in position_and_scale {
                bytes.extend_from_slice(&value.to_le_bytes());
            }

            if version == 3 {
                bytes.push(*rotation);
            }

            bytes.push(*is_freeform);
        }
    }

    bytes
}

/// Returns a grass list file of version 2, with two types of grass, one of them without positions.
fn fake_grass_list_v2() -> Vec<u8> {
    let mut bytes = SIGNATURE.to_vec();
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&2u32.to_le_bytes());
    for (key, params, positions) in [("grass/test", [0.5f32, 0.25, 10.0], 2u32), ("grass/other", [1.0, 0.0, -1.5], 0)] {
        bytes.extend_from_slice(&1u16.to_le_bytes());
        push_str(&mut bytes, key);
        for param in params {
            bytes.extend_from_slice(&param.to_le_bytes());
        }

        // The f16 of 1.0, 2.0 and -2.0.
        bytes.extend_from_slice(&positions.to_le_bytes());
        for _ in 0..positions {
            bytes.extend_from_slice(&[0x00, 0x3C, 0x00, 0x40, 0x00, 0xC0]);
        }
    }

    bytes
}

#[test]
fn test_encode_tree_list_files() {
    for (name, version, has_is_burnable) in [("tree_list_v1", 1, false), ("tree_list_v2", 2, true), ("tree_list_v3", 3, false)] {
        let file: TreeListFile = round_trip(name);
        assert_eq!(*file.tree_list().serialise_version(), version);
        assert!(!file.tree_list().three_kingdoms());

        let trees = file.tree_list().tree_list();
        assert!(!trees.is_empty());
        assert!(trees.iter().all(|trees| trees.key().ends_with(".rigid_model_v2")));
        assert_eq!(trees.iter().flat_map(|trees| trees.value()).any(|tree| *tree.is_burnable() != 0), has_is_burnable);
        assert!(trees.iter().flat_map(|trees| trees.value()).all(|tree| *tree.scale() > 0.0 && *tree.rotation() == 0));
    }
}

#[test]
fn test_encode_tree_list_files_3k() {
    for version in [2, 3] {
        let file: TreeListFile = round_trip_bytes("fake_tree_list_3k", &fake_tree_list_3k(version));
        assert_eq!(*file.tree_list().serialise_version(), version);
        assert!(file.tree_list().three_kingdoms());

        let trees = file.tree_list().tree_list();
        assert_eq!(trees.len(), 2);
        assert_eq!(trees[0].key(), "trees/test_oak.rigid_model_v2");
        assert_eq!(trees[0].value().len(), 2);
        assert_eq!(trees[1].key(), "trees/test_pine.rigid_model_v2");
        assert_eq!(trees[1].value().len(), 1);

        let tree = &trees[0].value()[0];
        assert_eq!([*tree.x(), *tree.y(), *tree.z(), *tree.scale()], [1.5, -2.25, 300.125, 0.75]);
        assert_eq!(*tree.rotation(), if version == 3 { 72 } else { 0 });
        assert_eq!(*tree.flags(), 1);
        assert_eq!(*trees[0].value()[1].flags(), 0);
    }
}

#[test]
fn test_encode_tree_list_files_without_trees() {
    for version in [2u16, 3] {
        let bytes = [SIGNATURE.as_slice(), &version.to_le_bytes(), &[0; 4]].concat();
        let file: TreeListFile = round_trip_bytes("without_trees", &bytes);

        assert!(!file.tree_list().three_kingdoms());
    }
}

#[test]
fn test_decode_broken_tree_list_files_3k() {
    check_broken::<TreeListFile>(&fake_tree_list_3k(2));
    check_broken::<TreeListFile>(&fake_tree_list_3k(3));
}

#[test]
fn test_encode_grass_list_file_v2() {
    let file: GrassListFile = round_trip_bytes("fake_grass_list_v2", &fake_grass_list_v2());
    let grass = file.grass_list().grass_list();
    assert_eq!(*file.grass_list().serialise_version(), 2);
    assert_eq!(grass.len(), 2);
    assert_eq!(grass[0].key(), "grass/test");
    assert_eq!(*grass[0].entry_version(), 1);
    assert_eq!(*grass[0].params(), [0.5, 0.25, 10.0]);
    assert_eq!(grass[0].value().len(), 2);
    assert_eq!(*grass[1].params(), [1.0, 0.0, -1.5]);
    assert!(grass[1].value().is_empty());

    let position = &grass[0].value()[0];
    assert_eq!([*position.x(), *position.y(), *position.z()], [1.0, 2.0, -2.0]);
}

#[test]
fn test_decode_broken_grass_list_file_v2() {
    check_broken::<GrassListFile>(&fake_grass_list_v2());
}

#[test]
fn test_grass_list_file_v2_unsupported_entry_version() {
    let mut bytes = fake_grass_list_v2();
    let mut file = GrassListFile::decode(&mut Cursor::new(&bytes), &None).unwrap();
    file.grass_list_mut().grass_list_mut()[1].set_entry_version(2);
    assert!(file.encode(&mut vec![], &None).is_err());

    // The version of the first entry is after the signature, the version and the count of the list.
    bytes[14..16].copy_from_slice(&2u16.to_le_bytes());
    assert!(GrassListFile::decode(&mut Cursor::new(&bytes), &None).is_err());
}

#[test]
fn test_encode_grass_list_file() {
    let file: GrassListFile = round_trip("grass_list_v1");
    let grass = file.grass_list().grass_list();

    assert!(!grass.is_empty());
    assert!(grass.iter().all(|grass| !grass.key().is_empty() && !grass.value().is_empty()));
}

#[test]
fn test_encode_civilian_files() {
    let deployments: CivilianDeploymentFile = round_trip("civilian_deployment");
    let deployments = deployments.civilian_deployment_list().civilian_deployment_list();
    assert!(!deployments.is_empty());
    assert!(deployments.iter().all(|deployment| !deployment.area().points().is_empty()));

    let shelters: CivilianShelterFile = round_trip("civilian_shelter");
    assert!(!shelters.civilian_shelter_list().civilian_shelter_list().is_empty());
}

#[test]
fn test_decode_fastbin_list_wrong_signature() {
    let mut bytes = std::fs::read("../test_files/fastbin_att/tree_list_v3.bin").unwrap();
    bytes[0] = b'X';
    assert!(TreeListFile::decode(&mut Cursor::new(&bytes), &None).is_err());
}
