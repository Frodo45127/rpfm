//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use crate::binary::{ReadBytes, WriteBytes};

use super::*;
use super::v1::{RECORD_VERSION, read_record_version};

/// Version of the variations of version 3.
const VARIATION_VERSION: u16 = 4;

//---------------------------------------------------------------------------//
//                    Implementation of AssetVariationDb
//---------------------------------------------------------------------------//

impl AssetVariationDb {

    pub(crate) fn read_v3<R: ReadBytes>(&mut self, data: &mut R, _extra_data: &Option<DecodeableExtraData>) -> Result<()> {
        self.meta_data_checksum = data.read_i32()?;
        self.read_categories(data)?;

        for _ in 0..data.read_u32()? {
            read_record_version(data, "VariationKey", RECORD_VERSION)?;
            let namespace = data.read_sized_string_u8()?;
            let key = data.read_sized_string_u8()?;
            read_record_version(data, "VariationEntry", RECORD_VERSION)?;

            let mut variations = vec![];
            for _ in 0..data.read_u32()? {
                read_record_version(data, "Variation", VARIATION_VERSION)?;
                variations.push(Variation {
                    filename: data.read_sized_string_u8()?,
                    flags: data.read_u64()?,
                    display_name: data.read_sized_string_u8()?,
                    display_colour: [data.read_u8()?, data.read_u8()?, data.read_u8()?],
                });
            }

            self.entries.push(VariationEntry { namespace, key, variations });
        }

        Ok(())
    }

    pub(crate) fn write_v3<W: WriteBytes>(&mut self, buffer: &mut W, _extra_data: &Option<EncodeableExtraData>) -> Result<()> {
        buffer.write_i32(self.meta_data_checksum)?;
        self.write_categories(buffer)?;

        buffer.write_u32(self.entries.len() as u32)?;
        for entry in &self.entries {
            buffer.write_u16(RECORD_VERSION)?;
            buffer.write_sized_string_u8(&entry.namespace)?;
            buffer.write_sized_string_u8(&entry.key)?;
            buffer.write_u16(RECORD_VERSION)?;
            buffer.write_u32(entry.variations.len() as u32)?;
            for variation in &entry.variations {
                buffer.write_u16(VARIATION_VERSION)?;
                buffer.write_sized_string_u8(&variation.filename)?;
                buffer.write_u64(variation.flags)?;
                buffer.write_sized_string_u8(&variation.display_name)?;
                buffer.write_all(&variation.display_colour)?;
            }
        }

        Ok(())
    }
}
