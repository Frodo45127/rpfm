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

/// Non-renderable materials (the engine's `RS_NO_RENDER`, its `RIGID_NO_RENDER_MESH`): a name of 32 characters and a transform, in
/// `matrix1`. Ships use them for the points their flags hang from (`naval_faction_flag_01_lod1`). Their vertices store no data.
impl Material {
    pub fn read_non_renderable<R: ReadBytes>(data: &mut R, version: u32) -> Result<Self> {
        let utf16 = version <= 5;
        let size = if utf16 { PADDED_SIZE_32 * 2 } else { PADDED_SIZE_32 };
        let (name, name_padding) = read_string_0padded_with_tail(data, size, utf16)?;
        let matrix1 = Matrix3x4::new(
            data.read_f32()?, data.read_f32()?, data.read_f32()?, data.read_f32()?,
            data.read_f32()?, data.read_f32()?, data.read_f32()?, data.read_f32()?,
            data.read_f32()?, data.read_f32()?, data.read_f32()?, data.read_f32()?
        );

        Ok(Self {
            name,
            name_padding,
            matrix1,
            ..Default::default()
        })
    }

    pub fn write_non_renderable<W: WriteBytes>(&self, data: &mut W, version: u32) -> Result<()> {
        let utf16 = version <= 5;
        let size = if utf16 { PADDED_SIZE_32 * 2 } else { PADDED_SIZE_32 };
        write_string_0padded_with_tail(data, &self.name, &self.name_padding, size, utf16)?;
        let m = &self.matrix1;
        for value in [m.m11, m.m12, m.m13, m.m14, m.m21, m.m22, m.m23, m.m24, m.m31, m.m32, m.m33, m.m34] {
            data.write_f32(value)?;
        }

        Ok(())
    }
}
