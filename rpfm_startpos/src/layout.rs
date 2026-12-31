//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Layouts of the records of a startpos, used to write new ones.
//!
//! A startpos is a tree of records with dozens of fields each, most of them constant. Instead of building each record
//! by hand, the writer starts from a layout extracted from game-built startposes: for every record path, its version,
//! its child slots in order (leaves with their most common value, child records always present or optional) and
//! whether its children are an array of groups. Generators then only set the fields that change.
//!
//! Each campaign has its own layout, and the game has one merged from all its campaigns, so records any of them uses
//! are known to all (and to new campaigns, see [`StartposLayout::with_fallback`]). Layout files live in the
//! [`STARTPOS_LAYOUT_FOLDER`] folder of RPFM's config folder (see [`layout_file_name`]).
//!
//! # Field names
//!
//! Leaves are named after the previous child record that's always present and their position after it, skipping
//! records: `MORGUE+3` is the third leaf after the `MORGUE` record. Leaves before any record use `^` (`^+1`). Optional
//! records don't move the names and optional leaves count even when missing, so names are stable across instances. A record repeated in the same group gets its
//! occurrence appended from the second one on (`FACTION_FLAG_AND_COLOURS@2`).
//!
//! Builders skip the fields and child records a game's layout doesn't have, so writers can set every game's fields.
//!
//! # Paths
//!
//! A record's path is the names of the records leading to it from the root, separated by `/`
//! (`CAMPAIGN_STARTPOS/CAMPAIGN_ENV/CAMPAIGN_MODEL/WORLD/FACTION_ARRAY/FACTION`). Repeated records share the layout of
//! their path, whatever their occurrence (see [`child_path`]).
//!
//! # Lists
//!
//! The items of a counted list in the middle of a record (in Thrones of Britannia, the skills of a character, see
//! [`list_items`], and the ids at the end of a faction) have no slots: they don't move the names of the fields after
//! them, and a builder takes any number.
//!
//! Some records store variable-length lists in a single group (the family tree, the AI pathfinding and influence maps).
//! Records with more than [`MAX_LAYOUT_SLOTS`] slots are free-form: their layout has no slots and generators push
//! their children directly. Their child records still have layouts.
//!
//! # Variants
//!
//! The AI pools ([`VARIANT_ARRAYS`]) hold objects of many types in one array, each group starting with its type code.
//! Each type also gets its own layout, at [`variant_path`], so its groups start from that type's defaults.
//!
//! # Defaults
//!
//! A leaf's default is its most common value. Arrays longer than a few dozen elements are generated data (vision bits,
//! pathfinding and AI maps), not constants, so their default is an empty array of the same type.

use serde_derive::{Deserialize, Serialize};

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::mem::{discriminant, Discriminant};
use std::ops::{Range, RangeInclusive};
use std::path::Path;

use rpfm_lib::error::{RLibError, Result};
use rpfm_lib::files::esf::{ESF, NodeType, RecordNode, RecordNodeFlags, U32Node};

#[cfg(test)] #[path = "layout_test.rs"] mod layout_test;

/// Folder, inside RPFM's config folder, where the startpos layout files live.
pub const STARTPOS_LAYOUT_FOLDER: &str = "startpos_layout";

/// Name used for the leaves before the first record of a group.
const START_ANCHOR: &str = "^";

/// Most slots a record layout can have. Records with more are lists, kept free-form.
pub const MAX_LAYOUT_SLOTS: usize = 256;

/// Largest subsequence table (cells) used to align two leaf runs. Bigger runs are aligned in a single pass.
const MAX_ALIGNMENT_CELLS: usize = 1 << 20;

/// Most leaves a child record can have to keep a default per slot (see [`Slot::Record`]).
const MAX_SLOT_DEFAULT_LEAVES: usize = 16;

/// Longest array kept as a default value. Longer ones become empty arrays.
const MAX_DEFAULT_ARRAY_LEN: usize = 64;

/// Names of the arrays whose groups start with a type code, which get a layout per type (see [`variant_path`]).
pub const VARIANT_ARRAYS: [&str; 3] = ["CAI_BDI_POOL_BELIEFS", "CAI_BDI_POOL_DESIRES", "CAI_BDI_POOL_INTENTIONS"];

/// Version of the layout files. Files of another one are extracted again.
const LAYOUT_VERSION: u32 = 3;

/// Record with a counted list in the middle: the skills a character starts with. The game writes and reads as many as
/// their count says (Thrones' `empire.retail.dll`, `0x10789cef` and `0x107785a2`).
const LIST_RECORD: &str = "CHARACTER_DETAILS";

/// Child record of the [`LIST_RECORD`] the list is found by, the leaves from it to the count, and the count's name.
const LIST_ANCHOR: &str = "GENERAL_BODYGUARD_DETAILS";
const LIST_COUNT_OFFSET: usize = 11;
const LIST_COUNT_FIELD: &str = "GENERAL_BODYGUARD_DETAILS+11";

/// Leaves of each item of the list: a skill and its level.
const LIST_ITEM_LEAVES: usize = 2;

/// Record ending with counted lists of ids, from Thrones on.
const ID_LISTS_RECORD: &str = "FACTION";

/// Child record the id lists are found by (its last one of that name), the leaves from it to the first count, and the
/// leaves after the last list.
const ID_LISTS_ANCHOR: &str = "CAMPAIGN_LOCALISATION";
const ID_LISTS_COUNT_OFFSET: usize = 5;
const ID_LISTS_END_LEAVES: usize = 1;

/// Names of the counts of the id lists of a faction, in order.
pub(crate) const ID_LIST_COUNT_FIELDS: [&str; 2] = ["CAMPAIGN_LOCALISATION@4+5", "CAMPAIGN_LOCALISATION@4+6"];

/// Largest unsigned value with a compact ESF encoding (24 bits).
pub(crate) const MAX_COMPACT_U32: u32 = 0xFF_FFFF;

/// Signed values with a compact ESF encoding (24 bits).
pub(crate) const COMPACT_I32: RangeInclusive<i32> = -0x80_0000..=0x7F_FFFF;

//---------------------------------------------------------------------------//
//                              Types
//---------------------------------------------------------------------------//

/// Layouts of every record path of a startpos.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct StartposLayout {

    /// [`LAYOUT_VERSION`] it was extracted with.
    version: u32,

    /// Layouts, by record path.
    records: BTreeMap<String, RecordLayout>,
}

/// Layout of the records at a path.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RecordLayout {

    /// Record name.
    name: String,

    /// Record version.
    version: u8,

    /// Encoding flags (`RecordNodeFlags` bits).
    flags: u8,

    /// The record's children are an array: any number of groups, each with these slots.
    array: bool,

    /// The record is a list: its groups take any children, pushed by the generators.
    #[serde(default)]
    free_form: bool,

    /// Child slots of each group, in order.
    slots: Vec<Slot>,
}

/// A child slot of a record group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Slot {

    /// A leaf value.
    Leaf {

        /// Field name (see the module docs).
        name: String,

        /// Most common value, with its encoding.
        default: NodeType,

        /// The leaf isn't in every instance.
        #[serde(default)]
        optional: bool,

        /// The optional leaf is missing in most instances, so it starts out of a built record until it's set.
        #[serde(default)]
        absent_by_default: bool,
    },

    /// A child record.
    Record {

        /// Key of the child in the path (record name plus occurrence suffix).
        key: String,

        /// The record isn't in every instance.
        optional: bool,

        /// Most common content of the record in this slot, for small records whose content depends on the slot
        /// (like repeated records numbered by position). `None` uses the default record of the child's path.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<RecordNode>,
    },
}

/// Builds a record from its layout: every slot starts with its default, and generators replace what they need.
#[derive(Debug, Clone)]
pub struct RecordBuilder<'a> {
    layout: &'a StartposLayout,
    path: String,
    record: &'a RecordLayout,
    groups: Vec<GroupBuilder<'a>>,
}

/// A group of a record being built.
#[derive(Debug, Clone)]
pub struct GroupBuilder<'a> {
    path: String,
    record: &'a RecordLayout,
    values: Vec<Option<NodeType>>,

    /// Leaves of the items of the record's counted lists, by the name of their count.
    lists: Vec<(&'static str, Vec<NodeType>)>,
}

/// A group of an existing record, read through the layout of its path: its children by slot id (leaf name or child
/// record key).
#[derive(Debug, Clone, Default)]
pub struct GroupView<'a> {
    fields: HashMap<&'a str, &'a NodeType>,
}

/// A child slot seen while extracting, with what's known so far about it.
#[derive(Debug, Clone)]
enum SlotStats {
    Leaf { kind: Discriminant<NodeType>, values: HashMap<String, (usize, NodeType)> },
    Record { key: String, seen: usize, contents: Option<HashMap<String, (usize, RecordNode)>> },
}

/// What's known so far about the records of a path.
#[derive(Debug, Clone, Default)]
struct PathStats {
    name: String,
    versions: HashMap<u8, usize>,
    flags: HashMap<u8, usize>,
    array: bool,
    free_form: bool,
    groups: usize,
    slots: Vec<SlotStats>,
}

//---------------------------------------------------------------------------//
//                              Implementations
//---------------------------------------------------------------------------//

impl StartposLayout {

    /// Extracts the layouts of every record of a startpos.
    ///
    /// # Arguments
    ///
    /// * `startpos` - A game-built startpos.
    ///
    /// # Errors
    ///
    /// Returns an error if the root isn't a record.
    pub fn from_esf(startpos: &ESF) -> Result<Self> {
        let mut stats = HashMap::new();
        collect_startpos(startpos, &mut stats)?;
        Self::from_stats(stats)
    }

    /// Extracts the layouts of every record of several startposes, as if their records were in a single one: defaults
    /// are the most common values across all of them. Startposes are taken one at a time, so only one needs to be in
    /// memory.
    ///
    /// # Arguments
    ///
    /// * `startposes` - Game-built startposes of the same game, or the errors getting them.
    ///
    /// # Errors
    ///
    /// Returns the first error getting a startpos, or an error if a root isn't a record.
    pub fn from_esfs(startposes: impl IntoIterator<Item = Result<ESF>>) -> Result<Self> {
        let mut stats = HashMap::new();
        for startpos in startposes {
            collect_startpos(&startpos?, &mut stats)?;
        }
        Self::from_stats(stats)
    }

    /// Adds what this layout lacks from another one, like records a campaign never uses from a layout merged from all
    /// the game's campaigns:
    ///
    /// - Paths it doesn't have, and paths it has only seen empty (arrays without items).
    /// - Slots its records lack, after the slot they follow in the other layout. They're optional and start out of
    ///   built records, so records only have them when a generator sets them.
    ///
    /// - The records that are lists there, but always had the same children here.
    ///
    /// Everything else this layout has keeps its own layout and defaults.
    pub fn with_fallback(mut self, fallback: &StartposLayout) -> Self {
        for (path, record) in &fallback.records {
            match self.records.get_mut(path) {
                Some(own) if own.slots.is_empty() || (record.free_form && !own.free_form) => *own = record.clone(),
                Some(own) => add_missing_slots(&mut own.slots, &record.slots),
                None => {
                    self.records.insert(path.to_owned(), record.clone());
                },
            }
        }
        self
    }

    /// Builds the layouts from the stats of the records of some startposes.
    fn from_stats(stats: HashMap<String, PathStats>) -> Result<Self> {
        let records = stats.into_iter().map(|(path, stats)| (path, stats.into_layout())).collect();
        let mut layout = Self { version: LAYOUT_VERSION, records };
        layout.drop_redundant_slot_defaults()?;
        Ok(layout)
    }

    /// Removes the slot defaults of child records that match the default record of the child's path.
    fn drop_redundant_slot_defaults(&mut self) -> Result<()> {
        let mut redundant = vec![];
        for (path, record) in &self.records {
            for (index, slot) in record.slots.iter().enumerate() {
                if let Slot::Record { key, default: Some(default), .. } = slot {
                    if *default == self.default_record(&child_path(path, key))? {
                        redundant.push((path.to_owned(), index));
                    }
                }
            }
        }

        for (path, index) in redundant {
            if let Some(Slot::Record { default, .. }) = self.records.get_mut(&path).and_then(|record| record.slots.get_mut(index)) {
                *default = None;
            }
        }
        Ok(())
    }

    /// Loads a layout file.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be read, isn't a valid layout, or is of another version.
    pub fn load(path: &Path) -> Result<Self> {
        let file = BufReader::new(File::open(path)?);
        let layout: Self = ron::de::from_reader(file).map_err(|error| RLibError::StartposLayoutError(format!("invalid startpos layout: {error}")))?;
        match layout.version == LAYOUT_VERSION {
            true => Ok(layout),
            false => Err(RLibError::StartposLayoutError(format!("the startpos layout is of version {}, not {LAYOUT_VERSION}", layout.version))),
        }
    }

    /// Saves the layout to a file.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be written.
    pub fn save(&self, path: &Path) -> Result<()> {
        let mut file = BufWriter::new(File::create(path)?);
        let config = ron::ser::PrettyConfig::default();
        let text = ron::ser::to_string_pretty(self, config).map_err(|error| RLibError::StartposLayoutError(format!("can't serialize the startpos layout: {error}")))?;
        file.write_all(text.as_bytes())?;
        Ok(())
    }

    /// Returns the layout of a record path.
    pub fn record(&self, path: &str) -> Option<&RecordLayout> {
        self.records.get(path)
    }

    /// Starts building a record from its layout.
    ///
    /// # Arguments
    ///
    /// * `path` - Path of the record.
    ///
    /// # Returns
    ///
    /// A builder with every slot at its default: one group for normal records, none for arrays. Paths the layout
    /// doesn't have build an empty record.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout lacks one of the record's always present child records.
    pub fn builder(&self, path: &str) -> Result<RecordBuilder<'_>> {

        // A record the game doesn't have builds empty: no slot of its layout can take it.
        static ABSENT: std::sync::OnceLock<RecordLayout> = std::sync::OnceLock::new();
        let record = self.records.get(path).unwrap_or_else(|| ABSENT.get_or_init(RecordLayout::default));
        let mut builder = RecordBuilder { layout: self, path: path.to_owned(), record, groups: vec![] };
        if !record.array {
            builder.push_group()?;
        }
        Ok(builder)
    }

    /// Builds a record with every slot at its default.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout lacks the path or one of its child records.
    pub fn default_record(&self, path: &str) -> Result<RecordNode> {
        self.builder(path)?.build()
    }

    /// Reads the groups of a record through the layout of its path.
    ///
    /// # Arguments
    ///
    /// * `path` - Path of the record.
    /// * `record` - The record to read.
    ///
    /// # Errors
    ///
    /// Returns an error if the path has no layout, its layout is free-form, or a group doesn't fit it.
    pub fn read<'a>(&'a self, path: &str, record: &'a RecordNode) -> Result<Vec<GroupView<'a>>> {
        let layout = self.record(path).ok_or_else(|| missing(path))?;
        record.children().iter().enumerate().map(|(index, group)| {
            let slots = layout.match_children(group).ok_or_else(|| missing(&format!("{path}[{index}]")))?;
            Ok(GroupView { fields: slots.into_iter().map(|(slot, node)| (slot.id(), node)).collect() })
        }).collect()
    }

    /// Reads the only group of a record through the layout of its path.
    ///
    /// # Arguments
    ///
    /// * `path` - Path of the record.
    /// * `record` - The record to read.
    ///
    /// # Errors
    ///
    /// Returns an error if the record doesn't fit its layout or has no group.
    pub fn read_single<'a>(&'a self, path: &str, record: &'a RecordNode) -> Result<GroupView<'a>> {
        self.read(path, record)?.into_iter().next().ok_or_else(|| missing(&format!("group in {path}")))
    }

    /// Reads the items of an array record child of a group: each array group, with its item record's only group.
    ///
    /// # Arguments
    ///
    /// * `array_path` - Path of the array record.
    /// * `parent` - The group holding the array.
    /// * `array_key` - Key of the array record in the parent.
    /// * `item_key` - Key of the item record in each array group.
    ///
    /// # Returns
    ///
    /// The array group and the item's group of each item. None if the parent lacks the array.
    ///
    /// # Errors
    ///
    /// Returns an error if a record doesn't fit its layout, or an array group lacks its item.
    pub fn read_items<'a>(&'a self, array_path: &str, parent: &GroupView<'a>, array_key: &str, item_key: &str) -> Result<Vec<(GroupView<'a>, GroupView<'a>)>> {
        let Some(array) = parent.record(array_key) else { return Ok(vec![]) };
        let item_path = child_path(array_path, item_key);
        self.read(array_path, array)?.into_iter()
            .map(|entry| {
                let item = entry.record(item_key).ok_or_else(|| missing(&item_path))?;
                Ok((entry.clone(), self.read_single(&item_path, item)?))
            })
            .collect()
    }

    /// Builds a record with the given children as its only group, as they are. For records whose shape varies too
    /// much for slots, like lists of buildings.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout has no such path.
    pub fn raw_record(&self, path: &str, children: Vec<NodeType>) -> Result<RecordNode> {
        let record = self.records.get(path).ok_or_else(|| missing(path))?;
        let mut builder = RecordBuilder { layout: self, path: path.to_owned(), record, groups: vec![] };
        builder.push_children(children);
        builder.build()
    }
}

impl RecordLayout {

    /// Returns the record name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the record version.
    pub fn version(&self) -> u8 {
        self.version
    }

    /// Returns if the record's children are an array of groups.
    pub fn array(&self) -> bool {
        self.array
    }

    /// Returns if the record is a free-form list.
    pub fn free_form(&self) -> bool {
        self.free_form
    }

    /// Returns the child slots of each group.
    pub fn slots(&self) -> &[Slot] {
        &self.slots
    }

    /// Returns if a group of the record has a slot with this id (leaf name or child record key).
    pub fn has_slot(&self, id: &str) -> bool {
        self.slots.iter().any(|slot| slot.id() == id)
    }

    /// Returns the default value of a leaf, if the record has it. Its encoding tells the leaf's type.
    pub fn leaf_default(&self, name: &str) -> Option<&NodeType> {
        self.slots.iter().find_map(|slot| match slot {
            Slot::Leaf { name: leaf, default, .. } if leaf == name => Some(default),
            _ => None,
        })
    }

    /// Matches the children of a group of a record at this path with the layout's slots.
    ///
    /// # Arguments
    ///
    /// * `group` - The children of one group of the record.
    ///
    /// # Returns
    ///
    /// Each child with its slot, in order, or `None` if some child doesn't fit the layout or the record is free-form.
    /// The items of a counted list have no slot, so they're left out (see [`list_items`]).
    pub fn match_children<'n>(&self, group: &'n [NodeType]) -> Option<Vec<(&Slot, &'n NodeType)>> {
        if self.free_form {
            return None;
        }
        let tokens = slot_tokens(&self.name, group);
        let left = self.slots.iter().map(Slot::kind).collect::<Vec<_>>();
        let right = tokens.iter().map(token_kind).collect::<Vec<_>>();
        let pairs = align_kinds(&left, &right);
        (pairs.len() == tokens.len()).then(|| pairs.into_iter().map(|(slot, token)| (&self.slots[slot], tokens[token].1)).collect())
    }

    /// Returns the position of a leaf slot.
    fn leaf_position(&self, path: &str, name: &str) -> Result<usize> {
        self.slots.iter()
            .position(|slot| matches!(slot, Slot::Leaf { name: slot_name, .. } if slot_name == name))
            .ok_or_else(|| missing(&format!("{path}:{name}")))
    }

    /// Returns the position of a child record slot.
    fn record_position(&self, path: &str, key: &str) -> Result<usize> {
        self.slots.iter()
            .position(|slot| matches!(slot, Slot::Record { key: slot_key, .. } if slot_key == key))
            .ok_or_else(|| missing(&format!("{path}/{key}")))
    }
}

impl<'a> RecordBuilder<'a> {

    /// Adds a group with every slot at its default.
    ///
    /// # Returns
    ///
    /// The new group, to set its values.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout lacks one of the group's always present child records.
    pub fn push_group(&mut self) -> Result<&mut GroupBuilder<'a>> {
        let path = self.path.to_owned();
        self.push_group_of(path, self.record)
    }

    /// Adds a group of a variant array with every slot at the default of its type.
    ///
    /// # Arguments
    ///
    /// * `code` - Type code of the group.
    ///
    /// # Returns
    ///
    /// The new group, to set its values.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout has no such type, or lacks one of the group's always present child records.
    pub fn push_variant(&mut self, code: u32) -> Result<&mut GroupBuilder<'a>> {
        let path = variant_path(&self.path, code);
        let layout = self.layout;
        let record = layout.records.get(&path).ok_or_else(|| missing(&path))?;
        self.push_group_of(path, record)
    }

    /// Adds a group with the defaults of the layout of a path.
    fn push_group_of(&mut self, path: String, record: &'a RecordLayout) -> Result<&mut GroupBuilder<'a>> {
        let mut values = vec![];
        for slot in &record.slots {
            values.push(match slot {
                Slot::Leaf { absent_by_default: true, .. } => None,
                Slot::Leaf { default, .. } => Some(default.clone()),
                Slot::Record { optional: true, .. } => None,
                Slot::Record { default: Some(default), .. } => Some(NodeType::Record(Box::new(default.clone()))),
                Slot::Record { key, default: None, .. } => Some(NodeType::Record(Box::new(self.layout.default_record(&child_path(&path, key))?))),
            });
        }
        self.groups.push(GroupBuilder { path, record, values, lists: vec![] });
        Ok(self.groups.last_mut().expect("a group was just pushed"))
    }

    /// Adds a group with the given children, as they are. For array items whose shape varies too much for slots, like
    /// trade splines with their segments.
    pub fn push_children(&mut self, children: Vec<NodeType>) {
        let values = children.into_iter().map(Some).collect();
        self.groups.push(GroupBuilder { path: self.path.to_owned(), record: self.record, values, lists: vec![] });
    }

    /// Returns the first group, where normal (non array) records keep their children.
    ///
    /// # Errors
    ///
    /// Returns an error if the record has no groups (an array without items).
    pub fn group(&mut self) -> Result<&mut GroupBuilder<'a>> {
        let path = self.path.to_owned();
        self.groups.first_mut().ok_or_else(|| missing(&format!("{path}[0]")))
    }

    /// Builds the record.
    ///
    /// Items of an array the layout has only seen empty are left out: their fields have no slots, and the game stops
    /// loading a startpos at an item without its children.
    ///
    /// # Errors
    ///
    /// This doesn't fail at the moment; it returns a `Result` so validation can be added without changing callers.
    pub fn build(self) -> Result<RecordNode> {
        let mut record = RecordNode::default();
        record.set_name(self.record.name.to_owned());
        record.set_version(self.record.version);
        record.set_record_flags(RecordNodeFlags::from_bits_truncate(self.record.flags));
        let without_items = self.record.array && self.record.slots.is_empty();
        let groups = self.groups.into_iter().map(GroupBuilder::into_children);
        record.set_children(groups.filter(|group| !without_items || !group.is_empty()).collect());
        Ok(record)
    }
}

impl GroupBuilder<'_> {

    /// Replaces a leaf, keeping the encoding of its default.
    ///
    /// # Arguments
    ///
    /// * `name` - Field name.
    /// * `value` - New value. It must be of the same type as the default.
    ///
    /// # Errors
    ///
    /// Returns an error if the value has another type.
    pub fn set(&mut self, name: &str, value: NodeType) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let position = self.record.leaf_position(&self.path, name)?;
        let Some(Slot::Leaf { default, .. }) = self.record.slots.get(position) else { unreachable!("leaf_position returns leaf slots") };
        if discriminant(default) != discriminant(&value) {
            return Err(RLibError::StartposLayoutError(format!("{}:{name}: expected a value like {default:?}, got {value:?}", self.path)));
        }
        self.values[position] = Some(value);
        Ok(self)
    }

    /// Replaces an unsigned leaf, keeping its type.
    ///
    /// Games write integers and floats with their compact encoding when the value has one, so the leaf gets the
    /// `optimized` flag a decoded startpos would have.
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't an unsigned integer.
    pub fn set_u32(&mut self, name: &str, value: u32) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let mut node = self.default_of(name)?;
        match &mut node {
            NodeType::U32(node) => { node.set_value(value).set_optimized(value <= MAX_COMPACT_U32); },
            NodeType::U16(node) => { *node = u16::try_from(value).map_err(|_| self.wrong_type(name, &value))?; },
            NodeType::U8(node) => { *node = u8::try_from(value).map_err(|_| self.wrong_type(name, &value))?; },
            _ => return Err(self.wrong_type(name, &value)),
        }
        self.set(name, node)
    }

    /// Replaces a signed leaf, keeping its type. See [`Self::set_u32`] for its `optimized` flag.
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't a signed integer.
    pub fn set_i32(&mut self, name: &str, value: i32) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let mut node = self.default_of(name)?;
        match &mut node {
            NodeType::I32(node) => { node.set_value(value).set_optimized(COMPACT_I32.contains(&value)); },
            NodeType::I16(node) => { *node = i16::try_from(value).map_err(|_| self.wrong_type(name, &value))?; },
            NodeType::I8(node) => { *node = i8::try_from(value).map_err(|_| self.wrong_type(name, &value))?; },
            _ => return Err(self.wrong_type(name, &value)),
        }
        self.set(name, node)
    }

    /// Replaces a float leaf. Only zero has a compact encoding: see [`Self::set_u32`] for its `optimized` flag.
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't a float.
    pub fn set_f32(&mut self, name: &str, value: f32) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let mut node = self.default_of(name)?;
        match &mut node {
            NodeType::F32(node) => { node.set_value(value).set_optimized(value == 0.0); },
            _ => return Err(self.wrong_type(name, &value)),
        }
        self.set(name, node)
    }

    /// Replaces a boolean leaf, keeping its encoding.
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't a boolean.
    pub fn set_bool(&mut self, name: &str, value: bool) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let mut node = self.default_of(name)?;
        match &mut node {
            NodeType::Bool(node) => { node.set_value(value); },
            _ => return Err(self.wrong_type(name, &value)),
        }
        self.set(name, node)
    }

    /// Replaces a string leaf (ASCII or UTF-16).
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't a string.
    pub fn set_str(&mut self, name: &str, value: &str) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let mut node = self.default_of(name)?;
        match &mut node {
            NodeType::Ascii(node) | NodeType::Utf16(node) => { *node = value.to_owned(); },
            _ => return Err(self.wrong_type(name, &value)),
        }
        self.set(name, node)
    }

    /// Adds a child to a free-form record.
    ///
    /// # Errors
    ///
    /// Returns an error if the record isn't free-form.
    pub fn push_child(&mut self, node: NodeType) -> Result<&mut Self> {
        if !self.record.free_form {
            return Err(RLibError::StartposLayoutError(format!("{} has a fixed layout", self.path)));
        }
        self.values.push(Some(node));
        Ok(self)
    }

    /// Replaces the items of the record's counted list, and their count.
    ///
    /// # Arguments
    ///
    /// * `items` - Text and number of each item, in the game's order.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout's count isn't an unsigned leaf.
    pub fn set_list(&mut self, items: &[(String, u32)]) -> Result<&mut Self> {
        if self.record.name != LIST_RECORD || !self.record.has_slot(LIST_COUNT_FIELD) {
            return Ok(self);
        }
        let leaves = items.iter().flat_map(|(text, number)| [NodeType::Ascii(text.to_owned()), NodeType::U32(compact_u32(*number))]).collect();
        self.set_counted(LIST_COUNT_FIELD, items.len(), leaves)
    }

    /// Replaces the ids of one of the lists at the end of a faction, and their count. Does nothing if the game's
    /// factions don't have them.
    ///
    /// # Arguments
    ///
    /// * `count_field` - Name of the count of the list, one of [`ID_LIST_COUNT_FIELDS`].
    /// * `ids` - Ids of the list, in the game's order.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout's count isn't an unsigned leaf.
    pub(crate) fn set_id_list(&mut self, count_field: &'static str, ids: &[u32]) -> Result<&mut Self> {
        if self.record.name != ID_LISTS_RECORD || !self.record.has_slot(count_field) {
            return Ok(self);
        }
        self.set_counted(count_field, ids.len(), ids.iter().map(|id| NodeType::U32(compact_u32(*id))).collect())
    }

    /// Replaces a counted list: its count, and the leaves of its items.
    fn set_counted(&mut self, count_field: &'static str, count: usize, leaves: Vec<NodeType>) -> Result<&mut Self> {
        self.set_u32(count_field, u32::try_from(count).unwrap_or_default())?;
        self.lists.retain(|(field, _)| *field != count_field);
        self.lists.push((count_field, leaves));
        Ok(self)
    }

    /// Returns the children of the group, with the items of its lists after their counts.
    fn into_children(self) -> Vec<NodeType> {
        let mut children = vec![];
        let mut lists = self.lists;
        for (position, value) in self.values.into_iter().enumerate() {
            children.extend(value);
            let field = self.record.slots.get(position).map(Slot::id);
            if let Some((_, leaves)) = lists.iter_mut().find(|(count_field, _)| Some(*count_field) == field) {
                children.append(leaves);
            }
        }
        children
    }

    /// Replaces a string array leaf (ASCII or UTF-16).
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't a string array.
    pub fn set_strings(&mut self, name: &str, values: Vec<String>) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let mut node = self.default_of(name)?;
        match &mut node {
            NodeType::AsciiArray(node) | NodeType::Utf16Array(node) => { *node = values; },
            _ => return Err(self.wrong_type(name, &values)),
        }
        self.set(name, node)
    }

    /// Replaces a byte array leaf (`U8Array` or `I8Array`).
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't a byte array.
    pub fn set_bytes(&mut self, name: &str, values: Vec<u8>) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let mut node = self.default_of(name)?;
        match &mut node {
            NodeType::U8Array(node) | NodeType::I8Array(node) => { *node = values; },
            _ => return Err(self.wrong_type(name, &values)),
        }
        self.set(name, node)
    }

    /// Replaces an unsigned array leaf. Games write non-empty arrays with the compact encoding when every value has
    /// one, so the leaf gets the `optimized` flag a decoded startpos would have.
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't an unsigned array.
    pub fn set_u32s(&mut self, name: &str, values: Vec<u32>) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let mut node = self.default_of(name)?;
        match &mut node {
            NodeType::U32Array(node) => {
                let optimized = !values.is_empty() && values.iter().all(|value| *value <= MAX_COMPACT_U32);
                node.set_value(values).set_optimized(optimized);
            },
            _ => return Err(self.wrong_type(name, &values)),
        }
        self.set(name, node)
    }

    /// Leaves an optional leaf out of the record. Leaves the game never writes are already out.
    ///
    /// # Errors
    ///
    /// Returns an error if the field isn't optional.
    pub fn unset(&mut self, name: &str) -> Result<&mut Self> {
        if !self.record.has_slot(name) {
            return Ok(self);
        }
        let position = self.record.leaf_position(&self.path, name)?;
        if !matches!(self.record.slots[position], Slot::Leaf { optional: true, .. }) {
            return Err(RLibError::StartposLayoutError(format!("{}:{name} is always present", self.path)));
        }
        self.values[position] = None;
        Ok(self)
    }

    /// Replaces a child record.
    ///
    /// # Arguments
    ///
    /// * `key` - Child key (record name plus occurrence suffix).
    /// * `record` - The new record, or `None` to leave an optional record out. Records the game doesn't have are skipped.
    ///
    /// # Errors
    ///
    /// Returns an error if `None` is given for a record that's always present.
    pub fn set_record(&mut self, key: &str, record: Option<RecordNode>) -> Result<&mut Self> {
        if !self.record.has_slot(key) {
            return Ok(self);
        }
        let position = self.record.record_position(&self.path, key)?;
        if record.is_none() && matches!(self.record.slots[position], Slot::Record { optional: false, .. }) {
            return Err(RLibError::StartposLayoutError(format!("{}/{key} is always present", self.path)));
        }
        self.values[position] = record.map(|record| NodeType::Record(Box::new(record)));
        Ok(self)
    }

    /// Returns the default value of a leaf.
    fn default_of(&self, name: &str) -> Result<NodeType> {
        match &self.record.slots[self.record.leaf_position(&self.path, name)?] {
            Slot::Leaf { default, .. } => Ok(default.clone()),
            Slot::Record { .. } => unreachable!("leaf_position returns leaf slots"),
        }
    }

    /// Builds the error for a value that doesn't fit a leaf.
    fn wrong_type(&self, name: &str, value: &dyn Debug) -> RLibError {
        RLibError::StartposLayoutError(format!("{}:{name}: {value:?} doesn't fit the field", self.path))
    }
}

impl<'a> GroupView<'a> {

    /// Returns the slot ids of the children the group has.
    pub fn ids(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.fields.keys().copied()
    }

    /// Returns a child by slot id, if the group has it.
    pub fn get(&self, id: &str) -> Option<&'a NodeType> {
        self.fields.get(id).copied()
    }

    /// Returns an unsigned leaf (`U32`, `U16` or `U8`).
    pub fn u32(&self, name: &str) -> Option<u32> {
        match self.get(name)? {
            NodeType::U32(node) => Some(*node.value()),
            NodeType::U16(value) => Some(u32::from(*value)),
            NodeType::U8(value) => Some(u32::from(*value)),
            _ => None,
        }
    }

    /// Returns a signed leaf (`I32`, `I16` or `I8`).
    pub fn i32(&self, name: &str) -> Option<i32> {
        match self.get(name)? {
            NodeType::I32(node) => Some(*node.value()),
            NodeType::I16(value) => Some(i32::from(*value)),
            NodeType::I8(value) => Some(i32::from(*value)),
            _ => None,
        }
    }

    /// Returns a boolean leaf.
    pub fn bool(&self, name: &str) -> Option<bool> {
        match self.get(name)? {
            NodeType::Bool(node) => Some(*node.value()),
            _ => None,
        }
    }

    /// Returns a string leaf (ASCII or UTF-16).
    pub fn str(&self, name: &str) -> Option<&'a str> {
        match self.get(name)? {
            NodeType::Ascii(value) | NodeType::Utf16(value) => Some(value),
            _ => None,
        }
    }

    /// Returns a float leaf.
    pub fn f32(&self, name: &str) -> Option<f32> {
        match self.get(name)? {
            NodeType::F32(node) => Some(*node.value()),
            _ => None,
        }
    }

    /// Returns a string array leaf (ASCII or UTF-16).
    pub fn strs(&self, name: &str) -> Option<&'a [String]> {
        match self.get(name)? {
            NodeType::AsciiArray(values) | NodeType::Utf16Array(values) => Some(values),
            _ => None,
        }
    }

    /// Returns an unsigned array leaf.
    pub fn u32s(&self, name: &str) -> Option<&'a [u32]> {
        match self.get(name)? {
            NodeType::U32Array(node) => Some(node.value()),
            _ => None,
        }
    }

    /// Returns a child record by key.
    pub fn record(&self, key: &str) -> Option<&'a RecordNode> {
        match self.get(key)? {
            NodeType::Record(record) => Some(record),
            _ => None,
        }
    }
}

impl PathStats {

    /// Adds a group of a record instance, aligning it with the slots seen so far.
    fn add_group(&mut self, group: &[(Option<String>, &NodeType)]) {
        self.groups += 1;
        if self.free_form {
            return;
        }

        // Fast path: same shape as the slots seen so far.
        let same_shape = group.len() == self.slots.len() && group.iter().zip(&self.slots).all(|(token, slot)| token_kind(token) == slot.kind());
        if same_shape {
            for (slot, token) in self.slots.iter_mut().zip(group) {
                slot.record(token.1);
            }
            return;
        }

        // Insert the tokens that didn't align, keeping the order of both sequences. Slots are moved, not cloned.
        let alignment = align(&self.slots, group);
        let slot_count = self.slots.len();
        let mut old_slots = std::mem::take(&mut self.slots).into_iter();
        let mut merged = Vec::with_capacity(slot_count.max(group.len()));
        let mut slot_index = 0;
        let mut group_index = 0;
        let mut pairs = alignment.into_iter().peekable();
        while slot_index < slot_count || group_index < group.len() {
            match pairs.peek().copied() {
                Some((slot, token)) if slot == slot_index && token == group_index => {
                    let mut stats = old_slots.next().expect("slots are consumed in order");
                    stats.record(group[token].1);
                    merged.push(stats);
                    slot_index += 1;
                    group_index += 1;
                    pairs.next();
                },
                Some((slot, _)) if slot_index < slot => {
                    merged.push(old_slots.next().expect("slots are consumed in order"));
                    slot_index += 1;
                },
                Some(_) => {
                    merged.push(SlotStats::new(&group[group_index]));
                    group_index += 1;
                },
                None if slot_index < slot_count => {
                    merged.push(old_slots.next().expect("slots are consumed in order"));
                    slot_index += 1;
                },
                None => {
                    merged.push(SlotStats::new(&group[group_index]));
                    group_index += 1;
                },
            }
        }
        self.slots = merged;
        if self.slots.len() > MAX_LAYOUT_SLOTS {
            self.free_form = true;
            self.slots.clear();
        }
    }

    /// Converts the stats into a layout.
    fn into_layout(self) -> RecordLayout {
        let mut slots = vec![];
        let mut anchor = START_ANCHOR.to_owned();
        let mut offset = 0;
        for slot in self.slots {
            match slot {
                SlotStats::Record { key, seen, contents } => {
                    let optional = seen < self.groups;
                    if !optional {
                        anchor = key.to_owned();
                        offset = 0;
                    }

                    // Like leaves, ties go to the smallest text form.
                    let default = contents.and_then(|contents| contents.into_iter()
                        .max_by(|(text_a, (count_a, _)), (text_b, (count_b, _))| count_a.cmp(count_b).then_with(|| text_b.cmp(text_a)))
                        .map(|(_, (_, mut record))| {
                            trim_record(&mut record);
                            record
                        }));
                    slots.push(Slot::Record { key, optional, default });
                },
                SlotStats::Leaf { values, .. } => {
                    let seen = values.values().map(|(count, _)| count).sum::<usize>();
                    let optional = seen < self.groups;
                    let absent_by_default = seen * 2 < self.groups;
                    offset += 1;

                    // The most common value is the default; ties go to the smallest text form, to stay deterministic.
                    let (_, (_, mut default)) = values.into_iter().max_by(|(text_a, (count_a, _)), (text_b, (count_b, _))| count_a.cmp(count_b).then_with(|| text_b.cmp(text_a))).expect("leaves have at least one value");
                    trim_default(&mut default);
                    let name = format!("{anchor}+{offset}");

                    // Built records start without items.
                    let counts_items = match self.name.as_str() {
                        LIST_RECORD => name == LIST_COUNT_FIELD,
                        ID_LISTS_RECORD => ID_LIST_COUNT_FIELDS.contains(&name.as_str()),
                        _ => false,
                    };
                    if let (true, NodeType::U32(count)) = (counts_items, &mut default) {
                        *count = compact_u32(0);
                    }
                    slots.push(Slot::Leaf { name, default, optional, absent_by_default });
                },
            }
        }

        let most_common = |counts: HashMap<u8, usize>| counts.into_iter().max_by_key(|&(value, count)| (count, Reverse(value))).map(|(value, _)| value).unwrap_or_default();
        RecordLayout {
            name: self.name,
            version: most_common(self.versions),
            flags: most_common(self.flags),
            array: self.array,
            free_form: self.free_form,
            slots,
        }
    }
}

impl SlotStats {

    /// Creates the stats of a slot from its first token.
    fn new(token: &(Option<String>, &NodeType)) -> Self {
        match token {
            (Some(key), node) => {
                let mut stats = Self::Record { key: key.to_owned(), seen: 0, contents: Some(HashMap::new()) };
                stats.record(node);
                stats
            },
            (None, node) => {
                let mut values = HashMap::new();
                values.insert(format!("{node:?}"), (1, (*node).clone()));
                Self::Leaf { kind: discriminant(*node), values }
            },
        }
    }

    /// Records another instance of the slot.
    fn record(&mut self, node: &NodeType) {
        match self {
            Self::Record { seen, contents, .. } => {
                *seen += 1;

                // Only small records keep their contents: big ones would take too much memory.
                match (node, contents.as_mut()) {
                    (NodeType::Record(record), Some(counts)) if record_leaf_count(record) <= MAX_SLOT_DEFAULT_LEAVES => {
                        counts.entry(format!("{record:?}")).or_insert_with(|| (0, (**record).clone())).0 += 1;
                    },
                    _ => *contents = None,
                }
            },
            Self::Leaf { values, .. } => values.entry(format!("{node:?}")).or_insert_with(|| (0, node.clone())).0 += 1,
        }
    }
}

/// Returns the file name of a layout: the one merged from all the game's campaigns, or a campaign's.
///
/// # Arguments
///
/// * `game_key` - Key of the game (`attila`).
/// * `campaign` - Campaign key (`main_attila`), or `None` for the merged layout.
pub fn layout_file_name(game_key: &str, campaign: Option<&str>) -> String {
    match campaign {
        Some(campaign) => format!("{game_key}_{campaign}.ron"),
        None => format!("{game_key}.ron"),
    }
}

/// Returns the path of a child record from its parent's path and its key: the occurrence suffix is dropped, so every
/// occurrence shares a layout.
pub fn child_path(parent: &str, key: &str) -> String {
    let name = key.split_once('@').map(|(name, _)| name).unwrap_or(key);
    format!("{parent}/{name}")
}

/// Returns the path of the layout of a type of a variant array (see [`VARIANT_ARRAYS`]).
///
/// # Arguments
///
/// * `path` - Path of the array.
/// * `code` - Type code of the groups.
pub fn variant_path(path: &str, code: u32) -> String {
    format!("{path}[{code}]")
}

/// Empties the arrays longer than [`MAX_DEFAULT_ARRAY_LEN`] of a record and everything under it.
fn trim_record(record: &mut RecordNode) {
    for node in record.children_mut().iter_mut().flatten() {
        match node {
            NodeType::Record(child) => trim_record(child),
            node => trim_default(node),
        }
    }
}

/// Empties array defaults longer than [`MAX_DEFAULT_ARRAY_LEN`].
fn trim_default(node: &mut NodeType) {
    let len = match node {
        NodeType::Unknown26(values) | NodeType::I8Array(values) | NodeType::U8Array(values) => values.len(),
        NodeType::BoolArray(values) => values.len(),
        NodeType::I16Array(values) | NodeType::AngleArray(values) => values.len(),
        NodeType::I32Array(values) => values.value().len(),
        NodeType::I64Array(values) => values.len(),
        NodeType::U16Array(values) => values.len(),
        NodeType::U32Array(values) => values.value().len(),
        NodeType::U64Array(values) => values.len(),
        NodeType::F32Array(values) => values.len(),
        NodeType::F64Array(values) => values.len(),
        NodeType::Coord2dArray(values) => values.len(),
        NodeType::Coord3dArray(values) => values.len(),
        NodeType::Utf16Array(values) | NodeType::AsciiArray(values) => values.len(),
        _ => return,
    };
    if len <= MAX_DEFAULT_ARRAY_LEN {
        return;
    }

    match node {
        NodeType::Unknown26(values) | NodeType::I8Array(values) | NodeType::U8Array(values) => values.clear(),
        NodeType::BoolArray(values) => values.clear(),
        NodeType::I16Array(values) | NodeType::AngleArray(values) => values.clear(),
        NodeType::I32Array(values) => values.value_mut().clear(),
        NodeType::I64Array(values) => values.clear(),
        NodeType::U16Array(values) => values.clear(),
        NodeType::U32Array(values) => values.value_mut().clear(),
        NodeType::U64Array(values) => values.clear(),
        NodeType::F32Array(values) => values.clear(),
        NodeType::F64Array(values) => values.clear(),
        NodeType::Coord2dArray(values) => values.clear(),
        NodeType::Coord3dArray(values) => values.clear(),
        NodeType::Utf16Array(values) | NodeType::AsciiArray(values) => values.clear(),
        _ => {},
    }
}

/// Returns the number of leaves of a record and everything under it.
fn record_leaf_count(record: &RecordNode) -> usize {
    record.children().iter().flatten().map(|node| match node {
        NodeType::Record(child) => record_leaf_count(child),
        _ => 1,
    }).sum()
}

/// Adds the slots of another layout's record that a record's slots lack, each after the slot it follows there, as
/// optional slots that start out of built records.
fn add_missing_slots(slots: &mut Vec<Slot>, fallback: &[Slot]) {
    let mut position = 0;
    for slot in fallback {
        if let Some(own) = slots.iter().position(|own| own.id() == slot.id()) {
            position = own + 1;
            continue;
        }

        let mut slot = slot.clone();
        match &mut slot {
            Slot::Leaf { optional, absent_by_default, .. } => (*optional, *absent_by_default) = (true, true),
            Slot::Record { optional, .. } => *optional = true,
        }
        slots.insert(position, slot);
        position += 1;
    }
}

/// Collects the stats of every record of a startpos.
fn collect_startpos(startpos: &ESF, stats: &mut HashMap<String, PathStats>) -> Result<()> {
    let NodeType::Record(root) = startpos.root_node() else {
        return Err(RLibError::StartposLayoutError("the startpos root is not a record".to_owned()));
    };
    collect(root, root.name(), stats);
    Ok(())
}

/// Collects the stats of a record and everything under it. Groups of variant arrays also count for their type.
fn collect(record: &RecordNode, path: &str, stats: &mut HashMap<String, PathStats>) {
    let groups = record.children().iter().map(|group| slot_tokens(record.name(), group)).collect::<Vec<_>>();
    collect_groups(record, path, &groups, stats);

    if VARIANT_ARRAYS.contains(&record.name().as_str()) {
        for tokens in &groups {
            if let Some((None, NodeType::U32(code))) = tokens.first() {
                collect_groups(record, &variant_path(path, *code.value()), std::slice::from_ref(tokens), stats);
            }
        }
    }
}

/// Collects the stats of some groups of a record, at a path, and of everything under them.
fn collect_groups(record: &RecordNode, path: &str, groups: &[Vec<(Option<String>, &NodeType)>], stats: &mut HashMap<String, PathStats>) {
    let entry = stats.entry(path.to_owned()).or_insert_with(|| PathStats { name: record.name().to_owned(), ..Default::default() });
    *entry.versions.entry(*record.version()).or_default() += 1;
    *entry.flags.entry(record.record_flags().bits()).or_default() += 1;
    entry.array |= record.record_flags().contains(RecordNodeFlags::HAS_NESTED_BLOCKS);
    for tokens in groups {
        entry.add_group(tokens);
    }

    for tokens in groups {
        for (key, node) in tokens {
            if let (Some(key), NodeType::Record(child)) = (key, node) {
                collect(child, &child_path(path, key), stats);
            }
        }
    }
}

/// Returns the children of a group as tokens: records get their key (name plus occurrence suffix), leaves `None`.
fn group_tokens(group: &[NodeType]) -> Vec<(Option<String>, &NodeType)> {
    let mut seen = HashMap::<&str, usize>::new();
    group.iter().map(|node| match node {
        NodeType::Record(record) => {
            let count = seen.entry(record.name()).or_default();
            *count += 1;
            let key = if *count == 1 { record.name().to_owned() } else { format!("{}@{count}", record.name()) };
            (Some(key), node)
        },
        _ => (None, node),
    }).collect()
}

/// Returns an unsigned node with its compact encoding, if it has one.
fn compact_u32(value: u32) -> U32Node {
    let mut node = U32Node::default();
    node.set_value(value).set_optimized(value <= MAX_COMPACT_U32);
    node
}

/// Returns the tokens of the children of a group that have slots: all but the items of its counted lists.
fn slot_tokens<'a>(record: &str, group: &'a [NodeType]) -> Vec<(Option<String>, &'a NodeType)> {
    let mut tokens = group_tokens(group);
    for list in list_range(record, group).into_iter().chain(id_list_ranges(record, group)).rev() {
        tokens.drain(list);
    }
    tokens
}

/// Returns the positions of the items of the id lists at the end of a faction, in order. Empty if the record isn't a
/// faction with them.
fn id_list_ranges(record: &str, group: &[NodeType]) -> Vec<Range<usize>> {
    if record != ID_LISTS_RECORD {
        return vec![];
    }
    let ranges = || {
        let anchor = group.iter().rposition(|node| matches!(node, NodeType::Record(child) if child.name() == ID_LISTS_ANCHOR))?;
        let mut position = anchor + ID_LISTS_COUNT_OFFSET;
        let mut ranges = vec![];
        for _ in ID_LIST_COUNT_FIELDS {
            let NodeType::U32(count) = group.get(position)? else { return None };
            let range = position + 1..(position + 1).checked_add(usize::try_from(*count.value()).ok()?)?;
            if !group.get(range.clone())?.iter().all(|node| matches!(node, NodeType::U32(_))) {
                return None;
            }
            position = range.end;
            ranges.push(range);
        }
        (position + ID_LISTS_END_LEAVES == group.len()).then_some(ranges)
    };
    ranges().unwrap_or_default()
}

/// Returns the ids of the lists at the end of a faction, in the order of [`ID_LIST_COUNT_FIELDS`]. Empty if the record
/// isn't a faction with them.
///
/// # Arguments
///
/// * `record` - Name of the group's record.
/// * `group` - The children of the group.
#[cfg(test)]
pub(crate) fn id_lists(record: &str, group: &[NodeType]) -> Vec<Vec<u32>> {
    let ids = |range: Range<usize>| group[range].iter().filter_map(|node| match node { NodeType::U32(id) => Some(*id.value()), _ => None }).collect();
    id_list_ranges(record, group).into_iter().map(ids).collect()
}

/// Returns the items of the counted list of a group, in order: the text and number of each. Empty if it has none.
///
/// # Arguments
///
/// * `record` - Name of the group's record.
/// * `group` - The children of the group.
pub fn list_items<'a>(record: &str, group: &'a [NodeType]) -> Vec<(&'a str, u32)> {
    let list = list_range(record, group).map(|range| &group[range]).unwrap_or_default();
    list.as_chunks::<LIST_ITEM_LEAVES>().0.iter().filter_map(|item| match item {
        [NodeType::Ascii(text), NodeType::U32(number)] => Some((text.as_str(), *number.value())),
        _ => None,
    }).collect()
}

/// Returns the position of the items of the counted list of a group, or `None` if the record has no such list.
fn list_range(record: &str, group: &[NodeType]) -> Option<Range<usize>> {
    if record != LIST_RECORD {
        return None;
    }
    let anchor = group.iter().position(|node| matches!(node, NodeType::Record(child) if child.name() == LIST_ANCHOR))?;
    let Some(NodeType::U32(count)) = group.get(anchor + LIST_COUNT_OFFSET) else { return None };
    let start = anchor + LIST_COUNT_OFFSET + 1;
    let range = start..start.checked_add(usize::try_from(*count.value()).ok()?.checked_mul(LIST_ITEM_LEAVES)?)?;
    let fits = group.get(range.clone())?.as_chunks::<LIST_ITEM_LEAVES>().0.iter().all(|item| matches!(item, [NodeType::Ascii(_), NodeType::U32(_)]));
    fits.then_some(range)
}

/// What a child or slot is, for alignment: a record by key, or a leaf by type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind<'a> {
    Record(&'a str),
    Leaf(Discriminant<NodeType>),
}

impl SlotStats {

    /// Returns the kind of the slot.
    fn kind(&self) -> Kind<'_> {
        match self {
            Self::Record { key, .. } => Kind::Record(key),
            Self::Leaf { kind, .. } => Kind::Leaf(*kind),
        }
    }
}

impl Slot {

    /// Returns the slot's id: the name of a leaf, or the key of a child record.
    pub fn id(&self) -> &str {
        match self {
            Self::Leaf { name, .. } => name,
            Self::Record { key, .. } => key,
        }
    }

    /// Returns the kind of the slot.
    fn kind(&self) -> Kind<'_> {
        match self {
            Self::Record { key, .. } => Kind::Record(key),
            Self::Leaf { default, .. } => Kind::Leaf(discriminant(default)),
        }
    }
}

/// Returns the kind of a group token.
fn token_kind<'a>(token: &'a (Option<String>, &NodeType)) -> Kind<'a> {
    match token {
        (Some(key), _) => Kind::Record(key),
        (None, node) => Kind::Leaf(discriminant(*node)),
    }
}

/// Aligns a group with the slots seen so far.
///
/// # Returns
///
/// The (slot index, token index) pairs that match, in order.
fn align(slots: &[SlotStats], group: &[(Option<String>, &NodeType)]) -> Vec<(usize, usize)> {
    let left = slots.iter().map(SlotStats::kind).collect::<Vec<_>>();
    let right = group.iter().map(token_kind).collect::<Vec<_>>();
    align_kinds(&left, &right)
}

/// Aligns two sequences of kinds, as matched index pairs in order.
///
/// Records are aligned first (they're few, and keyed), then the leaves between each pair of aligned records: one to
/// one if both runs have the same types, by longest common subsequence otherwise. Groups can have thousands of
/// leaves, so a single subsequence table over whole groups would be too big, and runs too long for a table (variable
/// length data like the AI influence maps) are aligned in a single pass.
fn align_kinds(left: &[Kind], right: &[Kind]) -> Vec<(usize, usize)> {
    let records = |kinds: &[Kind]| kinds.iter().enumerate().filter(|(_, kind)| matches!(kind, Kind::Record(_))).map(|(index, _)| index).collect::<Vec<_>>();
    let (left_records, right_records) = (records(left), records(right));
    let record_pairs = longest_common_subsequence(&left_records, &right_records, |&l, &r| left[l] == right[r])
        .into_iter()
        .map(|(l, r)| (left_records[l], right_records[r]))
        .collect::<Vec<_>>();

    // Leaf runs between consecutive aligned records (and before the first and after the last).
    let mut pairs = vec![];
    let mut starts = (0, 0);
    for &(l, r) in record_pairs.iter().chain(std::iter::once(&(left.len(), right.len()))) {
        let leaves = |kinds: &[Kind], start: usize, end: usize| (start..end).filter(|&index| matches!(kinds[index], Kind::Leaf(_))).collect::<Vec<_>>();
        let (left_leaves, right_leaves) = (leaves(left, starts.0, l), leaves(right, starts.1, r));
        let same_types = left_leaves.len() == right_leaves.len() && left_leaves.iter().zip(&right_leaves).all(|(&a, &b)| left[a] == right[b]);
        if same_types {
            pairs.extend(left_leaves.iter().copied().zip(right_leaves.iter().copied()));
        } else if left_leaves.len().saturating_mul(right_leaves.len()) > MAX_ALIGNMENT_CELLS {
            pairs.extend(align_in_one_pass(&left_leaves, &right_leaves, |&a, &b| left[a] == right[b]));
        } else {
            pairs.extend(longest_common_subsequence(&left_leaves, &right_leaves, |&a, &b| left[a] == right[b]).into_iter().map(|(a, b)| (left_leaves[a], right_leaves[b])));
        }
        if l < left.len() {
            pairs.push((l, r));
        }
        starts = (l + 1, r + 1);
    }
    pairs
}

/// Aligns two sequences in a single pass: matching elements are paired in order, and on a mismatch the element of the
/// longer remaining sequence is skipped.
fn align_in_one_pass<A, B>(left: &[A], right: &[B], matches: impl Fn(&A, &B) -> bool) -> Vec<(usize, usize)> {
    let mut pairs = vec![];
    let (mut l, mut r) = (0, 0);
    while l < left.len() && r < right.len() {
        if matches(&left[l], &right[r]) {
            pairs.push((l, r));
            l += 1;
            r += 1;
        } else if left.len() - l >= right.len() - r {
            l += 1;
        } else {
            r += 1;
        }
    }
    pairs
}

/// Returns the longest common subsequence of two sequences under a matching rule, as matched index pairs in order.
fn longest_common_subsequence<A, B>(left: &[A], right: &[B], matches: impl Fn(&A, &B) -> bool) -> Vec<(usize, usize)> {
    let mut lengths = vec![vec![0usize; right.len() + 1]; left.len() + 1];
    for l in (0..left.len()).rev() {
        for r in (0..right.len()).rev() {
            lengths[l][r] = if matches(&left[l], &right[r]) {
                lengths[l + 1][r + 1] + 1
            } else {
                lengths[l + 1][r].max(lengths[l][r + 1])
            };
        }
    }

    let mut pairs = vec![];
    let (mut l, mut r) = (0, 0);
    while l < left.len() && r < right.len() {
        if matches(&left[l], &right[r]) {
            pairs.push((l, r));
            l += 1;
            r += 1;
        } else if lengths[l + 1][r] >= lengths[l][r + 1] {
            l += 1;
        } else {
            r += 1;
        }
    }
    pairs
}

/// Builds the error for a path or field missing from the layout.
fn missing(path: &str) -> RLibError {
    RLibError::StartposLayoutError(format!("the startpos layout has no {path}"))
}
