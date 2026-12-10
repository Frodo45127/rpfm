//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Material system for RigidModel files.
//!
//! # Overview
//!
//! Materials define how meshes are rendered in Total War games. Each material type
//! has specific properties that control textures, shaders, vertex formats, and
//! rendering behavior. The material system supports 40+ different material types
//! for various rendering scenarios.
//!
//! # Material Types
//!
//! Materials are categorized by their rendering purpose:
//!
//! ## Standard Rendering
//! - **DefaultMaterial (68)**: Full-featured material for most meshes
//! - **Decal (71)**: Applied decals on surfaces
//! - **Tree (74)**, **TreeLeaf (75)**: Vegetation rendering
//! - **Grass (69)**: Grass
//! - **Water (83)**: Water surfaces
//! - **Unlit (84)**: No lighting calculations
//!
//! ## Skeletal Animation (Weighted)
//! - **WeightedSkin (70)**: Character skin with bone weights
//! - **WeightedCloth (58)**, **Cloth (60)**: Cloth simulation
//! - **Weighted (65)**: Generic weighted material
//!
//! ## Terrain
//! - **RsTerrain (66)**: Terrain block of the tiles' meshes (and, up to version 6, WeightedTextureBlend (96) and ProjectedDecalV4 (97))
//! - **CustomTerrain (49)**, **GlobalTerrain (98)**: Terrain variants
//! - **WeightedTextureBlend (96)**, **TerrainBlend (86)**: Texture blending
//! - **TiledDirtmap (63)**: Tiled dirt textures
//!
//! ## Special Effects
//! - **Collision (61)**, **CollisionShape (62)**: Collision meshes (invisible)
//! - **DebugGeometry (46)**: Debug visualization
//! - **VertexWindV2 (38)**, **StaticPointLight (45)**: Light sources
//! - **Rope (93)**: Rope rendering
//!
//! ## Projected Decals
//! - **ProjectedDecal (67)**, **ProjectedDecalV2 (87)**, **ProjectedDecalV3 (95)**, **ProjectedDecalV4 (97, from version 7)**
//!
//! # Material Data Structure
//!
//! Materials contain:
//! - **Vertex format**: Determines vertex data layout
//! - **Textures**: Diffuse, normal, specular, masks, etc.
//! - **Transformation matrices**: 3x4 matrices for positioning/attachment
//! - **Attachment points**: Named locations for effects/weapons
//! - **Shader parameters**: Strings, floats, integers, vectors
//! - **Cloth-specific data**: Physics simulation parameters (cloth materials only)
//!
//! # Texture Types
//!
//! Materials reference textures by type:
//! - **Diffuse (0)**: Base color texture
//! - **Normal (1)**: Normal mapping for surface detail
//! - **Specular (11)**, **GlossMap (12)**: Reflectivity
//! - **Mask (3)**: Alpha/transparency mask
//! - **AmbientOcclusion (5)**: Baked ambient lighting
//! - **Decal variants**: Special decal textures
//!
//! # Implementation Details
//!
//! Different material types have different data structures:
//! - **Default materials**: Full data (textures, params, attachment points)
//! - **RsTerrain**: Minimal (name + 5 unknown u32 fields)
//! - **WeightedTextureBlend**: Name + 6 unknown u32 fields
//! - **AlphaBlend**: Name only
//! - **Cloth**: Default data + cloth simulation sections (cloth_links, cloth_triangle_counts, cloth_triangles)
//!
//! See individual material variant modules for format-specific details.

use std::io::Cursor;

use getset::{Getters, MutGetters, Setters};
use nalgebra::{Matrix3x4, Vector3, Vector4};
use serde::{Deserialize, Serialize};

use crate::binary::{ReadBytes, WriteBytes};
use crate::error::{Result, RLibError};

use super::vertices::VertexFormat;
use super::{PADDED_SIZE_32, PADDED_SIZE_256};

mod alpha_blend;
mod cloth;
mod collision_shape;
mod custom_terrain;
mod default;
mod non_renderable;
mod rs_terrain;
mod rope;
mod rs_river;
mod static_point_light;
mod texture_combo;
mod standard_simple;
mod standard_v4;
mod weighted_cloth;
mod projected_decal;
mod projected_decal_v4;
mod weighted_texture_blend;

#[cfg(test)] mod materials_test;

//---------------------------------------------------------------------------//
//                              Enum & Structs
//---------------------------------------------------------------------------//

/// Material type identifier determining rendering behavior and data structure.
///
/// Each material type corresponds to a specific shader and vertex format combination.
/// The numeric value is stored in the RigidModel file format as a u16.
///
/// # Categories
///
/// - **22-46**: Effects and special materials (BowWave, VertexWindV2, DebugGeometry)
/// - **49-64**: Terrain and campaign materials
/// - **65-82**: Weighted (skeletal) materials and variants
/// - **83-100**: Water, unlit, terrain blends, projected decals
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[repr(u16)]
pub enum MaterialType {
    /// Boat bow wave effect (water displacement).
    BowWave = 22,
    /// A placeholder the game draws nothing of (the engine's `RS_NO_RENDER`): a name and a transform, like the points ships hang their
    /// flags from. Its vertices store no data: the vertex count is kept, and the indices.
    NonRenderable = 26,
    /// The engine's `RS_STANDARD_SIMPLE`, seen in versions 1 and 3 (Attila's `test_box` skybox). Attila's engine draws nothing of it.
    StandardSimple = 27,
    /// The engine's `RS_POINT_LIGHT`, an older point light. Attila's engine draws nothing of it, and no layout is known.
    PointLight = 28,
    /// Texture combo with vertex-based wind animation.
    TextureComboVertexWind = 29,
    /// Combined texture material.
    TextureCombo = 30,
    /// Waterfall decal effect.
    DecalWaterfall = 31,
    /// The engine's `RS_STANDARD_V3`. Attila's engine draws nothing of it, and no layout is known.
    StandardV3 = 32,
    /// The engine's `RS_BURNING_PANEL_V2`. Attila's engine draws nothing of it, and no layout is known.
    BurningPanelV2 = 34,
    /// The engine's `RS_VERTEX_WIND_V2`. Attila's engine draws nothing of it, and no layout is known.
    VertexWindV2 = 38,
    /// The engine's `RS_TREE_CAMPAIGN_V2`: a campaign tree. Attila's engine reads two names from its header, but its full layout isn't
    /// known and no file has one, so it isn't read.
    TreeCampaignV2 = 40,
    /// A point light (the engine's `RS_POINT_LIGHT_V2`): the name of a light of `lighting/lights.xml` and its position.
    StaticPointLight = 45,
    /// Debug visualization geometry (wireframe, normals, etc.).
    DebugGeometry = 46,
    /// The older river block of the tiles' meshes, inner and outfield alike (the engine's `RS_RIVER_depreciated` in Rome 2, Attila
    /// and Warhammer III): Rome 2's rivers and Attila's older tiles'.
    RsRiverDeprecated = 48,
    /// The engine's `RS_STANDARD_V4`, seen in versions 1 and 3 (statues, the Greek agora buildings). Has no vertex format. Attila's
    /// engine draws nothing of it.
    StandardV4 = 54,
    /// The engine's `RS_BURNING_FRAME_V3`, seen in versions 1 and 3 (the burning variant of some buildings). Has no vertex data, only
    /// indices into the vertices of another mesh. Attila's engine draws nothing of it.
    BurningFrameV3 = 56,
    /// The engine's `RS_RAIN_V3`, seen in versions 1 and 3 (the rain variant of some buildings). Has no vertex data, only indices into
    /// the vertices of another mesh. Attila's engine draws nothing of it.
    RainV3 = 57,
    /// Custom terrain material variant.
    CustomTerrain = 49,
    /// Cloth material with skeletal weights and physics.
    WeightedCloth = 58,
    /// Cloth material with physics simulation.
    Cloth = 60,
    /// Collision mesh (invisible, physics only).
    Collision = 61,
    /// Collision shape variant.
    CollisionShape = 62,
    /// Tiled dirt texture mapping.
    TiledDirtmap = 63,
    /// The standard material with an ambient occlusion map (the engine's `RS_STANDARD_AMBIENT_V5`; ships, buildings).
    StandardAmbient = 64,
    /// Generic weighted material (skeletal animation).
    Weighted = 65,
    /// Terrain block of the tiles' meshes (the engine's `RS_TERRAIN` in Rome 2, `RS_TERRAIN_depreciated` from Attila on).
    RsTerrain = 66,
    /// Projected decal (first version).
    ProjectedDecal = 67,
    /// Default full-featured material (most common).
    #[default]
    DefaultMaterial = 68,
    /// Grass and vegetation material.
    Grass = 69,
    /// Weighted skin material (characters with bone weights).
    WeightedSkin = 70,
    /// Surface decal material.
    Decal = 71,
    /// Decal with dirt mapping.
    DecalDirtmap = 72,
    /// Dirt map material.
    Dirtmap = 73,
    /// Tree trunk/branch material.
    Tree = 74,
    /// Tree leaf material (alpha transparency).
    TreeLeaf = 75,
    /// Weighted decal (animated decals on characters).
    WeightedDecal = 77,
    /// Weighted decal with dirt mapping.
    WeightedDecalDirtmap = 78,
    /// Weighted dirt mapping.
    WeightedDirtmap = 79,
    /// Weighted skin with decal overlay.
    WeightedSkinDecal = 80,
    /// Weighted skin with decal and dirt mapping.
    WeightedSkinDecalDirtmap = 81,
    /// Weighted skin with dirt mapping.
    WeightedSkinDirtmap = 82,
    /// Water surface material.
    Water = 83,
    /// Unlit material (no lighting calculations, full bright).
    Unlit = 84,
    /// Weighted unlit material.
    WeightedUnlit = 85,
    /// Terrain texture blending material.
    TerrainBlend = 86,
    /// Projected decal version 2.
    ProjectedDecalV2 = 87,
    /// Ignored/placeholder material.
    Ignore = 88,
    /// Billboard-style tree material (always faces camera).
    TreeBillboardMaterial = 89,
    /// River block of the tiles' meshes (the engine's `RS_RIVER`): Attila's rivers.
    RsRiver = 90,
    /// Water displacement volume (physics interaction).
    WaterDisplaceVolume = 91,
    /// A rope of the older layout (the engine's `RS_ROPE_V5`): as Rope's, without the header's low point index.
    RopeV5 = 92,
    /// A rope (the engine's `RS_ROPE_V6`): the default material, then the rope's header and its nodes and links.
    Rope = 93,
    /// Campaign map vegetation.
    CampaignVegetation = 94,
    /// Projected decal version 3.
    ProjectedDecalV3 = 95,
    /// Weighted texture blending (the engine's `weighted_texture_blend` in Warhammer III). Up to version 6 (Attila, Thrones of
    /// Britannia) this id is a terrain block of the tiles' meshes instead, the engine's `RS_TERRAIN_depreciated2`, laid out as
    /// RsTerrain's.
    WeightedTextureBlend = 96,
    /// Projected decal version 4 (the engine's `projected_decal_v4` in Warhammer III). Up to version 6 (Attila, Thrones of Britannia)
    /// this id is the terrain block of the tiles' meshes instead, the engine's `RS_TERRAIN`, as BOB writes them: RsTerrain's layout
    /// with the block's index count.
    ProjectedDecalV4 = 97,
    /// Global terrain material.
    GlobalTerrain = 98,
    /// Overlay decal material.
    DecalOverlay = 99,
    /// Alpha-blended material.
    AlphaBlend = 100,
}

/// Complete material definition with textures, transforms, and shader parameters.
///
/// Materials contain all rendering data except geometry. The exact fields present
/// depend on the material type - some types use only a subset of these fields.
///
/// # Field Organization
///
/// - **Identification**: `vertex_format`, `name`
/// - **Unknown fields**: `uk_1` through `uk_6` (only in certain material types)
/// - **Textures**: `texture_directory`, `textures` list
/// - **Transforms**: `v_pivot`, `matrix1/2/3`, matrix indices
/// - **Attachments**: `attachment_points` for effects/weapons
/// - **Shader params**: `params_string`, `params_f32`, `params_i32`, `params_vector4df32`
/// - **Cloth physics**: `cloth_links`, `cloth_triangle_counts`, `cloth_triangles` (cloth materials only)
///
/// # Matrix Storage
///
/// 3x4 matrices are stored in the same format as skeleton bind pose matrices.
/// The implicit fourth row `[0, 0, 0, 1]` must be added when converting to 4x4.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct Material {
    /// Vertex format determining vertex data layout.
    vertex_format: VertexFormat,
    
    /// Material name (human-readable identifier).
    name: String,

    /// Second name, only in materials of types 56 and 57: the name of the mesh followed by a suffix, like `burning` or `rain`.
    name2: String,

    /// Bytes found after the end of `name` in its padded field, usually leftovers of the program that wrote the file.
    /// They're kept so the file is written back as it was.
    name_padding: Vec<u8>,

    /// WeightedTextureBlend from version 7 (Warhammer): the six values after its name, whose meaning isn't known (`uk_1` to `uk_6`).
    uk_1: u32,
    uk_2: u32,
    uk_3: u32,
    uk_4: u32,
    uk_5: u32,
    uk_6: u32,
    /// Terrain blocks (RsTerrain; up to version 6 WeightedTextureBlend and ProjectedDecalV4): the header's second name, empty in every
    /// Attila file (the engine's `RIGID_TERRAIN_MESH_HEADER::m_duplicate_name`).
    duplicate_name: String,
    /// Terrain blocks: the tile's size along x, in metres (`m_tile_dimension_x`).
    tile_dimension_x: u32,
    /// Terrain blocks: the tile's size along z, in metres (`m_tile_dimension_y`).
    tile_dimension_y: u32,
    /// Terrain blocks: the height samples per row, the size along x plus 1 (`m_tile_pitch`).
    tile_pitch: u32,
    /// Terrain blocks: the step between samples, 1 in every file (`m_tile_step`).
    tile_step: u32,
    /// Terrain blocks: the overlap size, 16 in every file (`m_overlap_size`).
    overlap_size: u32,
    /// Terrain blocks with the second header (up to version 6 WeightedTextureBlend and ProjectedDecalV4): the shadow index count
    /// (`RIGID_TERRAIN_MESH_HEADER_V2::m_shadow_indices`; BOB counts the indices of the block's surface triangles).
    shadow_indices: u32,
    /// Projected decals: the decal's type (`PROJECTED_DECAL_HEADER::m_decal_type`).
    decal_type: u32,
    /// ProjectedDecalV2 and V3: the decal's parallax scale (`m_parallax_scale`).
    parallax_scale: f32,
    /// ProjectedDecalV2 and V3: whether the decal is tiled, as a float (`m_tiled`).
    tiled: f32,
    /// ProjectedDecalV3: the decal box's turn about y, in radians (`m_decal_angle`).
    decal_angle: f32,
    /// CollisionShape: the shape (`COLLISION_SHAPE_HEADER_V5::m_shape`: 0 sphere, 1 ellipse, 2 box, 3 cylinder; 0 in every Attila file).
    collision_shape: u32,
    /// WeightedCloth: the main bone count (`WEIGHTED_CLOTH_MESH::m_num_main_bones`; 0 in every Attila file).
    main_bone_count: u32,
    /// Directory path for texture files (relative to game data directory).
    texture_directory: String,

    /// Filter settings (NOT part of file format, runtime-only).
    filters: String,

    /// Padding byte 0 (alignment/reserved).
    padding_byte0: u8,
    /// Padding byte 1 (alignment/reserved).
    padding_byte1: u8,

    /// Pivot point for transformations.
    v_pivot: Vector3<f32>,

    /// Center of the box a projected decal is projected in.
    decal_center: Vector3<f32>,

    /// Size of the box a projected decal is projected in.
    decal_size: Vector3<f32>,

    /// Center of the sphere around a collision shape.
    sphere_center: Vector3<f32>,

    /// Radius of the sphere around a collision shape.
    sphere_radius: f32,

    /// Bones of the cloth simulation of weighted cloth materials.
    cloth_bones: Vec<ClothBone>,

    /// Simulation data of rope materials.
    rope: Rope,
    
    /// Transform matrix 1 (3x4, implicit 4th row: [0, 0, 0, 1]).
    matrix1: Matrix3x4<f32>,
    /// Transform matrix 2 (3x4, implicit 4th row: [0, 0, 0, 1]).
    matrix2: Matrix3x4<f32>,
    /// Transform matrix 3 (3x4, implicit 4th row: [0, 0, 0, 1]).
    matrix3: Matrix3x4<f32>,

    /// Matrix index in hierarchy.
    i_matrix_index: i32,
    /// Parent matrix index for hierarchical transforms.
    i_parent_matrix_index: i32,

    /// Additional padding bytes (variable length).
    sz_padding: Vec<u8>,

    /// Named attachment points for weapons, effects, banners, etc.
    attachment_points: Vec<AttachmentPointEntry>,
    
    /// Texture list with type and path for each texture.
    textures: Vec<Texture>,
    
    /// String shader parameters (index, value pairs). No Attila file has any, and Attila's engine steps over them as fixed 24-byte
    /// records (its in-memory `PARAM_STRING_ENTRY`, which holds a pointer), so their layout here (an i32 and a sized string) is a guess.
    params_string: Vec<(i32, String)>,
    /// Float shader parameters (index, value pairs).
    params_f32: Vec<(i32, f32)>,
    /// Integer shader parameters (index, value pairs).
    params_i32: Vec<(i32, i32)>,
    /// Vector4 shader parameters (index, value pairs).
    params_vector4df32: Vec<(i32, Vector4<f32>)>,

    /// Cloth materials: the simulation's distance constraints over the particles (the mesh's first `cloth_triangle_counts.len()`
    /// vertices), every triangle edge plus one bend link per pair of adjacent triangles, solved in this order.
    cloth_links: Vec<ClothLink>,
    /// Cloth materials: per particle, the number of triangles touching it. Its length is the particle count.
    cloth_triangle_counts: Vec<ClothTriangleCount>,
    /// Cloth materials: the triangles touching each particle, particle after particle (`cloth_triangle_counts` of them each). Used for
    /// the particles' normals and frames, not for the dynamics.
    cloth_triangles: Vec<ClothTriangle>,
}

/// Named attachment point for visual effects, weapons, or equipment.
///
/// Attachment points define locations on a model where other objects can be attached,
/// such as weapon hardpoints, banner poles, or particle effect emitters.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct AttachmentPointEntry {
    /// Attachment point name (e.g., "weapon_1", "engine_exhaust").
    name: String,
    
    /// 3x4 transform matrix positioning the attachment point (implicit 4th row: [0, 0, 0, 1]).
    matrix: Matrix3x4<f32>,
    
    /// Bone ID for skeletal attachment (0 for non-skeletal).
    bone_id: u32,
}

/// Texture reference with type and file path.
/// The simulation data of a rope material: a chain of nodes joined by links.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct Rope {

    /// The connection the rope's first node is tied to, or -1 (the engine's `ROPE_HEADER_V6::m_first_connection`).
    first_connection: i32,

    /// The mesh the first connection is on, or -1 (`m_first_mesh_index`).
    first_mesh_index: i32,

    /// The connection the rope's last node is tied to, or -1 (`m_last_connection`). When it's set, the game walks the nodes from the
    /// last to the first.
    last_connection: i32,

    /// The mesh the last connection is on, or -1 (`m_last_mesh_index`).
    last_mesh_index: i32,

    /// The rope's radius, in model units (around 0.03): half the width of the drawn ribbon (`m_radius`).
    radius: f32,

    /// The rope's low point, a node index (`m_low_point_index`; 0, 3, 8, 16, 32 or 64 in Attila's files). Only in Rope (version 6 of
    /// the header): RopeV5 doesn't store it, and reads as 0.
    low_point_index: u32,

    /// Nodes of the rope, from one end to the other.
    nodes: Vec<RopeNode>,

    /// Links between consecutive nodes. There's always one fewer than nodes.
    links: Vec<RopeLink>,
}

/// A node of a rope.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct RopeNode {

    /// Position of the node.
    position: Vector3<f32>,

    /// Weight of the node in the simulation: 0 for the pinned ends, 1 for the rest.
    weight: f32,

    /// Texture coordinate v of the node along the rope, decreasing from one end to the other. The simulation doesn't read it.
    texture_v: f32,
}

/// A link between two nodes of a rope.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct RopeLink {

    /// Index of the first node.
    node_a: u32,

    /// Index of the second node.
    node_b: u32,

    /// Length of the link.
    length: f32,
}

/// A bone of the cloth simulation of a weighted cloth material, attached to a vertex of its mesh.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct ClothBone {

    /// Name of the bone: 32 UTF-16 characters (the engine's `BONE_DATA::m_name`).
    name: String,

    /// Bytes found after the end of `name` in its padded field, leftovers of the program that wrote the file: in Attila's files the
    /// second half of the field holds the same bytes in every bone of a mesh (once read as unknown values). They're kept so the file
    /// is written back as it was.
    name_padding: Vec<u8>,

    /// The bone's weight in the simulation (`m_weight`): 1 when its particle is free, 0 when it's pinned, as the pin state of its
    /// simulation vertex.
    weight: f32,

    /// Transform of the bone: its inverse bind pose (`m_matrix`).
    matrix: Matrix3x4<f32>,

    /// Index of the parent bone, or -1 (`m_parent_index`).
    parent_index: i32,

    /// Index of the vertex of the mesh the bone is attached to (`m_vertex_index`).
    vertex_index: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct Texture {
    /// Texture type/slot (diffuse, normal, specular, etc.).
    tex_type: TextureType,
    
    /// Relative path to texture file (from `texture_directory`).
    path: String,
}

/// Texture type identifier for shader texture slots.
///
/// Determines which shader texture slot this texture is bound to during rendering.
/// The numeric value is stored as an i32 in the file format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum TextureType {
    /// Base color/albedo texture.
    #[default]
    Diffuse = 0,
    /// Normal map for surface detail (tangent space).
    Normal = 1,
    /// Alpha/transparency mask.
    Mask = 3,
    /// Material map of older games, like Rome II and Attila.
    LegacyMaterialMap = 4,
    /// Baked ambient occlusion.
    AmbientOcclusion = 5,
    /// Tessellation displacement map (red channel: the offset along the normal), bound as `t_tesselation_displacement_map` by the
    /// Rome II / Attila / Thrones of Britannia engine when tessellation is enabled.
    Displacement = 6,
    /// Tiling dirt texture (UV set 2).
    TilingDirtUV2 = 7,
    /// Dirt alpha mask.
    DirtAlphaMask = 8,
    /// Skin mask texture.
    SkinMask = 10,
    /// Specular reflectivity map.
    Specular = 11,
    /// Gloss/smoothness map (specular roughness).
    GlossMap = 12,
    /// Decal dirt map.
    DecalDirtmap = 13,
    /// Decal dirt mask.
    DecalDirtmask = 14,
    /// Decal alpha mask.
    DecalMask = 15,
    /// Damaged diffuse texture variant.
    DiffuseDamage = 17,
    /// PBR base color.
    BaseColor = 27,
    /// PBR material properties (metallic/roughness/AO packed).
    MaterialMap = 29,
}

/// A distance constraint of a cloth simulation between two of its particles.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct ClothLink {
    /// Index of the first particle.
    particle_a: i32,
    /// Index of the second particle.
    particle_b: i32,
    /// Rest length of the link: the particles' distance at rest.
    rest_length: f32,
}

/// The number of triangles of a cloth simulation touching one of its particles.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct ClothTriangleCount {
    /// Number of triangles touching the particle.
    count: i32,
}

/// A triangle of a cloth simulation, by the indices of its three particles.
#[derive(Clone, Debug, Default, PartialEq, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct ClothTriangle {
    /// Index of the first particle.
    index_0: i32,
    /// Index of the second particle.
    index_1: i32,
    /// Index of the third particle.
    index_2: i32,
}

//---------------------------------------------------------------------------//
//                            Implementation
//---------------------------------------------------------------------------//


impl Material {

    /// Reads a material from binary data based on the material type.
    ///
    /// Different material types have different binary layouts, which may change between
    /// versions of the RigidModel format. This function dispatches to the appropriate reader.
    ///
    /// # Errors
    ///
    /// Returns [`RLibError::DecodingRigidModelUnsupportedMaterialType`] if the
    /// material type is not supported.
    pub fn read<R: ReadBytes>(data: &mut R, version: u32, mtype: MaterialType) -> Result<Self> {
        Ok(match mtype {
            MaterialType::RsTerrain => Self::read_rs_terrain(data, version)?,
            MaterialType::BowWave |
            MaterialType::DebugGeometry |
            MaterialType::RsRiverDeprecated |
            MaterialType::RsRiver => Self::read_rs_river(data, version)?,
            MaterialType::WeightedTextureBlend => Self::read_weighted_texture_blend(data, version)?,
            MaterialType::ProjectedDecalV4 if version <= 6 => Self::read_projected_decal_v4(data, version)?,
            MaterialType::ProjectedDecal |
            MaterialType::ProjectedDecalV2 |
            MaterialType::ProjectedDecalV3 => Self::read_projected_decal(data, version, mtype)?,
            MaterialType::CustomTerrain => Self::read_custom_terrain(data, version)?,
            MaterialType::CollisionShape => Self::read_collision_shape(data, version)?,
            MaterialType::WeightedCloth if version <= 6 => Self::read_weighted_cloth(data, version)?,
            MaterialType::RopeV5 |
            MaterialType::Rope if version <= 6 => Self::read_rope(data, version, mtype)?,
            MaterialType::NonRenderable => Self::read_non_renderable(data, version)?,
            MaterialType::TextureCombo |
            MaterialType::TextureComboVertexWind => Self::read_texture_combo(data, version)?,
            MaterialType::StaticPointLight => Self::read_static_point_light(data, version)?,
            MaterialType::StandardSimple => Self::read_standard_simple(data, version)?,
            MaterialType::StandardV4 |
            MaterialType::BurningFrameV3 |
            MaterialType::RainV3 => Self::read_standard_v4(data, version, mtype)?,
            MaterialType::AlphaBlend => Self::read_alpha_blend(data, version)?,
            MaterialType::Cloth => Self::read_cloth(data, version)?,
            MaterialType::ProjectedDecalV4 |
            MaterialType::Water |
            MaterialType::TiledDirtmap |
            MaterialType::StandardAmbient |
            MaterialType::TerrainBlend |
            MaterialType::Weighted |
            MaterialType::Grass |
            MaterialType::WeightedSkin |
            MaterialType::Decal |
            MaterialType::DecalDirtmap |
            MaterialType::Dirtmap |
            MaterialType::Tree |
            MaterialType::TreeLeaf |
            MaterialType::WeightedDecal |
            MaterialType::WeightedDecalDirtmap |
            MaterialType::WeightedDirtmap |
            MaterialType::WeightedSkinDecal |
            MaterialType::WeightedSkinDecalDirtmap |
            MaterialType::WeightedSkinDirtmap |
            MaterialType::Unlit |
            MaterialType::WeightedUnlit |
            MaterialType::TreeBillboardMaterial |
            MaterialType::WaterDisplaceVolume |
            MaterialType::CampaignVegetation |
            MaterialType::DefaultMaterial => Self::read_default(data, version)?,
            _ => return Err(RLibError::DecodingRigidModelUnsupportedMaterialType(mtype.into()))
        })
    }

    /// Writes a material to binary data based on the material type.
    ///
    /// Different material types have different binary layouts, which may change between
    /// versions of the RigidModel format. This function dispatches to the appropriate writer.
    ///
    /// # Errors
    ///
    /// Returns [`RLibError::DecodingRigidModelUnsupportedMaterialType`] if the
    /// material type is not supported.
    pub fn write<W: WriteBytes>(&self, buffer: &mut W, version: u32, mtype: MaterialType) -> Result<()> {
        match mtype {
            MaterialType::RsTerrain => self.write_rs_terrain(buffer, version)?,
            MaterialType::BowWave |
            MaterialType::DebugGeometry |
            MaterialType::RsRiverDeprecated |
            MaterialType::RsRiver => self.write_rs_river(buffer, version)?,
            MaterialType::WeightedTextureBlend => self.write_weighted_texture_blend(buffer, version)?,
            MaterialType::ProjectedDecalV4 if version <= 6 => self.write_projected_decal_v4(buffer, version)?,
            MaterialType::ProjectedDecal |
            MaterialType::ProjectedDecalV2 |
            MaterialType::ProjectedDecalV3 => self.write_projected_decal(buffer, version, mtype)?,
            MaterialType::CustomTerrain => self.write_custom_terrain(buffer, version)?,
            MaterialType::CollisionShape => self.write_collision_shape(buffer, version)?,
            MaterialType::WeightedCloth if version <= 6 => self.write_weighted_cloth(buffer, version)?,
            MaterialType::RopeV5 |
            MaterialType::Rope if version <= 6 => self.write_rope(buffer, version, mtype)?,
            MaterialType::NonRenderable => self.write_non_renderable(buffer, version)?,
            MaterialType::TextureCombo |
            MaterialType::TextureComboVertexWind => self.write_texture_combo(buffer, version)?,
            MaterialType::StaticPointLight => self.write_static_point_light(buffer, version)?,
            MaterialType::StandardSimple => self.write_standard_simple(buffer, version)?,
            MaterialType::StandardV4 |
            MaterialType::BurningFrameV3 |
            MaterialType::RainV3 => self.write_standard_v4(buffer, version, mtype)?,
            MaterialType::AlphaBlend => self.write_alpha_blend(buffer, version)?,
            MaterialType::Cloth => self.write_cloth(buffer, version)?,
            MaterialType::ProjectedDecalV4 |
            MaterialType::Water |
            MaterialType::TiledDirtmap |
            MaterialType::StandardAmbient |
            MaterialType::TerrainBlend |
            MaterialType::Weighted |
            MaterialType::Grass |
            MaterialType::WeightedSkin |
            MaterialType::Decal |
            MaterialType::DecalDirtmap |
            MaterialType::Dirtmap |
            MaterialType::Tree |
            MaterialType::TreeLeaf |
            MaterialType::WeightedDecal |
            MaterialType::WeightedDecalDirtmap |
            MaterialType::WeightedDirtmap |
            MaterialType::WeightedSkinDecal |
            MaterialType::WeightedSkinDecalDirtmap |
            MaterialType::WeightedSkinDirtmap |
            MaterialType::Unlit |
            MaterialType::WeightedUnlit |
            MaterialType::TreeBillboardMaterial |
            MaterialType::WaterDisplaceVolume |
            MaterialType::CampaignVegetation |
            MaterialType::DefaultMaterial => self.write_default(buffer, version)?,
            _ => return Err(RLibError::DecodingRigidModelUnsupportedMaterialType(mtype.into()))
        }

        Ok(())
    }
}

impl TryFrom<u16> for MaterialType {
    type Error = RLibError;
    fn try_from(value: u16) -> Result<Self> {
        match value {
            _ if value == Self::BowWave as u16 => Ok(Self::BowWave),
            _ if value == Self::NonRenderable as u16 => Ok(Self::NonRenderable),
            _ if value == Self::StandardSimple as u16 => Ok(Self::StandardSimple),
            _ if value == Self::PointLight as u16 => Ok(Self::PointLight),
            _ if value == Self::TextureComboVertexWind as u16 => Ok(Self::TextureComboVertexWind),
            _ if value == Self::TextureCombo as u16 => Ok(Self::TextureCombo),
            _ if value == Self::DecalWaterfall as u16 => Ok(Self::DecalWaterfall),
            _ if value == Self::StandardV3 as u16 => Ok(Self::StandardV3),
            _ if value == Self::BurningPanelV2 as u16 => Ok(Self::BurningPanelV2),
            _ if value == Self::VertexWindV2 as u16 => Ok(Self::VertexWindV2),
            _ if value == Self::TreeCampaignV2 as u16 => Ok(Self::TreeCampaignV2),
            _ if value == Self::StaticPointLight as u16 => Ok(Self::StaticPointLight),
            _ if value == Self::DebugGeometry as u16 => Ok(Self::DebugGeometry),
            _ if value == Self::RsRiverDeprecated as u16 => Ok(Self::RsRiverDeprecated),
            _ if value == Self::StandardV4 as u16 => Ok(Self::StandardV4),
            _ if value == Self::BurningFrameV3 as u16 => Ok(Self::BurningFrameV3),
            _ if value == Self::RainV3 as u16 => Ok(Self::RainV3),
            _ if value == Self::CustomTerrain as u16 => Ok(Self::CustomTerrain),
            _ if value == Self::WeightedCloth as u16 => Ok(Self::WeightedCloth),
            _ if value == Self::Cloth as u16 => Ok(Self::Cloth),
            _ if value == Self::Collision as u16 => Ok(Self::Collision),
            _ if value == Self::CollisionShape as u16 => Ok(Self::CollisionShape),
            _ if value == Self::TiledDirtmap as u16 => Ok(Self::TiledDirtmap),
            _ if value == Self::StandardAmbient as u16 => Ok(Self::StandardAmbient),
            _ if value == Self::Weighted as u16 => Ok(Self::Weighted),
            _ if value == Self::RsTerrain as u16 => Ok(Self::RsTerrain),
            _ if value == Self::ProjectedDecal as u16 => Ok(Self::ProjectedDecal),
            _ if value == Self::DefaultMaterial as u16 => Ok(Self::DefaultMaterial),
            _ if value == Self::Grass as u16 => Ok(Self::Grass),
            _ if value == Self::WeightedSkin as u16 => Ok(Self::WeightedSkin),
            _ if value == Self::Decal as u16 => Ok(Self::Decal),
            _ if value == Self::DecalDirtmap as u16 => Ok(Self::DecalDirtmap),
            _ if value == Self::Dirtmap as u16 => Ok(Self::Dirtmap),
            _ if value == Self::Tree as u16 => Ok(Self::Tree),
            _ if value == Self::TreeLeaf as u16 => Ok(Self::TreeLeaf),
            _ if value == Self::WeightedDecal as u16 => Ok(Self::WeightedDecal),
            _ if value == Self::WeightedDecalDirtmap as u16 => Ok(Self::WeightedDecalDirtmap),
            _ if value == Self::WeightedDirtmap as u16 => Ok(Self::WeightedDirtmap),
            _ if value == Self::WeightedSkinDecal as u16 => Ok(Self::WeightedSkinDecal),
            _ if value == Self::WeightedSkinDecalDirtmap as u16 => Ok(Self::WeightedSkinDecalDirtmap),
            _ if value == Self::WeightedSkinDirtmap as u16 => Ok(Self::WeightedSkinDirtmap),
            _ if value == Self::Water as u16 => Ok(Self::Water),
            _ if value == Self::Unlit as u16 => Ok(Self::Unlit),
            _ if value == Self::WeightedUnlit as u16 => Ok(Self::WeightedUnlit),
            _ if value == Self::TerrainBlend as u16 => Ok(Self::TerrainBlend),
            _ if value == Self::ProjectedDecalV2 as u16 => Ok(Self::ProjectedDecalV2),
            _ if value == Self::Ignore as u16 => Ok(Self::Ignore),
            _ if value == Self::TreeBillboardMaterial as u16 => Ok(Self::TreeBillboardMaterial),
            _ if value == Self::RsRiver as u16 => Ok(Self::RsRiver),
            _ if value == Self::WaterDisplaceVolume as u16 => Ok(Self::WaterDisplaceVolume),
            _ if value == Self::RopeV5 as u16 => Ok(Self::RopeV5),
            _ if value == Self::Rope as u16 => Ok(Self::Rope),
            _ if value == Self::CampaignVegetation as u16 => Ok(Self::CampaignVegetation),
            _ if value == Self::ProjectedDecalV3 as u16 => Ok(Self::ProjectedDecalV3),
            _ if value == Self::WeightedTextureBlend as u16 => Ok(Self::WeightedTextureBlend),
            _ if value == Self::ProjectedDecalV4 as u16 => Ok(Self::ProjectedDecalV4),
            _ if value == Self::GlobalTerrain as u16 => Ok(Self::GlobalTerrain),
            _ if value == Self::DecalOverlay as u16 => Ok(Self::DecalOverlay),
            _ if value == Self::AlphaBlend as u16 => Ok(Self::AlphaBlend),
            _ => Err(RLibError::DecodingRigidModelUnsupportedMaterialType(value))
        }
    }
}

impl From<MaterialType> for u16 {
    fn from(value: MaterialType) -> u16 {
        value as u16
    }
}

impl TryFrom<i32> for TextureType {
    type Error = RLibError;
    fn try_from(value: i32) -> Result<Self> {
        match value {
            _ if value == Self::Diffuse as i32 => Ok(Self::Diffuse),
            _ if value == Self::Normal as i32 => Ok(Self::Normal),
            _ if value == Self::Mask as i32 => Ok(Self::Mask),
            _ if value == Self::LegacyMaterialMap as i32 => Ok(Self::LegacyMaterialMap),
            _ if value == Self::AmbientOcclusion as i32 => Ok(Self::AmbientOcclusion),
            _ if value == Self::Displacement as i32 => Ok(Self::Displacement),
            _ if value == Self::TilingDirtUV2 as i32 => Ok(Self::TilingDirtUV2),
            _ if value == Self::DirtAlphaMask as i32 => Ok(Self::DirtAlphaMask),
            _ if value == Self::SkinMask as i32 => Ok(Self::SkinMask),
            _ if value == Self::Specular as i32 => Ok(Self::Specular),
            _ if value == Self::GlossMap as i32 => Ok(Self::GlossMap),
            _ if value == Self::DecalDirtmap as i32 => Ok(Self::DecalDirtmap),
            _ if value == Self::DecalDirtmask as i32 => Ok(Self::DecalDirtmask),
            _ if value == Self::DecalMask as i32 => Ok(Self::DecalMask),
            _ if value == Self::DiffuseDamage as i32 => Ok(Self::DiffuseDamage),
            _ if value == Self::BaseColor as i32 => Ok(Self::BaseColor),
            _ if value == Self::MaterialMap as i32 => Ok(Self::MaterialMap),
            _ => Err(RLibError::DecodingRigidModelUnknownTextureType(value))
        }
    }
}

impl TryFrom<TextureType> for i32 {
    type Error = RLibError;
    fn try_from(value: TextureType) -> Result<i32> {
        Ok(value as i32)
    }
}

/// Reads a 0-padded string of `size` bytes, also returning the bytes after its NUL up to the last non-zero one.
///
/// The string is UTF-8, or UTF-16 if `utf16` is set.
fn read_string_0padded_with_tail<R: ReadBytes>(data: &mut R, size: usize, utf16: bool) -> Result<(String, Vec<u8>)> {
    let bytes = data.read_slice(size, false)?;
    let char_size = if utf16 { 2 } else { 1 };
    let len = bytes.chunks_exact(char_size).position(|char| char.iter().all(|x| *x == 0)).map_or(size, |chars| chars * char_size);
    let tail_end = bytes.iter().rposition(|x| *x != 0).map_or(0, |last| last + 1);
    let tail = if tail_end > len + char_size { bytes[len + char_size..tail_end].to_vec() } else { vec![] };

    let string = if utf16 { Cursor::new(&bytes[..len]).read_string_u16(len)? } else { String::from_utf8(bytes[..len].to_vec())? };
    Ok((string, tail))
}

/// Writes a 0-padded string of `size` bytes, with `tail` right after its NUL.
///
/// The string is UTF-8, or UTF-16 if `utf16` is set.
fn write_string_0padded_with_tail<W: WriteBytes>(data: &mut W, string: &str, tail: &[u8], size: usize, utf16: bool) -> Result<()> {
    let char_size = if utf16 { 2 } else { 1 };
    let string_size = if utf16 { string.encode_utf16().count() * 2 } else { string.len() };
    let used = string_size + if tail.is_empty() { 0 } else { char_size + tail.len() };
    if used > size {
        return Err(RLibError::EncodingPaddedStringError("0-Padded String".to_owned(), string.to_owned(), used, size));
    }

    if utf16 {
        data.write_string_u16(string)?;
    } else {
        data.write_string_u8(string)?;
    }

    if !tail.is_empty() {
        data.write_all(&vec![0; char_size])?;
        data.write_all(tail)?;
    }

    data.write_all(&vec![0; size - used]).map_err(From::from)
}

/// Reads a 0-padded string of `size` characters: one byte each, or two in version 5 RigidModels, which use UTF-16.
fn read_padded_string<R: ReadBytes>(data: &mut R, version: u32, size: usize) -> Result<String> {
    if version <= 5 {
        data.read_string_u16_0padded(size * 2)
    } else {
        data.read_string_u8_0padded(size)
    }
}

/// Writes a 0-padded string of `size` characters: one byte each, or two in version 5 RigidModels, which use UTF-16.
fn write_padded_string<W: WriteBytes>(data: &mut W, version: u32, string: &str, size: usize) -> Result<()> {
    if version <= 5 {
        data.write_string_u16_0padded(string, size * 2, true)
    } else {
        data.write_string_u8_0padded(string, size, true)
    }
}
