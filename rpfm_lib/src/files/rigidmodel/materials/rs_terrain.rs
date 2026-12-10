//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use super::*;

//---------------------------------------------------------------------------//
//                            Implementation
//---------------------------------------------------------------------------//

/// The terrain blocks of the tiles' meshes: the engine's `RIGID_TERRAIN_MESH_HEADER` (RsTerrain, 84 bytes; 148 in version 5) and, up to
/// version 6, `RIGID_TERRAIN_MESH_HEADER_V2` (WeightedTextureBlend and ProjectedDecalV4, the engine's `RS_TERRAIN_V3` and
/// `RS_TERRAIN_V4`), which adds the shadow index count. Two names of 32 characters, the tile's dimensions, pitch and step, and the
/// overlap size.
impl Material {
    pub fn read_rs_terrain<R: ReadBytes>(data: &mut R, version: u32) -> Result<Self> {
        Self::read_terrain_header(data, version, false)
    }

    pub fn write_rs_terrain<W: WriteBytes>(&self, data: &mut W, version: u32) -> Result<()> {
        self.write_terrain_header(data, version, false)
    }

    pub(crate) fn read_terrain_header<R: ReadBytes>(data: &mut R, version: u32, with_shadow_indices: bool) -> Result<Self> {
        Ok(Self {
            name: read_padded_string(data, version, PADDED_SIZE_32)?,
            duplicate_name: read_padded_string(data, version, PADDED_SIZE_32)?,
            tile_dimension_x: data.read_u32()?,
            tile_dimension_y: data.read_u32()?,
            tile_pitch: data.read_u32()?,
            tile_step: data.read_u32()?,
            overlap_size: data.read_u32()?,
            shadow_indices: if with_shadow_indices { data.read_u32()? } else { 0 },
            ..Default::default()
        })
    }

    pub(crate) fn write_terrain_header<W: WriteBytes>(&self, data: &mut W, version: u32, with_shadow_indices: bool) -> Result<()> {
        write_padded_string(data, version, self.name(), PADDED_SIZE_32)?;
        write_padded_string(data, version, self.duplicate_name(), PADDED_SIZE_32)?;
        data.write_u32(self.tile_dimension_x)?;
        data.write_u32(self.tile_dimension_y)?;
        data.write_u32(self.tile_pitch)?;
        data.write_u32(self.tile_step)?;
        data.write_u32(self.overlap_size)?;
        if with_shadow_indices {
            data.write_u32(self.shadow_indices)?;
        }

        Ok(())
    }
}
