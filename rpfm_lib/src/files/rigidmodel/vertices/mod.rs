//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Vertex format definitions and I/O for RigidModel files.
//!
//! # Overview
//!
//! Vertices define the 3D geometry of meshes. RigidModel files support multiple vertex
//! formats optimized for different use cases, with extensive use of data compression
//! to reduce file size.
//!
//! # Vertex Formats
//!
//! | Format    | ID | Purpose                          | Bone Support |
//! |-----------|---.|----------------------------------|--------------|
//! | Static    | 0  | Standard non-animated geometry   | No           |
//! | Collision | 1  | Simplified collision meshes      | No           |
//! | Weighted  | 3  | Skeletal animation (2 bones)     | Yes (2)      |
//! | Cinematic | 4  | High-quality cutscenes (4 bones) | Yes (4)      |
//! | Grass     | 5  | Vegetation/grass rendering       | No           |
//! | Tree      | 6  | Tree rendering, with wind data   | No           |
//! | Billboard | 7  | Tree billboards                  | No           |
//! | Rope      | 11 | Ropes (meshes without vertices)  | No           |
//! | Uk8       | 8  | Unknown (seen in water planes)   | Unknown      |
//! | Uk12      | 12 | Unknown (coral shrubs; campaign vegetation in v6) | Unknown |
//! | River     | 13 | Rivers of Three Kingdoms and Warhammer III | No |
//! | ClothSim  | 25 | Cloth physics simulation         | Yes          |
//!
//! # Compression Techniques
//!
//! Vertices use multiple compression methods to reduce storage:
//!
//! ## Half-Precision Floats (f16)
//! - Positions and UVs stored as 16-bit floats instead of 32-bit
//! - Reduces size by 50% with minimal precision loss
//!
//! ## Normalized Vectors (u8)
//! - Normals, tangents, bitangents stored as unsigned bytes
//! - Converted from [-1.0, 1.0] range to [0, 255] range
//! - Formula: `u8_value = (float_value + 1.0) * 127.5`
//!
//! ## Percentage Encoding (Bone Weights)
//! - Bone weights stored as u8 representing percentages
//! - Converted from [0.0, 1.0] to [0, 255]
//! - Formula: `u8_value = float_value * 255.0`
//!
//! # Format-Specific Fields
//!
//! Different vertex formats read/write different subsets of vertex data:
//!
//! - **Static**: Position, UVs, normal, tangent, bitangent
//! - **Weighted**: Static fields + bone indices + bone weights (2 bones)
//! - **Cinematic**: Static fields + bone indices + bone weights (4 bones)
//! - **Collision**: Position only (minimal data)
//! - **Grass**: Position + UVs + normal + special grass data
//! - **ClothSim**: Similar to weighted with cloth-specific data
//!
//! # Material-Dependent Variations
//!
//! The exact fields read also depend on the material type. For example:
//! - RsTerrain materials read minimal vertex data
//! - DefaultMaterial reads full vertex attributes
//! - Cloth materials include additional physics data

use getset::{Getters, MutGetters, Setters};
use nalgebra::{Vector2, Vector4};
use serde::{Deserialize, Serialize};

use crate::binary::{ReadBytes, WriteBytes};
use crate::error::{Result, RLibError};

use super::materials::MaterialType;

//---------------------------------------------------------------------------//
//                              Enum & Structs
//---------------------------------------------------------------------------//

/// Vertex format identifier determining data layout and compression.
///
/// Different formats optimize for different use cases. The numeric value is stored
/// as a u16 in the file format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[repr(u16)]
pub enum VertexFormat {
    /// Standard static geometry without animation.
    #[default]
    Static = 0,
    /// Simplified collision mesh vertices (position only).
    Collision = 1,
    /// Skeletal animation vertices with bone weights (2 bones per vertex).
    Weighted = 3,
    /// High-quality cinematic vertices (4 bones per vertex).
    Cinematic = 4,
    /// Grass/vegetation vertices with special rendering data.
    Grass = 5,
    /// Tree vertices, with a second position and wind data.
    Tree = 6,
    /// Tree billboard vertices (position and UVs only).
    Billboard = 7,
    /// Format of rope meshes, which have no vertices of their own.
    Rope = 11,
    /// Unknown format (observed in glb_water_planes models).
    Uk8 = 8,
    /// Unknown format (observed in sea_coral_shrubs_02 models).
    Uk12 = 12,
    /// River vertices, with the position and the UVs as f32.
    River = 13,
    /// Cloth simulation vertices with physics data.
    ClothSim = 25,
}

/// Universal vertex structure containing all possible vertex attributes.
///
/// Not all fields are used by all vertex formats - the format and material type
/// determine which fields contain valid data. Fields are stored with various
/// compression techniques in the binary format.
///
/// # Field Usage by Format
///
/// - **Static**: position, UVs, normal, tangent, bitangent
/// - **Weighted**: Static fields + bone_indices (2) + weights (2)
/// - **Cinematic**: Static fields + bone_indices (4) + weights (4)
/// - **Collision**: position only
/// - **Grass**: position, UVs, normal, + grass-specific data
/// - **ClothSim**: Similar to Weighted with cloth data
///
/// # Compression Notes
///
/// When reading from file:
/// - Position is often stored as Vector4 of f16 (half-precision)
/// - UVs stored as f16
/// - Normals/tangents/bitangents stored as u8 normalized vectors
/// - Bone weights stored as u8 percentages
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct Vertex {

    /// 3D position of the vertex (x, y, z, w).
    /// Often stored as f16 in file, expanded to f32 in memory.
    /// Terrain blocks (RsTerrain, and up to version 6 WeightedTextureBlend and ProjectedDecalV4): w is the vertex's alpha (0 on the
    /// edges and the skirt), not a scale.
    /// River blocks (RsRiver, RsRiverDeprecated): w is one of the river's parameters (see `normal`).
    position: Vector4<f32>,

    /// Primary texture UV coordinates (u, v).
    /// Often stored as f16 in file, expanded to f32 in memory.
    texture_coordinate: Vector2<f32>,

    /// Secondary texture UV coordinates (u, v) for multi-texturing.
    /// Often stored as f16 in file, expanded to f32 in memory.
    ///
    /// In tree vertices these are not uvs but the LOD blend weights: the game's tree vertex shaders (rigidbranchcommon_v3,
    /// rigidleafcommon_v3) draw `x * position + y * position2`. Full detail vertices have (0, 1).
    texture_coordinate2: Vector2<f32>,

    /// Vertex normal vector for lighting calculations (x, y, z, w).
    /// Often stored as u8 normalized in file, expanded to f32 in memory.
    /// River blocks (RsRiver, RsRiverDeprecated): not a normal. With `position.w` it holds the river's parameters: flow speed, width,
    /// distance along, alpha fade and position across (RsRiver's order; RsRiverDeprecated has them in another order).
    normal: Vector4<f32>,

    /// Tangent vector for normal mapping (x, y, z, w).
    /// Often stored as u8 normalized in file, expanded to f32 in memory.
    /// In the rivers of Three Kingdoms it goes along v, and the bitangent along u, instead of the other way around.
    tangent: Vector4<f32>,

    /// Bitangent vector for normal mapping (x, y, z, w).
    /// Often stored as u8 normalized in file, expanded to f32 in memory.
    bitangent: Vector4<f32>,

    /// Vertex color (r, g, b, a). Typically unused in modern rendering (textures used instead).
    color: Vector4<f32>,

    /// Bone indices for skeletal animation (up to 4 bones).
    /// For Weighted format: only first 2 are used.
    /// For Cinematic format: all 4 are used.
    bone_indices: Vector4<u8>,

    /// Bone weights for skeletal animation (up to 4 weights), as stored: u8 percentages in the file, expanded to f32 in memory.
    /// Weighted vertices store one weight that counts: see [`Vertex::skinning_weights`] for the weights the game skins with.
    weights: Vector4<f32>,

    /// Four bytes as stored, whose meaning depends on the layout. DefaultMaterial layout: the vertex colour (BGRA; in cloth
    /// simulation vertices the alpha is the particle's weight, 0 pinned and 255 free). TextureComboVertexWind: the wind weights.
    /// CustomTerrain: the normal's bytes (z, y, x) and the blend weight in the alpha (0 on the plateau, 255 on the faces).
    /// Weighted and Cinematic (version 8+), Grass, Uk12, StandardSimple: unknown. River: 0 in every known file.
    uk_1: Vector4<u8>,

    /// Second position of the vertex (x, y, z, w). Seen in bow wave vertices and in tree vertices, where it's the LOD position:
    /// the position the vertex is drawn at, blended with `position` by the weights in `texture_coordinate2` (full detail vertices
    /// keep `position` at the origin and are drawn entirely at this one).
    position2: Vector4<f32>,

    /// Unknown pair of values of tree vertices. Small integers stored as f16. The game's tree shaders don't read it.
    uk_2: Vector2<f32>,

    /// Tree vertices: the vertex colour (r, g, b, values up to 2) and the wind weight (a: how much the vertex sways). Stored as f16.
    tree_colour_wind: Vector4<f32>,

    /// Unknown value of bow wave vertices, 0 or 1.
    uk_4: f32,
}

//---------------------------------------------------------------------------//
//                            Implementation
//---------------------------------------------------------------------------//

impl TryFrom<u16> for VertexFormat {
    type Error = RLibError;
    fn try_from(value: u16) -> Result<Self> {
        match value {
            _ if value == Self::Static as u16 => Ok(Self::Static),
            _ if value == Self::Collision as u16 => Ok(Self::Collision),
            _ if value == Self::Weighted as u16 => Ok(Self::Weighted),
            _ if value == Self::Cinematic as u16 => Ok(Self::Cinematic),
            _ if value == Self::Grass as u16 => Ok(Self::Grass),
            _ if value == Self::Tree as u16 => Ok(Self::Tree),
            _ if value == Self::Billboard as u16 => Ok(Self::Billboard),
            _ if value == Self::Rope as u16 => Ok(Self::Rope),
            _ if value == Self::Uk8 as u16 => Ok(Self::Uk8),
            _ if value == Self::Uk12 as u16 => Ok(Self::Uk12),
            _ if value == Self::River as u16 => Ok(Self::River),
            _ if value == Self::ClothSim as u16 => Ok(Self::ClothSim),
            _ => Err(RLibError::DecodingRigidModelUnknownVertexFormat(value))
        }
    }
}

impl From<VertexFormat> for u16 {
    fn from(value: VertexFormat) -> u16 {
        value as u16
    }
}

impl Vertex {

    /// Returns the bone weights the game's vertex shaders skin this vertex with.
    ///
    /// A Weighted (2 bone) vertex stores one weight that counts: the shader gives the first bone `weights.x` and the second
    /// `1 - weights.x`, never reading the second stored weight (0 in the games' own files). Every other format's weights are
    /// returned as stored.
    ///
    /// # Arguments
    ///
    /// * `vtype` - Vertex format of the mesh the vertex belongs to.
    pub fn skinning_weights(&self, vtype: VertexFormat) -> Vector4<f32> {
        match vtype {
            VertexFormat::Weighted => Vector4::new(self.weights.x, 1.0 - self.weights.x, 0.0, 0.0),
            _ => self.weights,
        }
    }

    /// Reads a vertex from binary data based on the vertex format and material type.
    ///
    /// Different combinations of vertex format and material type have different binary
    /// layouts. This function dispatches to the appropriate reading logic based on
    /// the format/material combination.
    ///
    /// # Arguments
    ///
    /// * `data` - Binary data source.
    /// * `version` - RigidModel version (affects layout for some formats).
    /// * `vtype` - Vertex format specifying the data layout.
    /// * `mtype` - Material type (affects layout for static vertices).
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The vertex format is unknown ([`RLibError::DecodingRigidModelUnknownVertexFormat`])
    /// - The vertex format is unsupported for the material type
    ///   ([`RLibError::DecodingRigidModelUnsupportedVertexFormatForMaterial`])
    pub fn read<R: ReadBytes>(data: &mut R, version: u32, vtype: VertexFormat, mtype: MaterialType) -> Result<Self> {
        let mut v = Self::default();
        match vtype {
            VertexFormat::Static => match static_layout(version, mtype) {
                MaterialType::TiledDirtmap |
                MaterialType::StandardAmbient |
                MaterialType::Decal |
                MaterialType::DecalDirtmap |
                MaterialType::Dirtmap |
                MaterialType::Cloth |
                MaterialType::Unlit |
                MaterialType::WaterDisplaceVolume |
                MaterialType::StandardV4 |
                MaterialType::DefaultMaterial => {
                    v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                    v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                    v.texture_coordinate2 = data.read_vector_2_f32_from_vector_2_f16()?;
                    v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.bitangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.uk_1 = data.read_vector_4_u8()?;
                },
                // Terrain vertices: x, height, z and an alpha (0 on the edges and the skirt), then the normal. The alpha is no
                // scale: the game places each vertex at its raw x, height, z.
                MaterialType::RsTerrain => {
                    v.position = data.read_vector_4_f32_from_vector_4_f16()?;
                    v.normal = data.read_vector_4_f32_from_vector_4_f16()?;
                },
                // Up to version 6 this type is a terrain block (RS_TERRAIN_depreciated2), read as RsTerrain's.
                MaterialType::WeightedTextureBlend if version <= 6 => {
                    v.position = data.read_vector_4_f32_from_vector_4_f16()?;
                    v.normal = data.read_vector_4_f32_from_vector_4_f16()?;
                },
                // From version 7 on, these vertices only have a position.
                MaterialType::WeightedTextureBlend => {
                    v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                },
                // The terrain block BOB writes: x, height, z and an alpha, as RsTerrain's.
                MaterialType::ProjectedDecalV4 => {
                    v.position = data.read_vector_4_f32_from_vector_4_f16()?;
                },
                MaterialType::RsRiverDeprecated |
                MaterialType::RsRiver => {
                    v.position = data.read_vector_4_f32()?;
                    v.normal = data.read_vector_4_f32()?;
                },
                MaterialType::ProjectedDecal |
                MaterialType::ProjectedDecalV2 |
                MaterialType::ProjectedDecalV3 => {
                    v.position = data.read_vector_4_f32()?;
                },
                // These store no vertex data: their indices point to the vertices of another mesh.
                MaterialType::StaticPointLight |
                MaterialType::NonRenderable |
                MaterialType::BurningFrameV3 |
                MaterialType::RainV3 => {},
                MaterialType::TextureCombo |
                MaterialType::TextureComboVertexWind => {
                    v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                    v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                    v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.bitangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.uk_1 = data.read_vector_4_u8()?;
                },
                MaterialType::StandardSimple => {
                    v.position = data.read_vector_4_f32_from_vec_3_f32()?;
                    v.texture_coordinate = Vector2::new(data.read_f32()?, data.read_f32()?);
                    v.texture_coordinate2 = Vector2::new(data.read_f32()?, data.read_f32()?);
                    v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.bitangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.uk_1 = data.read_vector_4_u8()?;
                },
                MaterialType::DebugGeometry => {
                    v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                    v.normal = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                    v.color = data.read_vector_4_f32_pct_from_vector_4_u8()?;
                },
                MaterialType::BowWave => {
                    v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                    v.position2 = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                    v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                    v.uk_4 = data.read_f32()?;
                },
                // Up to version 6 the last 8 bytes are four f16: the uv, then two the shader passes on (0 in every file).
                MaterialType::CustomTerrain if version <= 6 => {
                    v.position = data.read_vector_4_f32()?;
                    v.uk_1 = data.read_vector_4_u8()?;
                    v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                    v.texture_coordinate2 = data.read_vector_2_f32_from_vector_2_f16()?;
                },
                MaterialType::CustomTerrain => {
                    v.position = data.read_vector_4_f32()?;
                    v.uk_1 = data.read_vector_4_u8()?;
                    v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                    v.texture_coordinate = Vector2::new(data.read_f32()?, data.read_f32()?);
                },
                MaterialType::TerrainBlend => {
                    v.position = data.read_vector_4_f32()?;
                    v.normal = data.read_vector_4_f32()?;
                },
                MaterialType::AlphaBlend => {
                    v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                    v.texture_coordinate2 = data.read_vector_2_f32_from_vector_2_f16()?;
                }
                _ => return Err(RLibError::DecodingRigidModelUnsupportedVertexFormatForMaterial(vtype.into(), mtype.into()))
            },

            VertexFormat::Collision => {
                v.position = data.read_vector_4_f32_from_vec_3_f32()?;
                v.normal = data.read_vector_4_f32_from_vec_3_f32()?;
            }

            VertexFormat::Weighted => {
                v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;

                let bone_indices = data.read_vector_2_u8()?;
                v.bone_indices = Vector4::new(bone_indices.x, bone_indices.y, 0, 0);

                let weights = data.read_vector_2_f32_pct_from_vector_2_u8()?;
                v.weights = Vector4::new(weights.x, weights.y, 0.0, 0.0);

                v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.bitangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;

                if version >= 8 {
                    v.uk_1 = data.read_vector_4_u8()?;
                }
            }
            VertexFormat::Cinematic => {
                v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;

                // w is not used in this one.
                v.bone_indices = data.read_vector_4_u8()?;
                v.weights = data.read_vector_4_f32_pct_from_vector_4_u8()?;
                v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.bitangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;

                if version >= 8 {
                    v.uk_1 = data.read_vector_4_u8()?;
                }
            }
            VertexFormat::Grass => {
                v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                v.texture_coordinate = Vector2::new(data.read_f32()?, data.read_f32()?);
                v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.uk_1 = data.read_vector_4_u8()?;
            }
            VertexFormat::Tree => {
                v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                v.position2 = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                v.normal = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                v.tangent = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                v.bitangent = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                v.texture_coordinate2 = data.read_vector_2_f32_from_vector_2_f16()?;
                v.uk_2 = data.read_vector_2_f32_from_vector_2_f16()?;
                v.tree_colour_wind = data.read_vector_4_f32_from_vector_4_f16()?;
            }
            VertexFormat::Billboard |
            VertexFormat::Uk8 => {
                v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
            }
            VertexFormat::Uk12 if version <= 6 => {
                v.position = data.read_vector_4_f32_from_vector_4_f16()?;
                v.normal = data.read_vector_4_f32_from_vector_4_f16()?;
            }
            VertexFormat::Uk12 => {
                v.position = data.read_vector_4_f32_normal_from_vector_4_f16()?;
                v.texture_coordinate = data.read_vector_2_f32_from_vector_2_f16()?;
                v.texture_coordinate2 = data.read_vector_2_f32_from_vector_2_f16()?;
                v.uk_1 = data.read_vector_4_u8()?;
            }

            VertexFormat::River => {
                v.position = data.read_vector_4_f32()?;
                v.texture_coordinate = Vector2::new(data.read_f32()?, data.read_f32()?);
                v.texture_coordinate2 = Vector2::new(data.read_f32()?, data.read_f32()?);
                v.normal = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.tangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.bitangent = data.read_vector_4_f32_normal_from_vector_4_u8()?;
                v.uk_1 = data.read_vector_4_u8()?;
            }
            _ => return Err(RLibError::DecodingRigidModelUnknownVertexFormat(vtype.into()))
        }

        Ok(v)
    }

    /// Writes a vertex to binary data based on the vertex format and material type.
    ///
    /// Different combinations of vertex format and material type have different binary
    /// layouts. This function dispatches to the appropriate writing logic based on
    /// the format/material combination.
    ///
    /// # Arguments
    ///
    /// * `data` - Output buffer.
    /// * `version` - RigidModel version (affects layout for some formats).
    /// * `vtype` - Vertex format specifying the data layout.
    /// * `mtype` - Material type (affects layout for static vertices).
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The vertex format is unknown ([`RLibError::DecodingRigidModelUnknownVertexFormat`])
    /// - The vertex format is unsupported for the material type
    ///   ([`RLibError::DecodingRigidModelUnsupportedVertexFormatForMaterial`])
    pub fn write<W: WriteBytes>(&self, data: &mut W, version: u32, vtype: VertexFormat, mtype: MaterialType) -> Result<()> {
        match vtype {
            VertexFormat::Static => match static_layout(version, mtype) {
                MaterialType::TiledDirtmap |
                MaterialType::StandardAmbient |
                MaterialType::Decal |
                MaterialType::DecalDirtmap |
                MaterialType::Dirtmap |
                MaterialType::Cloth |
                MaterialType::Unlit |
                MaterialType::WaterDisplaceVolume |
                MaterialType::StandardV4 |
                MaterialType::DefaultMaterial => {
                    data.write_vector_4_f32_normal_as_vector_4_f16(self.position)?;
                    data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                    data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate2)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.bitangent)?;

                    // Color? Causes difference when processing if treated as color.
                    data.write_vector_4_u8(self.uk_1)?;
                }
                MaterialType::RsTerrain => {
                    data.write_vector_4_f32_as_vector_4_f16(*self.position())?;
                    data.write_vector_4_f32_as_vector_4_f16(*self.normal())?;
                }
                MaterialType::WeightedTextureBlend if version <= 6 => {
                    data.write_vector_4_f32_as_vector_4_f16(*self.position())?;
                    data.write_vector_4_f32_as_vector_4_f16(*self.normal())?;
                }
                MaterialType::WeightedTextureBlend => {
                    data.write_vector_4_f32_normal_as_vector_4_f16(*self.position())?;
                }
                MaterialType::ProjectedDecalV4 => {
                    data.write_vector_4_f32_as_vector_4_f16(*self.position())?;
                }
                MaterialType::RsRiverDeprecated |
                MaterialType::RsRiver => {
                    data.write_vector_4_f32(*self.position())?;
                    data.write_vector_4_f32(*self.normal())?;
                }
                MaterialType::ProjectedDecal |
                MaterialType::ProjectedDecalV2 |
                MaterialType::ProjectedDecalV3 => {
                    data.write_vector_4_f32(*self.position())?;
                }
                MaterialType::StaticPointLight |
                MaterialType::NonRenderable |
                MaterialType::BurningFrameV3 |
                MaterialType::RainV3 => {}
                MaterialType::TextureCombo |
                MaterialType::TextureComboVertexWind => {
                    data.write_vector_4_f32_normal_as_vector_4_f16(self.position)?;
                    data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.bitangent)?;
                    data.write_vector_4_u8(self.uk_1)?;
                }
                MaterialType::StandardSimple => {
                    data.write_vector_4_f32_to_vector_3_f32(self.position)?;
                    data.write_f32(self.texture_coordinate.x)?;
                    data.write_f32(self.texture_coordinate.y)?;
                    data.write_f32(self.texture_coordinate2.x)?;
                    data.write_f32(self.texture_coordinate2.y)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.bitangent)?;
                    data.write_vector_4_u8(self.uk_1)?;
                }
                MaterialType::DebugGeometry => {
                    data.write_vector_4_f32_normal_as_vector_4_f16(self.position)?;
                    data.write_vector_4_f32_normal_as_vector_4_f16(self.normal)?;
                    data.write_vector_4_f32_pct_as_vector_4_u8(self.color)?;
                }
                MaterialType::BowWave => {
                    data.write_vector_4_f32_normal_as_vector_4_f16(self.position)?;
                    data.write_vector_4_f32_normal_as_vector_4_f16(self.position2)?;
                    data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                    data.write_f32(self.uk_4)?;
                }
                MaterialType::CustomTerrain if version <= 6 => {
                    data.write_vector_4_f32(self.position)?;
                    data.write_vector_4_u8(self.uk_1)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                    data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                    data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate2)?;
                }
                MaterialType::CustomTerrain => {
                    data.write_vector_4_f32(self.position)?;
                    data.write_vector_4_u8(self.uk_1)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                    data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                    data.write_f32(self.texture_coordinate.x)?;
                    data.write_f32(self.texture_coordinate.y)?;
                }
                MaterialType::TerrainBlend => {
                    data.write_vector_4_f32(*self.position())?;
                    data.write_vector_4_f32(*self.normal())?;
                }
                MaterialType::AlphaBlend => {
                    data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                    data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate2)?;
                }
                _ => return Err(RLibError::DecodingRigidModelUnsupportedVertexFormatForMaterial(vtype.into(), mtype.into()))
            },

            VertexFormat::Collision => {
                data.write_vector_4_f32_to_vector_3_f32(self.position)?;
                data.write_vector_4_f32_to_vector_3_f32(self.normal)?;
            }

            VertexFormat::Weighted => {
                data.write_vector_4_f32_normal_as_vector_4_f16(self.position)?;
                data.write_vector_2_u8(Vector2::new(self.bone_indices.x, self.bone_indices.y))?;
                data.write_vector_2_f32_pct_as_vector_2_u8(Vector2::new(self.weights.x, self.weights.y))?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.bitangent)?;

                if version >= 8 {
                    data.write_vector_4_u8(self.uk_1)?;
                }
            }
            VertexFormat::Cinematic => {
                data.write_vector_4_f32_normal_as_vector_4_f16(self.position)?;
                data.write_vector_4_u8(self.bone_indices)?;
                data.write_vector_4_f32_pct_as_vector_4_u8(self.weights)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.bitangent)?;

                if version >= 8 {
                    data.write_vector_4_u8(self.uk_1)?;
                }
            }
            VertexFormat::Grass => {
                data.write_vector_4_f32_normal_as_vector_4_f16(self.position)?;
                data.write_f32(self.texture_coordinate.x)?;
                data.write_f32(self.texture_coordinate.y)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                data.write_vector_4_u8(self.uk_1)?;
            }
            VertexFormat::Tree => {
                data.write_vector_4_f32_normal_as_vector_4_f16(self.position)?;
                data.write_vector_4_f32_normal_as_vector_4_f16(self.position2)?;
                data.write_vector_4_f32_normal_as_vector_4_f16(self.normal)?;
                data.write_vector_4_f32_normal_as_vector_4_f16(self.tangent)?;
                data.write_vector_4_f32_normal_as_vector_4_f16(self.bitangent)?;
                data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate2)?;
                data.write_vector_2_f32_as_vector_2_f16(self.uk_2)?;
                data.write_vector_4_f32_as_vector_4_f16(self.tree_colour_wind)?;
            }
            VertexFormat::Billboard |
            VertexFormat::Uk8 => {
                data.write_vector_4_f32_normal_as_vector_4_f16(*self.position())?;
                data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
            }
            VertexFormat::Uk12 if version <= 6 => {
                data.write_vector_4_f32_as_vector_4_f16(self.position)?;
                data.write_vector_4_f32_as_vector_4_f16(self.normal)?;
            }
            VertexFormat::Uk12 => {
                data.write_vector_4_f32_normal_as_vector_4_f16(*self.position())?;
                data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate)?;
                data.write_vector_2_f32_as_vector_2_f16(self.texture_coordinate2)?;
                data.write_vector_4_u8(self.uk_1)?;
            }

            VertexFormat::River => {
                data.write_vector_4_f32(self.position)?;
                data.write_f32(self.texture_coordinate.x)?;
                data.write_f32(self.texture_coordinate.y)?;
                data.write_f32(self.texture_coordinate2.x)?;
                data.write_f32(self.texture_coordinate2.y)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.normal)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.tangent)?;
                data.write_vector_4_f32_normal_as_vector_4_u8(self.bitangent)?;
                data.write_vector_4_u8(self.uk_1)?;
            }
            _ => return Err(RLibError::DecodingRigidModelUnknownVertexFormat(vtype.into()))
        }

        Ok(())
    }
}
/// The material whose static vertex layout a material uses.
///
/// Up to version 6 (Attila), TerrainBlend vertices are laid out like DefaultMaterial ones (f16 position, two f16 uvs, u8 normal, tangent,
/// bitangent and colour): read as two f32 vectors instead, the position's w (f16 1.0) shows up in the high half of y, and x reaches
/// thousands. Later versions keep the f32 layout.
fn static_layout(version: u32, mtype: MaterialType) -> MaterialType {
    match mtype {
        MaterialType::TerrainBlend if version <= 6 => MaterialType::DefaultMaterial,
        _ => mtype,
    }
}

/*
/// Util to swap the x and z coordinates of a vector.
fn swap_xz(input: &Vector4<f32>) -> Vector4<f32> {
    let mut i = *input;
    i.swap_rows(0, 2);
    i
}*/
