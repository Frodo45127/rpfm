//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use std::iter::once;

use crate::binary::ReadBytes;
use crate::error::Result;
use crate::utils::check_size_mismatch;

use super::*;
use super::v4::{is_dxbc, read_size};

//---------------------------------------------------------------------------//
//                           Implementation of Fxc
//---------------------------------------------------------------------------//

impl Fxc {

    pub(crate) fn read_v5<R: ReadBytes>(&mut self, data: &mut R, _extra_data: &Option<DecodeableExtraData>) -> Result<()> {
        self.read_header(data)?;

        let shader_count = data.read_u32()?;
        if shader_count == 0 {
            return Err(RLibError::DecodingFxcInvalidShader);
        }

        self.shader = read_shader(data)?;
        for _ in 1..shader_count {
            self.extra_shaders.push(read_shader(data)?);
        }

        check_size_mismatch(data.stream_position()? as usize, data.len()? as usize)
    }

    pub(crate) fn write_v5<W: WriteBytes>(&mut self, buffer: &mut W, _extra_data: &Option<EncodeableExtraData>) -> Result<()> {
        self.write_header(buffer)?;

        buffer.write_u32(self.extra_shaders.len() as u32 + 1)?;
        for shader in once(&self.shader).chain(&self.extra_shaders) {
            buffer.write_u32(shader.len() as u32)?;
            buffer.write_all(shader)?;
        }

        Ok(())
    }
}

/// Reads a DXBC blob stored as a u32 size and that many bytes.
fn read_shader<R: ReadBytes>(data: &mut R) -> Result<Vec<u8>> {
    let size = read_size(data)?;
    let shader = data.read_slice(size, false)?;
    if !is_dxbc(&shader) {
        return Err(RLibError::DecodingFxcInvalidShader);
    }

    Ok(shader)
}
