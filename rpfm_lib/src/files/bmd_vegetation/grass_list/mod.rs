//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Grass placement list for BMD vegetation files.
//!
//! This module defines the grass placement data structure used in BMD vegetation files.
//! Grass data is stored as a compressed binary blob that defines grass coverage areas
//! and density across the battle map.
//!
//! # Structure
//!
//! - [`GrassList`]: Container for grass placement data
//!
//! # Supported Versions
//!
//! - **Version 1**: Total War: Attila
//! - **Version 2**: Total War: Warhammer II and Three Kingdoms (adds parameters to each type of grass)
//! - **Version 4**: Current format used in Total War: Warhammer III (only without grass)
//!
//! # Implementation Notes
//!
//! The grass placement data is stored as a raw byte array. The internal format
//! is not fully documented but represents compressed grass coverage information.
//!
//! # Examples
//!
//! ```rust,ignore
//! use rpfm_lib::files::bmd_vegetation::grass_list::*;
//!
//! // Decode a grass list from binary data
//! let grass_list = GrassList::decode(&mut data, &extra_data)?;
//!
//! // Access the raw grass data
//! println!("Grass data size: {} bytes", grass_list.grass_list().len());
//! ```

use getset::*;
use serde_derive::{Serialize, Deserialize};

use crate::binary::{ReadBytes, WriteBytes};
use crate::error::{Result, RLibError};
use crate::files::{Decodeable, EncodeableExtraData, Encodeable};

use super::DecodeableExtraData;

mod v1;
mod v2;
mod v4;

//---------------------------------------------------------------------------//
//                              Enum & Structs
//---------------------------------------------------------------------------//

/// Grass placement data for a battle map: groups of grass positions, by grass type.
///
/// Versions 1 and 2 are decoded. Version 4 is only read when empty.
///
/// # Fields
///
/// * `serialise_version` - File format version (1 in Attila, 2 in Warhammer II and Three Kingdoms, 4 in Warhammer III)
/// * `grass_list` - Grass positions, by grass type
#[derive(Default, PartialEq, Clone, Debug, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct GrassList {
    /// File format version number.
    serialise_version: u16,

    /// Grass positions, by grass type.
    grass_list: Vec<GrassItemVector>,
}

/// The positions of one type of grass.
#[derive(Default, PartialEq, Clone, Debug, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct GrassItemVector {
    /// Grass type, like `grass/0`. In version 2 of the list it's the path of its model.
    key: String,

    /// Version of the entry: 1. Only in version 2 of the list.
    entry_version: u16,

    /// `alpha_mul`, `alpha_add` and `far_addition` of the model, as `grass_generation_spec.xml` calls them. Only in version 2 of the list.
    params: [f32; 3],

    /// Positions of the grass of this type.
    value: Vec<GrassItem>,
}

/// The position of a grass patch. Stored as f16.
#[derive(Default, PartialEq, Clone, Debug, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct GrassItem {
    /// X coordinate.
    x: f32,

    /// Y coordinate (height).
    y: f32,

    /// Z coordinate.
    z: f32,
}

//---------------------------------------------------------------------------//
//                           Implementation of GrassList
//---------------------------------------------------------------------------//

impl Decodeable for GrassList {

    fn decode<R: ReadBytes>(data: &mut R, extra_data: &Option<DecodeableExtraData>) -> Result<Self> {
        let mut decoded = Self::default();
        decoded.serialise_version = data.read_u16()?;

        match decoded.serialise_version {
            1 => decoded.read_v1(data, extra_data)?,
            2 => decoded.read_v2(data, extra_data)?,
            4 => decoded.read_v4(data, extra_data)?,
            _ => return Err(RLibError::DecodingFastBinUnsupportedVersion(String::from("GrassList"), decoded.serialise_version)),
        }

        Ok(decoded)
    }
}

impl Encodeable for GrassList {

    fn encode<W: WriteBytes>(&mut self, buffer: &mut W, extra_data: &Option<EncodeableExtraData>) -> Result<()> {
        buffer.write_u16(self.serialise_version)?;

        match self.serialise_version {
            1 => self.write_v1(buffer, extra_data)?,
            2 => self.write_v2(buffer, extra_data)?,
            4 => self.write_v4(buffer, extra_data)?,
            _ => return Err(RLibError::EncodingFastBinUnsupportedVersion(String::from("GrassList"), self.serialise_version)),
        }

        Ok(())
    }
}
