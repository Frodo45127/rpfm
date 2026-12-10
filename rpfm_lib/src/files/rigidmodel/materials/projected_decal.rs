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

/// Projected decal materials of version 6 RigidModels (the engine's `PROJECTED_DECAL_HEADER`, `_V2` and `_V3`): the decal's texture
/// path and its type, and since ProjectedDecalV2 the box the decal is projected in, its parallax scale and tiling, and in
/// ProjectedDecalV3 its angle.
impl Material {
    pub fn read_projected_decal<R: ReadBytes>(data: &mut R, version: u32, mtype: MaterialType) -> Result<Self> {
        let mut material = Self {
            name: read_padded_string(data, version, PADDED_SIZE_256)?,
            ..Default::default()
        };

        if mtype != MaterialType::ProjectedDecal {
            material.decal_center = Vector3::new(data.read_f32()?, data.read_f32()?, data.read_f32()?);
            material.decal_size = Vector3::new(data.read_f32()?, data.read_f32()?, data.read_f32()?);
        }

        material.decal_type = data.read_u32()?;

        if mtype != MaterialType::ProjectedDecal {
            material.parallax_scale = data.read_f32()?;
            material.tiled = data.read_f32()?;
        }

        if mtype == MaterialType::ProjectedDecalV3 {
            material.decal_angle = data.read_f32()?;
        }

        Ok(material)
    }

    pub fn write_projected_decal<W: WriteBytes>(&self, data: &mut W, version: u32, mtype: MaterialType) -> Result<()> {
        write_padded_string(data, version, self.name(), PADDED_SIZE_256)?;

        if mtype != MaterialType::ProjectedDecal {
            data.write_f32(self.decal_center.x)?;
            data.write_f32(self.decal_center.y)?;
            data.write_f32(self.decal_center.z)?;
            data.write_f32(self.decal_size.x)?;
            data.write_f32(self.decal_size.y)?;
            data.write_f32(self.decal_size.z)?;
        }

        data.write_u32(self.decal_type)?;

        if mtype != MaterialType::ProjectedDecal {
            data.write_f32(self.parallax_scale)?;
            data.write_f32(self.tiled)?;
        }

        if mtype == MaterialType::ProjectedDecalV3 {
            data.write_f32(self.decal_angle)?;
        }

        Ok(())
    }
}
