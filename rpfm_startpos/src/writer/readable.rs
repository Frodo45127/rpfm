//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Check of what the game needs to go through a startpos.
//!
//! A read that fails in the game marks every record around it as failed. Everything after it is read as garbage, so
//! the game crashes far from the cause. No startpos of Attila or Thrones of Britannia breaks these
//! rules (other games: not checked).

use rpfm_lib::error::{RLibError, Result};
use rpfm_lib::files::esf::{NodeType, RecordNode, RecordNodeFlags, ESF};

use crate::esf_nav::as_record;

#[cfg(test)] #[path = "readable_test.rs"] mod readable_test;

/// Record of a localisation key.
const LOCALISATION_RECORD: &str = "CAMPAIGN_LOCALISATION";

/// Checks that the game can go through a startpos: no array has an item without children, and the localisation
/// records with an empty key, and only those, have a literal text after it.
///
/// # Errors
///
/// Returns an error with the path of the first record that breaks a rule.
pub fn check_readable(startpos: &ESF) -> Result<()> {
    as_record(startpos.root_node()).map_or(Ok(()), |root| check_record(root, ""))
}

/// Checks a record and the ones in it. See [`check_readable`].
fn check_record(record: &RecordNode, parent: &str) -> Result<()> {
    let path = format!("{parent}/{}", record.name());
    if record.record_flags().contains(RecordNodeFlags::HAS_NESTED_BLOCKS) && record.children().iter().any(Vec::is_empty) {
        return Err(RLibError::StartposLayoutError(format!("{path} has an item without children")));
    }
    if let (LOCALISATION_RECORD, Some([NodeType::Ascii(key), text @ ..])) = (record.name().as_str(), record.children().first().map(Vec::as_slice)) {
        if key.is_empty() == text.is_empty() {
            return Err(RLibError::StartposLayoutError(format!("{path} must have a text if its key is empty, and only then (its key is \"{key}\")")));
        }
    }
    record.children().iter().flatten().filter_map(as_record).try_for_each(|child| check_record(child, &path))
}
