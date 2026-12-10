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

/// Collision shape materials (the engine's `RS_COLLISION_SHAPE_V5`): the default material, then the shape
/// (`COLLISION_SHAPE_HEADER_V5`: 0 sphere, 1 ellipse, 2 box, 3 cylinder) and a sphere's centre and radius. The engine reads the sphere
/// only for shape 0, the only one in Attila's files.
impl Material {
    pub fn read_collision_shape<R: ReadBytes>(data: &mut R, version: u32) -> Result<Self> {
        let mut material = Self::read_default(data, version)?;
        material.collision_shape = data.read_u32()?;
        material.sphere_center = Vector3::new(data.read_f32()?, data.read_f32()?, data.read_f32()?);
        material.sphere_radius = data.read_f32()?;

        Ok(material)
    }

    pub fn write_collision_shape<W: WriteBytes>(&self, data: &mut W, version: u32) -> Result<()> {
        self.write_default(data, version)?;
        data.write_u32(self.collision_shape)?;
        data.write_f32(self.sphere_center.x)?;
        data.write_f32(self.sphere_center.y)?;
        data.write_f32(self.sphere_center.z)?;
        data.write_f32(self.sphere_radius)?;

        Ok(())
    }
}
