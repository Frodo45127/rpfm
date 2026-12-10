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

/// ProjectedDecalV4 up to version 6, where this id is a terrain block of the tiles' meshes (the engine's `RS_TERRAIN_V4`): the terrain
/// header with the shadow index count, as BOB writes it (see `rs_terrain.rs`).
impl Material {
    pub fn read_projected_decal_v4<R: ReadBytes>(data: &mut R, version: u32) -> Result<Self> {
        Self::read_terrain_header(data, version, true)
    }

    pub fn write_projected_decal_v4<W: WriteBytes>(&self, data: &mut W, version: u32) -> Result<()> {
        self.write_terrain_header(data, version, true)
    }
}
