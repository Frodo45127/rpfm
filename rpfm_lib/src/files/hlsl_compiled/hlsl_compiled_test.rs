//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for decoding/encoding `HlslCompiled` files.

use std::io::{BufReader, BufWriter, Cursor, Write};
use std::fs::File;

use crate::binary::ReadBytes;
use crate::files::*;

use super::{HlslCompiled, HlslDefine};

#[test]
fn test_encode_hsls_compiled_v1() {
    let path_1 = "../test_files/fastbin/test_decode.hlsl_compiled";
    let path_2 = "../test_files/fastbin/test_encode.hlsl_compiled";
    let mut reader = BufReader::new(File::open(path_1).unwrap());

    let decodeable_extra_data = DecodeableExtraData::default();

    let data_len = reader.len().unwrap();
    let before = reader.read_slice(data_len as usize, true).unwrap();
    let mut data = HlslCompiled::decode(&mut reader, &Some(decodeable_extra_data)).unwrap();
    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();

    let mut writer = BufWriter::new(File::create(path_2).unwrap());
    writer.write_all(&after).unwrap();

    assert_eq!(before, after);
}

/// Returns a shader with the defines and the DXBC blobs provided.
fn fake_shader(defines: &[(&str, &str)], shaders: &[Vec<u8>]) -> HlslCompiled {
    let mut shader = HlslCompiled::default();
    shader.set_serialise_version(1);
    shader.set_shader_type("VS".to_owned());
    shader.set_defines(defines.iter()
        .map(|(name, value)| HlslDefine { name: name.to_string(), value: value.to_string() })
        .collect());
    shader.set_shaders(shaders.to_vec());
    shader
}

#[test]
fn test_decode_hlsl_compiled_v1_fields() {
    let bytes = std::fs::read("../test_files/fastbin/test_decode.hlsl_compiled").unwrap();
    let shader = HlslCompiled::decode(&mut Cursor::new(&bytes), &None).unwrap();

    assert_eq!(shader.flags(), "CSF_NONE");
    assert_eq!(shader.defines(), &[HlslDefine { name: "SM_5_0".to_owned(), value: String::new() }]);
    assert_eq!(shader.shaders().len(), 1);
    assert!(shader.shaders()[0].starts_with(b"DXBC"));
}

#[test]
fn test_encode_hlsl_compiled_v1_lists() {
    let one = [("SM_5_0", "")];
    let several = [("SM_5_0", ""), ("VERTEX_SHADER", ""), ("NUM_LIGHTS", "4")];
    let blobs = [vec![1; 40], vec![2; 28]];

    for (defines, shaders) in [(&one[..], &blobs[..1]), (&several[..], &blobs[..]), (&[], &blobs[..]), (&several[..], &[])] {
        let mut before = fake_shader(defines, shaders);
        let mut bytes = vec![];
        before.encode(&mut bytes, &None).unwrap();

        let after = HlslCompiled::decode(&mut Cursor::new(&bytes), &None).unwrap();
        assert_eq!(before, after);

        // A file without its last byte is not valid.
        assert!(HlslCompiled::decode(&mut Cursor::new(&bytes[..bytes.len() - 1]), &None).is_err());
    }
}
