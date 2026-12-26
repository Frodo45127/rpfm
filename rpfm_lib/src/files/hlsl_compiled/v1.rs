//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use crate::binary::ReadBytes;
use crate::error::Result;

use super::*;

//---------------------------------------------------------------------------//
//                     Implementation of HlslCompiled
//---------------------------------------------------------------------------//

impl HlslCompiled {

    pub(crate) fn read_v1<R: ReadBytes>(&mut self, data: &mut R, _extra_data: &Option<DecodeableExtraData>) -> Result<()> {
        self.api = data.read_sized_string_u8()?;
        self.source = data.read_sized_string_u8()?;
        self.shader_name = data.read_sized_string_u8()?;
        self.shader_type = data.read_sized_string_u8()?;
        self.model_long = data.read_sized_string_u8()?;
        self.flags = data.read_sized_string_u8()?;
        self.uuid = data.read_sized_string_u8()?;

        for _ in 0..data.read_u32()? {
            let name = data.read_sized_string_u8()?;
            let value = data.read_sized_string_u8()?;
            self.defines.push(HlslDefine { name, value });
        }

        for _ in 0..data.read_u32()? {
            let size = data.read_u32()?;
            self.shaders.push(data.read_slice(size as usize, false)?);
        }

        Ok(())
    }

    pub(crate) fn write_v1<W: WriteBytes>(&mut self, buffer: &mut W, _extra_data: &Option<EncodeableExtraData>) -> Result<()> {
        buffer.write_sized_string_u8(&self.api)?;
        buffer.write_sized_string_u8(&self.source)?;
        buffer.write_sized_string_u8(&self.shader_name)?;
        buffer.write_sized_string_u8(&self.shader_type)?;
        buffer.write_sized_string_u8(&self.model_long)?;
        buffer.write_sized_string_u8(&self.flags)?;
        buffer.write_sized_string_u8(&self.uuid)?;

        buffer.write_u32(self.defines.len() as u32)?;
        for define in &self.defines {
            buffer.write_sized_string_u8(&define.name)?;
            buffer.write_sized_string_u8(&define.value)?;
        }

        buffer.write_u32(self.shaders.len() as u32)?;
        for shader in &self.shaders {
            buffer.write_u32(shader.len() as u32)?;
            buffer.write_all(shader)?;
        }

        Ok(())
    }
}
