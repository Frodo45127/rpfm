//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for decoding/encoding `Fxc` files.

use std::io::Cursor;

use crate::error::RLibError;
use crate::files::*;

use super::Fxc;

#[test]
fn test_encode_fxc_v4() {
    let before = std::fs::read("../test_files/test_decode_att.fxc").unwrap();
    let mut data = Fxc::decode(&mut Cursor::new(&before), &None).unwrap();

    assert_eq!(data.defines().len(), 1);
    assert_eq!(data.defines()[0].name(), "SM_3_0");
    assert_eq!(data.defines()[0].value(), "");
    assert_eq!(*data.source_timestamp(), 1394533868);
    assert_eq!(data.includes().len(), 5);
    assert_eq!(data.includes()[0].path(), "FX\\FXConfig.hlsl");
    assert_eq!(*data.includes()[0].hash(), 0x531e_e5ec);
    assert_eq!(data.shader().len(), 920);
    assert!(data.shader().starts_with(b"DXBC"));

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();
    assert_eq!(before, after);
}

#[test]
fn test_decode_fxc_truncated_shader() {
    let mut bytes = std::fs::read("../test_files/test_decode_att.fxc").unwrap();
    bytes.pop();

    assert!(Fxc::decode(&mut Cursor::new(&bytes), &None).is_err());
}

#[test]
fn test_decode_fxc_v4_counts_bigger_than_the_file() {
    let bytes = std::fs::read("../test_files/test_decode_att.fxc").unwrap();

    // The count of defines and the one of includes.
    for offset in [8, 32] {
        let mut bytes = bytes.clone();
        bytes[offset..offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());

        assert!(Fxc::decode(&mut Cursor::new(&bytes), &None).is_err(), "count at {offset}");
    }
}

#[test]
fn test_decode_fxc_v4_size_bigger_than_the_file() {
    let mut bytes = std::fs::read("../test_files/test_decode_att.fxc").unwrap();

    // The size of the name of the first define.
    bytes[12..16].copy_from_slice(&u32::MAX.to_le_bytes());

    let result = Fxc::decode(&mut Cursor::new(&bytes), &None);
    assert!(matches!(result, Err(RLibError::DecodingNotEnoughBytesToDecodeForType(..))));
}

#[test]
fn test_encode_fxc_v4_rome_2() {
    let before = std::fs::read("../test_files/test_decode_rom2.fxc").unwrap();
    let mut data = Fxc::decode(&mut Cursor::new(&before), &None).unwrap();

    assert_eq!(*data.signature(), super::SIGNATURE_ROME_2);
    assert!(data.shader().starts_with(b"DXBC"));

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();
    assert_eq!(before, after);
}

/// Returns a stand-in for a DXBC blob: its magic and size, with `fill` in the rest.
fn fake_dxbc(size: usize, fill: u8) -> Vec<u8> {
    let mut shader = vec![fill; size];
    shader[..4].copy_from_slice(b"DXBC");
    shader[24..28].copy_from_slice(&(size as u32).to_le_bytes());
    shader
}

/// Returns a version 5 file with one define, one include and the shaders provided.
fn fake_v5(shaders: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = vec![];
    bytes.extend_from_slice(&super::SIGNATURE.to_le_bytes());
    bytes.extend_from_slice(&5u32.to_le_bytes());

    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&7u32.to_le_bytes());
    bytes.extend_from_slice(b"SM_5_0\0");
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(b"1\0");

    bytes.extend_from_slice(&1234u32.to_le_bytes());

    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&14u16.to_le_bytes());
    bytes.extend_from_slice(b"FX\\Common.hlsl");
    bytes.extend_from_slice(&0x5ada_097au32.to_le_bytes());

    bytes.extend_from_slice(&(shaders.len() as u32).to_le_bytes());
    for shader in shaders {
        bytes.extend_from_slice(&(shader.len() as u32).to_le_bytes());
        bytes.extend_from_slice(shader);
    }

    bytes
}

#[test]
fn test_encode_fxc_v5() {
    let shaders = [fake_dxbc(96, 1), fake_dxbc(40, 2), fake_dxbc(28, 3)];
    let before = fake_v5(&shaders);
    let mut data = Fxc::decode(&mut Cursor::new(&before), &None).unwrap();

    assert_eq!(*data.version(), 5);
    assert_eq!(data.defines().len(), 1);
    assert_eq!(data.defines()[0].name(), "SM_5_0");
    assert_eq!(data.defines()[0].value(), "1");
    assert_eq!(*data.source_timestamp(), 1234);
    assert_eq!(data.includes().len(), 1);
    assert_eq!(data.includes()[0].path(), "FX\\Common.hlsl");
    assert_eq!(*data.includes()[0].hash(), 0x5ada_097a);
    assert_eq!(data.shader(), &shaders[0]);
    assert_eq!(data.extra_shaders(), &shaders[1..]);

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();
    assert_eq!(before, after);
}

#[test]
fn test_encode_fxc_v5_single_shader() {
    let before = fake_v5(&[fake_dxbc(96, 1)]);
    let mut data = Fxc::decode(&mut Cursor::new(&before), &None).unwrap();

    assert!(data.extra_shaders().is_empty());

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();
    assert_eq!(before, after);
}

#[test]
fn test_decode_fxc_v5_without_shaders() {
    let result = Fxc::decode(&mut Cursor::new(&fake_v5(&[])), &None);
    assert!(matches!(result, Err(RLibError::DecodingFxcInvalidShader)));
}

#[test]
fn test_decode_fxc_v5_shader_of_another_size() {
    let mut shader = fake_dxbc(64, 1);
    shader.pop();

    assert!(Fxc::decode(&mut Cursor::new(&fake_v5(&[fake_dxbc(64, 1), shader])), &None).is_err());
}

#[test]
fn test_decode_fxc_v5_bytes_left_over() {
    let mut bytes = fake_v5(&[fake_dxbc(64, 1)]);
    bytes.push(0);

    assert!(Fxc::decode(&mut Cursor::new(&bytes), &None).is_err());
}

#[test]
fn test_decode_fxc_v5_truncated() {
    let bytes = fake_v5(&[fake_dxbc(64, 1), fake_dxbc(40, 2)]);

    for size in 0..bytes.len() {
        assert!(Fxc::decode(&mut Cursor::new(&bytes[..size]), &None).is_err(), "{size} bytes");
    }
}

#[test]
fn test_decode_fxc_v5_shader_count_bigger_than_the_file() {
    let shader = fake_dxbc(64, 1);
    let mut bytes = fake_v5(std::slice::from_ref(&shader));
    let offset = bytes.len() - shader.len() - 8;
    bytes[offset..offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());

    assert!(Fxc::decode(&mut Cursor::new(&bytes), &None).is_err());
}

#[test]
fn test_decode_fxc_v5_shader_size_bigger_than_the_file() {
    let shader = fake_dxbc(64, 1);
    let mut bytes = fake_v5(std::slice::from_ref(&shader));
    let offset = bytes.len() - shader.len() - 4;
    bytes[offset..offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());

    let result = Fxc::decode(&mut Cursor::new(&bytes), &None);
    assert!(matches!(result, Err(RLibError::DecodingNotEnoughBytesToDecodeForType(..))));
}
