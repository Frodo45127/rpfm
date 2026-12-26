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

/// Version of every record of the database, except the variations of version 3.
pub(crate) const RECORD_VERSION: u16 = 1;

//---------------------------------------------------------------------------//
//                    Implementation of AssetVariationDb
//---------------------------------------------------------------------------//

impl AssetVariationDb {

    pub(crate) fn read_v1<R: ReadBytes>(&mut self, data: &mut R, _extra_data: &Option<DecodeableExtraData>) -> Result<()> {
        self.read_categories(data)?;

        for _ in 0..data.read_u32()? {
            let key = data.read_sized_string_u8()?;
            read_record_version(data, "VariationEntry", RECORD_VERSION)?;

            let mut variations = vec![];
            for _ in 0..data.read_u32()? {
                read_record_version(data, "Variation", RECORD_VERSION)?;
                variations.push(Variation {
                    filename: data.read_sized_string_u8()?,
                    flags: data.read_u32()?.into(),
                    ..Default::default()
                });
            }

            self.entries.push(VariationEntry { key, variations, ..Default::default() });
        }

        Ok(())
    }

    pub(crate) fn write_v1<W: WriteBytes>(&mut self, buffer: &mut W, _extra_data: &Option<EncodeableExtraData>) -> Result<()> {
        self.write_categories(buffer)?;

        buffer.write_u32(self.entries.len() as u32)?;
        for entry in &self.entries {
            buffer.write_sized_string_u8(&entry.key)?;
            buffer.write_u16(RECORD_VERSION)?;
            buffer.write_u32(entry.variations.len() as u32)?;
            for variation in &entry.variations {
                let flags = u32::try_from(variation.flags)
                    .map_err(|_| RLibError::EncodingAssetVariationDbFlags(variation.filename.to_owned()))?;

                buffer.write_u16(RECORD_VERSION)?;
                buffer.write_sized_string_u8(&variation.filename)?;
                buffer.write_u32(flags)?;
            }
        }

        Ok(())
    }

    /// Reads the categories. The same in versions 1 and 3.
    pub(crate) fn read_categories<R: ReadBytes>(&mut self, data: &mut R) -> Result<()> {
        for _ in 0..data.read_u32()? {
            read_record_version(data, "VariationCategory", RECORD_VERSION)?;

            let name = data.read_sized_string_u8()?;
            let value_count = data.read_u32()?;
            let values = (0..value_count).map(|_| data.read_sized_string_u8()).collect::<Result<_>>()?;
            self.categories.push(VariationCategory { name, values });
        }

        Ok(())
    }

    /// Writes the categories. The same in versions 1 and 3.
    pub(crate) fn write_categories<W: WriteBytes>(&self, buffer: &mut W) -> Result<()> {
        buffer.write_u32(self.categories.len() as u32)?;
        for category in &self.categories {
            buffer.write_u16(RECORD_VERSION)?;
            buffer.write_sized_string_u8(&category.name)?;
            buffer.write_u32(category.values.len() as u32)?;
            for value in &category.values {
                buffer.write_sized_string_u8(value)?;
            }
        }

        Ok(())
    }
}

/// Reads the version of a record, failing if it's not the expected one.
pub(crate) fn read_record_version<R: ReadBytes>(data: &mut R, record: &str, expected: u16) -> Result<()> {
    let version = data.read_u16()?;
    if version != expected {
        return Err(RLibError::DecodingFastBinUnsupportedVersion(record.to_owned(), version));
    }

    Ok(())
}
