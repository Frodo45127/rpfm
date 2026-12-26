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
//                           Implementation of TreeList
//---------------------------------------------------------------------------//

/// Versions 2 and 3, as Three Kingdoms and the Warhammer games have them: the scale is a f32, and version 3 has the rotation.
impl TreeList {

    pub(crate) fn read_v2_to_v3_3k<R: ReadBytes>(&mut self, data: &mut R, _extra_data: &Option<DecodeableExtraData>) -> Result<()> {
        for _ in 0..data.read_u32()? {
            let mut vector = BattleTreeItemVector {
                key: data.read_sized_string_u8()?,
                ..Default::default()
            };

            for _ in 0..data.read_u32()? {
                let mut item = BattleTreeItem {
                    x: data.read_f32()?,
                    y: data.read_f32()?,
                    z: data.read_f32()?,
                    scale: data.read_f32()?,
                    ..Default::default()
                };

                if self.serialise_version == 3 {
                    item.rotation = data.read_u8()?;
                }

                item.flags = data.read_u8()?;
                vector.value.push(item);
            }

            self.tree_list.push(vector);
        }

        Ok(())
    }

    pub(crate) fn write_v2_to_v3_3k<W: WriteBytes>(&mut self, buffer: &mut W, _extra_data: &Option<EncodeableExtraData>) -> Result<()> {
        buffer.write_u32(self.tree_list.len() as u32)?;

        for vector in &self.tree_list {
            buffer.write_sized_string_u8(&vector.key)?;
            buffer.write_u32(vector.value.len() as u32)?;
            for item in &vector.value {
                buffer.write_f32(item.x)?;
                buffer.write_f32(item.y)?;
                buffer.write_f32(item.z)?;
                buffer.write_f32(item.scale)?;

                if self.serialise_version == 3 {
                    buffer.write_u8(item.rotation)?;
                }

                buffer.write_u8(item.flags)?;
            }
        }

        Ok(())
    }
}
