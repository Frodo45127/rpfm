//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! The effect bundles factions start with (`start_pos_faction_effect_bundles`).
//!
//! No campaign of the games has any, so their layouts don't have the record of a bundle: its shape comes from a
//! startpos the game built with one.

use rpfm_lib::error::Result;
use rpfm_lib::files::esf::{NodeType, RecordNode, RecordNodeFlags};

use crate::layout::{child_path, StartposLayout};
use crate::tables::StartposTables;
use crate::world::FactionEntry;
use crate::writer::u32_node;

#[cfg(test)] #[path = "effect_bundles_test.rs"] mod effect_bundles_test;

/// Record of an effect bundle, and its version.
const BUNDLE_RECORD: (&str, u8) = ("CAMPAIGN_EFFECT_BUNDLE", 4);

/// Record of the effects a bundle has besides the ones of its tables.
const ADDITIONAL_EFFECTS_RECORD: &str = "ADDITIONAL_EFFECTS";

/// Returns the effect bundles a faction starts with, and the turns each one lasts, in table order. The game drops the
/// ones `effect_bundles` lacks.
///
/// # Errors
///
/// Returns an error if a column is missing.
pub(crate) fn faction_effect_bundles(tables: &StartposTables, faction: &FactionEntry) -> Result<Vec<(String, u32)>> {

    // Rome 2 and Thrones have no such table.
    let (Ok(rows), Ok(known)) = (tables.table("start_pos_faction_effect_bundles"), tables.table("effect_bundles")) else { return Ok(vec![]) };
    let mut bundles = vec![];
    for row in rows.rows() {
        let bundle = row.str("effect_bundle")?;
        if row.str("start_pos_faction")? == *faction.id() && known.rows().any(|row| row.str("key").is_ok_and(|key| key == bundle)) {
            bundles.push((bundle.into_owned(), u32::try_from(row.int("duration")?).unwrap_or_default()));
        }
    }
    Ok(bundles)
}

/// Writes the effect bundles of an object (`CAMPAIGN_EFFECT_BUNDLES`).
///
/// # Arguments
///
/// * `layout` - Layouts of the startpos.
/// * `parent` - Path of the object's record.
/// * `bundles` - Keys and durations of the bundles.
///
/// # Errors
///
/// Returns an error if the layout lacks the records.
pub(super) fn write_effect_bundles(layout: &StartposLayout, parent: &str, bundles: &[(String, u32)]) -> Result<RecordNode> {
    let path = child_path(parent, "CAMPAIGN_EFFECT_BUNDLES");
    let mut block = layout.builder(&child_path(&path, "EFFECT_BUNDLE_BLOCK"))?;
    for (bundle, duration) in bundles {
        let effects = record(ADDITIONAL_EFFECTS_RECORD, 0, RecordNodeFlags::HAS_NESTED_BLOCKS, vec![]);
        let children = vec![NodeType::Ascii(bundle.to_owned()), u32_node(*duration), effects];
        block.push_children(vec![record(BUNDLE_RECORD.0, BUNDLE_RECORD.1, RecordNodeFlags::empty(), vec![children])]);
    }

    let mut bundles = layout.builder(&path)?;
    bundles.group()?.set_record("EFFECT_BUNDLE_BLOCK", Some(block.build()?))?;
    bundles.build()
}

/// Returns the keys and durations of the bundles of an `EFFECT_BUNDLE_BLOCK`.
pub(crate) fn extract_effect_bundles(block: &RecordNode) -> Vec<(String, u32)> {
    block.children().iter().flatten()
        .filter_map(|node| match node {
            NodeType::Record(bundle) => match bundle.children().first()?.as_slice() {
                [NodeType::Ascii(key), NodeType::U32(duration), ..] => Some((key.to_owned(), *duration.value())),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Builds a record.
fn record(name: &str, version: u8, flags: RecordNodeFlags, groups: Vec<Vec<NodeType>>) -> NodeType {
    let mut record = RecordNode::default();
    record.set_name(name.to_owned());
    record.set_version(version);
    record.set_record_flags(flags | RecordNodeFlags::IS_RECORD_NODE);
    record.set_children(groups);
    NodeType::Record(Box::new(record))
}
