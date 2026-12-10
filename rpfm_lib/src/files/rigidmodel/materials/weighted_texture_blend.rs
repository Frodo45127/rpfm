//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use crate::files::rigidmodel::PADDED_SIZE_64;

use super::*;

//---------------------------------------------------------------------------//
//                            Implementation
//---------------------------------------------------------------------------//

/// WeightedTextureBlend. Up to version 6 this id is a terrain block of the tiles' meshes (the engine's `RS_TERRAIN_V3`), read with the
/// terrain header and its shadow index count (see `rs_terrain.rs`). From version 7 (Warhammer) it's a weighted texture blend, whose
/// header (a 64-character name and six values) isn't known: the values are kept in `uk_1` to `uk_6`.
impl Material {
    pub fn read_weighted_texture_blend<R: ReadBytes>(data: &mut R, version: u32) -> Result<Self> {
        if version <= 6 {
            return Self::read_terrain_header(data, version, true);
        }

        Ok(Self {
            name: read_padded_string(data, version, PADDED_SIZE_64)?,
            uk_1: data.read_u32()?,
            uk_2: data.read_u32()?,
            uk_3: data.read_u32()?,
            uk_4: data.read_u32()?,
            uk_5: data.read_u32()?,
            uk_6: data.read_u32()?,
            ..Default::default()
        })
    }
    pub fn write_weighted_texture_blend<W: WriteBytes>(&self, data: &mut W, version: u32) -> Result<()> {
        if version <= 6 {
            return self.write_terrain_header(data, version, true);
        }

        write_padded_string(data, version, self.name(), PADDED_SIZE_64)?;
        data.write_u32(*self.uk_1())?;
        data.write_u32(*self.uk_2())?;
        data.write_u32(*self.uk_3())?;
        data.write_u32(*self.uk_4())?;
        data.write_u32(*self.uk_5())?;
        data.write_u32(*self.uk_6())?;

        Ok(())
    }
}
