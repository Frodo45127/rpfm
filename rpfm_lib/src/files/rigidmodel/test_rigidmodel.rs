//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for decoding/encoding `RigidModel` files.

use std::io::{BufReader, BufWriter, Write};
use std::fs::File;

use crate::binary::ReadBytes;
use crate::files::rigidmodel::MaterialType;
use crate::files::*;

use super::RigidModel;

#[test]
fn test_encode_rigidmodel_v8() {
    let path_1 = "../test_files/test_decode_rigidmodel_v8.rigid_model_v2";
    let path_2 = "../test_files/test_encode_rigidmodel_v8.rigid_model_v2";
    let mut reader = BufReader::new(File::open(path_1).unwrap());

    let data_len = reader.len().unwrap();
    let before = reader.read_slice(data_len as usize, true).unwrap();
    let mut data = RigidModel::decode(&mut reader, &None).unwrap();

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();

    let mut writer = BufWriter::new(File::create(path_2).unwrap());
    writer.write_all(&after).unwrap();

    assert_eq!(before, after);
}

#[test]
fn test_encode_rigidmodel_v7() {
    let path_1 = "../test_files/test_decode_rigidmodel_v7.rigid_model_v2";
    let path_2 = "../test_files/test_encode_rigidmodel_v7.rigid_model_v2";
    let mut reader = BufReader::new(File::open(path_1).unwrap());

    let data_len = reader.len().unwrap();
    let before = reader.read_slice(data_len as usize, true).unwrap();
    let mut data = RigidModel::decode(&mut reader, &None).unwrap();

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();

    let mut writer = BufWriter::new(File::create(path_2).unwrap());
    writer.write_all(&after).unwrap();

    assert_eq!(before, after);
}

#[test]
fn test_encode_rigidmodel_v6() {
    let path_1 = "../test_files/test_decode_rigidmodel_v6.rigid_model_v2";
    let path_2 = "../test_files/test_encode_rigidmodel_v6.rigid_model_v2";
    let mut reader = BufReader::new(File::open(path_1).unwrap());

    let data_len = reader.len().unwrap();
    let before = reader.read_slice(data_len as usize, true).unwrap();
    let mut data = RigidModel::decode(&mut reader, &None).unwrap();

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();

    let mut writer = BufWriter::new(File::create(path_2).unwrap());
    writer.write_all(&after).unwrap();

    assert_eq!(before, after);
}
/*
#[test]
fn test_encode_rigidmodel_wh3() {
    let paths = files_from_subdir(&PathBuf::from("/home/frodo45127/Proyectos/rpfm_test_files2/wh3_rigis/"), true).unwrap();
    let path_2 = "../test_files/test_encode_rigidmodel_recursive.rigid_model_v2";
    for path in &paths {
        if path.to_string_lossy().ends_with(".rigid_model_v2") {
            let mut reader = BufReader::new(File::open(path).unwrap());
            let decodeable_extra_data = DecodeableExtraData::default();

            let data_len = reader.len().unwrap();
            let before = reader.read_slice(data_len as usize, true).unwrap();
            dbg!(&path);
            let mut data = RigidModel::decode(&mut reader, &Some(decodeable_extra_data)).unwrap();

            let mut after = vec![];
            data.encode(&mut after, &None).unwrap();

            let mut writer = BufWriter::new(File::create(path_2).unwrap());
            writer.write_all(&after).unwrap();

            assert_eq!(before, after);
        }
    }
}*/

/*
#[test]
fn test_converter() {
    let path_1 = "../attila_mesh.rigid_model_v2";
    let path_2 = "../mesh.rigid_model_v2";
    let mut reader = BufReader::new(File::open(path_1).unwrap());

    let data_len = reader.len().unwrap();
    let before = reader.read_slice(data_len as usize, true).unwrap();
    let mut data = RigidModel::decode(&mut reader, &None).unwrap();


    for lod in data.lods_mut() {
        let mut new_meshes = vec![];
        for mesh in lod.mesh_blocks() {
            match mesh.mesh().material_type() {

                MaterialType::WeightedTextureBlend => {
                    let mut new_mesh = mesh.clone();

                    new_mesh.mesh_mut().set_material_type(MaterialType::RsTerrain);
                    new_meshes.push(new_mesh);
                },
                MaterialType::ProjectedDecalV4 => {
                    let mut new_mesh = mesh.clone();

                    for vertex in new_mesh.mesh_mut().vertices_mut() {
                        vertex.normal.w = 1.0;
                    }

                    new_mesh.mesh_mut().set_material_type(MaterialType::RsTerrain);
                    new_meshes.push(new_mesh);
                },
                _ => new_meshes.push(mesh.clone()),
            }
        }

        lod.set_mesh_blocks(new_meshes);
    }


    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();

    let mut writer = BufWriter::new(File::create(path_2).unwrap());
    writer.write_all(&after).unwrap();

    //let mut json_writer = BufWriter::new(File::create(PathBuf::from("../test_files/test_encode_rigidmodel_v6_w.rigid_model_v2.json")).unwrap());
    //json_writer.write_all(serde_json::to_string_pretty(&data).unwrap().as_bytes()).unwrap();
}
*/

/// Decodes and encodes back a model of Attila, returning the decoded model.
fn round_trip_attila(name: &str) -> RigidModel {
    let before = std::fs::read(format!("../test_files/rigidmodel_att/{name}.rigid_model_v2")).unwrap();
    let mut data = RigidModel::decode(&mut std::io::Cursor::new(&before), &None).unwrap();

    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();
    assert!(before == after, "{name} isn't written back as it was");

    data
}

#[test]
fn test_encode_rigidmodel_attila() {
    let mut names = std::fs::read_dir("../test_files/rigidmodel_att").unwrap()
        .map(|entry| entry.unwrap().path().file_stem().unwrap().to_string_lossy().to_string())
        .collect::<Vec<_>>();
    names.sort();

    assert_eq!(names.len(), 23);
    for name in &names {
        round_trip_attila(name);
    }
}

#[test]
fn test_decode_rigidmodel_attila_rope() {
    let data = round_trip_attila("v6_rope");
    let rope_meshes = data.lods()[0].mesh_blocks().iter()
        .filter(|block| *block.mesh().material_type() == MaterialType::Rope)
        .collect::<Vec<_>>();

    assert!(!rope_meshes.is_empty());
    for block in rope_meshes {
        let rope = block.material().rope();
        assert_eq!(rope.links().len() + 1, rope.nodes().len());
        assert!(block.mesh().vertices().is_empty());
        assert!(!block.mesh().extra_indices().is_empty());
    }
}

#[test]
fn test_decode_rigidmodel_attila_cloth_bone_padding() {
    let data = round_trip_attila("v5_weighted_cloth_collision_shape");
    let bones = data.lods()[0].mesh_blocks().iter()
        .filter(|block| *block.mesh().material_type() == MaterialType::WeightedCloth)
        .flat_map(|block| block.material().cloth_bones())
        .collect::<Vec<_>>();

    assert!(!bones.is_empty());
    assert!(bones.iter().all(|bone| bone.name().starts_with("bn_") || bone.name().starts_with("bone_")));
    assert!(bones.iter().any(|bone| !bone.name_padding().is_empty()));
}

#[test]
fn test_decode_rigidmodel_attila_borrowed_vertices() {
    let data = round_trip_attila("v6_static_point_light");
    let light = data.lods()[0].mesh_blocks().iter()
        .find(|block| *block.mesh().material_type() == MaterialType::StaticPointLight)
        .unwrap();

    assert!(!light.mesh().vertices().is_empty());
    assert!(!light.mesh().indices().is_empty());
}

#[test]
fn test_encode_rigidmodel_rope_link_count_mismatch() {
    let mut data = round_trip_attila("v6_rope");
    let block = data.lods_mut()[0].mesh_blocks_mut().iter_mut()
        .find(|block| *block.mesh().material_type() == MaterialType::Rope)
        .unwrap();
    block.material_mut().rope_mut().links_mut().pop();

    assert!(data.encode(&mut vec![], &None).is_err());
}


#[test]
fn test_decode_rigidmodel_attila_terrain_blend() {
    let data = round_trip_attila("v6_terrain_blend");
    let blocks = data.lods()[0].mesh_blocks().iter()
        .filter(|block| *block.mesh().material_type() == MaterialType::TerrainBlend)
        .collect::<Vec<_>>();

    // The default layout: positions within the wall (a few metres), w = 1 and uvs. As two f32 vectors, x reached hundreds and y was ~0.0078.
    assert!(!blocks.is_empty());
    for block in blocks {
        for vertex in block.mesh().vertices() {
            let p = vertex.position();
            assert!(p.x.abs() < 50.0 && p.y.abs() < 50.0 && p.z.abs() < 50.0, "position {p:?}");
            assert_eq!(p.w, 1.0);
        }

        assert!(block.mesh().vertices().iter().any(|vertex| vertex.texture_coordinate().x != 0.0 || vertex.texture_coordinate().y != 0.0));
    }
}

#[test]
fn test_decode_rigidmodel_attila_custom_terrain() {
    let data = round_trip_attila("v6_custom_terrain");
    let blocks = data.lods()[0].mesh_blocks().iter()
        .filter(|block| *block.mesh().material_type() == MaterialType::CustomTerrain)
        .collect::<Vec<_>>();

    // The uv is two f16, then two f16 at 0. As two f32, u held both halves' bits (values like 1e-5 or 1e5) and v was 0.
    assert!(!blocks.is_empty());
    for block in blocks {
        for vertex in block.mesh().vertices() {
            let uv = vertex.texture_coordinate();
            assert!(uv.x.abs() < 16.0 && uv.y.abs() < 16.0, "uv {uv:?}");
            assert_eq!(*vertex.texture_coordinate2(), nalgebra::Vector2::new(0.0, 0.0));
        }

        assert!(block.mesh().vertices().iter().any(|vertex| vertex.texture_coordinate().y != 0.0));
    }
}

#[test]
fn test_skinning_weights() {
    use super::vertices::{Vertex, VertexFormat};

    // A Weighted vertex as the games store it: one weight, the second byte 0. The game gives the second bone 1 - w.
    let mut vertex = Vertex::default();
    vertex.set_weights(nalgebra::Vector4::new(0.25, 0.0, 0.0, 0.0));
    assert_eq!(vertex.skinning_weights(VertexFormat::Weighted), nalgebra::Vector4::new(0.25, 0.75, 0.0, 0.0));

    // A Cinematic vertex's four weights are used as stored.
    vertex.set_weights(nalgebra::Vector4::new(0.5, 0.25, 0.125, 0.125));
    assert_eq!(vertex.skinning_weights(VertexFormat::Cinematic), nalgebra::Vector4::new(0.5, 0.25, 0.125, 0.125));
}

#[test]
fn test_terrain_v6_type_96_vertex_unscaled() {
    use super::vertices::{Vertex, VertexFormat};

    // x 2, height 3, z 4, alpha 0.5, then the normal (0, 0, 1, 1), as f16.
    let bytes = [0x00, 0x40, 0x00, 0x42, 0x00, 0x44, 0x00, 0x38, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3C, 0x00, 0x3C];

    // Version 6: a terrain block, the alpha no scale.
    let vertex = Vertex::read(&mut std::io::Cursor::new(&bytes), 6, VertexFormat::Static, MaterialType::WeightedTextureBlend).unwrap();
    assert_eq!(*vertex.position(), nalgebra::Vector4::new(2.0, 3.0, 4.0, 0.5));
    let mut written = vec![];
    vertex.write(&mut written, 6, VertexFormat::Static, MaterialType::WeightedTextureBlend).unwrap();
    assert_eq!(written, bytes);

    // Later versions keep their read.
    let vertex = Vertex::read(&mut std::io::Cursor::new(&bytes), 7, VertexFormat::Static, MaterialType::WeightedTextureBlend).unwrap();
    assert_eq!(*vertex.position(), nalgebra::Vector4::new(1.0, 1.5, 2.0, 0.5));
}

#[test]
fn test_terrain_v7_type_96_vertex() {
    use super::vertices::{Vertex, VertexFormat};

    // x 2, height 3, z 4, w 0 as f16, then the start of the next vertex.
    let bytes = [0x00, 0x40, 0x00, 0x42, 0x00, 0x44, 0x00, 0x00, 0x00, 0x3C];

    for version in [7, 8] {
        let mut cursor = std::io::Cursor::new(&bytes);
        let vertex = Vertex::read(&mut cursor, version, VertexFormat::Static, MaterialType::WeightedTextureBlend).unwrap();
        assert_eq!(cursor.position(), 8);
        assert_eq!(*vertex.position(), nalgebra::Vector4::new(2.0, 3.0, 4.0, 0.0));

        let mut written = vec![];
        vertex.write(&mut written, version, VertexFormat::Static, MaterialType::WeightedTextureBlend).unwrap();
        assert_eq!(written, bytes[..8]);
    }
}

#[test]
fn test_terrain_blend_vertex() {
    use super::vertices::{Vertex, VertexFormat};

    // Position (w 1) and both UVs as f16. Then normal, tangent and bitangent as four u8 each, and four more bytes.
    let mut bytes = vec![0x00, 0x40, 0x00, 0x42, 0x00, 0x44, 0x00, 0x3C, 0x00, 0x38, 0x00, 0x34, 0x00, 0x00, 0x00, 0xBC];
    bytes.extend_from_slice(&[0, 0, 255, 0, 255, 0, 0, 0, 0, 255, 0, 0, 10, 20, 30, 40]);

    for version in [6, 7, 8] {
        let mut cursor = std::io::Cursor::new(&bytes);
        let vertex = Vertex::read(&mut cursor, version, VertexFormat::Static, MaterialType::TerrainBlend).unwrap();
        assert_eq!(cursor.position(), 32);
        assert_eq!(*vertex.position(), nalgebra::Vector4::new(2.0, 3.0, 4.0, 1.0));
        assert_eq!(*vertex.texture_coordinate(), nalgebra::Vector2::new(0.5, 0.25));
        assert_eq!(*vertex.texture_coordinate2(), nalgebra::Vector2::new(0.0, -1.0));
        assert_eq!(*vertex.normal(), nalgebra::Vector4::new(-1.0, -1.0, 1.0, -1.0));
        assert_eq!(*vertex.uk_1(), nalgebra::Vector4::new(10, 20, 30, 40));

        let mut written = vec![];
        vertex.write(&mut written, version, VertexFormat::Static, MaterialType::TerrainBlend).unwrap();
        assert_eq!(written, bytes);
    }
}

#[test]
fn test_river_vertex() {
    use super::vertices::{Vertex, VertexFormat};

    // Position and both UVs as f32. Then normal, tangent and bitangent as four u8 each, and four more bytes.
    let mut bytes = vec![];
    for value in [1.0f32, 2.0, 3.0, 1.0, 0.25, 0.5, 0.75, -1.0] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.extend_from_slice(&[0, 0, 255, 0, 255, 0, 0, 0, 0, 255, 0, 0, 10, 20, 30, 40]);

    let format = VertexFormat::try_from(13).unwrap();
    let mut cursor = std::io::Cursor::new(&bytes);
    let vertex = Vertex::read(&mut cursor, 8, format, MaterialType::DefaultMaterial).unwrap();
    assert_eq!(format, VertexFormat::River);
    assert_eq!(cursor.position(), 48);
    assert_eq!(*vertex.position(), nalgebra::Vector4::new(1.0, 2.0, 3.0, 1.0));
    assert_eq!(*vertex.texture_coordinate(), nalgebra::Vector2::new(0.25, 0.5));
    assert_eq!(*vertex.texture_coordinate2(), nalgebra::Vector2::new(0.75, -1.0));
    assert_eq!(*vertex.normal(), nalgebra::Vector4::new(-1.0, -1.0, 1.0, -1.0));
    assert_eq!(*vertex.tangent(), nalgebra::Vector4::new(1.0, -1.0, -1.0, -1.0));
    assert_eq!(*vertex.bitangent(), nalgebra::Vector4::new(-1.0, 1.0, -1.0, -1.0));
    assert_eq!(*vertex.uk_1(), nalgebra::Vector4::new(10, 20, 30, 40));

    let mut written = vec![];
    vertex.write(&mut written, 8, format, MaterialType::DefaultMaterial).unwrap();
    assert_eq!(written, bytes);
}

#[test]
fn test_rigidmodel_v8_indices_before_vertices() {
    let usual_order = std::fs::read("../test_files/test_decode_rigidmodel_v8.rigid_model_v2").unwrap();
    let read_u32 = |offset: usize| u32::from_le_bytes(usual_order[offset..offset + 4].try_into().unwrap()) as usize;

    // The 140 bytes of the file's header are followed by the one of the first LOD, which has the position of its first mesh.
    let start = read_u32(140 + 12);
    let end = start + read_u32(start + 4);
    let vertex_offset = read_u32(start + 8);
    let index_offset = read_u32(start + 16);
    let (vertices, indices) = (start + vertex_offset..start + index_offset, start + index_offset..end);
    assert!(!vertices.is_empty() && !indices.is_empty());

    // Swap its vertices and its indices, changing their offsets to match.
    let mut indices_first = usual_order.clone();
    indices_first[start + vertex_offset..end].copy_from_slice(&[&usual_order[indices.clone()], &usual_order[vertices]].concat());
    indices_first[start + 8..start + 12].copy_from_slice(&((vertex_offset + indices.len()) as u32).to_le_bytes());
    indices_first[start + 16..start + 20].copy_from_slice(&(vertex_offset as u32).to_le_bytes());
    assert_ne!(indices_first, usual_order);

    let mut data = RigidModel::decode(&mut std::io::Cursor::new(&indices_first), &None).unwrap();
    assert_eq!(data, RigidModel::decode(&mut std::io::Cursor::new(&usual_order), &None).unwrap());

    // They're written in the usual order.
    let mut after = vec![];
    data.encode(&mut after, &None).unwrap();
    assert_eq!(after, usual_order);
}
