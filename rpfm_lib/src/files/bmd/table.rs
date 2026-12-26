//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Bmd files of Three Kingdoms as a tree of elements, read and written through a table of layouts.
//!
//! Three Kingdoms has versions of its own of most elements, some with the same number as a version of Warhammer with
//! another layout, like version 15 of `PROP`. So its files don't use the lists of [`Bmd`](super::Bmd). Instead, they're decoded
//! as a tree, with the names the XML files of its Assembly Kit have for each element and attribute, if they're known.
//!
//! # Table
//!
//! `data/bmd_layout_3k.json` is based on the layout table of Atlas3K (MIT license, see `data/LICENSE-Atlas3K`). It has the
//! operations to read each element, in order:
//!
//! - `["a", name, type]`: An attribute. Its type is `bool`, `u8`, `u16`, `u32`, `i32`, `u64`, `f32` or `str` (a u16 size and UTF-8).
//! - `["e", tag]`: A child element.
//! - `["l", container, item, parent]`: A child element with a list: a u32 count, and that many `item` elements. They're looked up in
//!   the table as if they were inside `parent`, or inside `container` if there's no `parent`.
//! - `["L", item]`: The same list, but with the items directly inside the element.
//! - `["t", type]`: The text of the element.
//!
//! The key of an element is `tag`, or `parent>tag` if it has another layout inside that parent. Elements that start with a version, which
//! is a u16, have a key per version instead: `tag@version` or `parent>tag@version`. If a version of the root element has two layouts, the
//! key of the second one ends in `#2`.
//!
//! An element which isn't in the table has an unknown layout, so its list can only be empty.

use getset::*;
use serde_derive::{Serialize, Deserialize};

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::SeekFrom;
use std::sync::LazyLock;

use crate::binary::{ReadBytes, WriteBytes};
use crate::error::{Result, RLibError};
use crate::utils::check_size_mismatch;

#[cfg(test)] #[path = "table_test.rs"] mod table_test;

/// Tag of the root element.
const ROOT: &str = "BATTLE_MAP_DEFINITION_DATA";

/// Name of the attribute with the version of an element.
const SERIALISE_VERSION: &str = "serialise_version";

/// Layouts of all the elements of the table, by key without version.
static LAYOUTS: LazyLock<HashMap<&'static str, ElementLayouts>> = LazyLock::new(|| parse_layouts(include_str!("data/bmd_layout_3k.json")));

//---------------------------------------------------------------------------//
//                              Enum & Structs
//---------------------------------------------------------------------------//

/// Value of an attribute, or of the text of an element.
#[derive(PartialEq, Clone, Debug, Serialize, Deserialize)]
pub enum BmdValue {
    U8(u8),
    Bool(bool),
    U16(u16),
    U32(u32),
    I32(i32),
    U64(u64),
    F32(f32),
    Str(String),
}

/// An element of the tree.
#[derive(Default, PartialEq, Clone, Debug, Getters, MutGetters, Setters, Serialize, Deserialize)]
#[getset(get = "pub", get_mut = "pub", set = "pub")]
pub struct BmdNode {

    /// Tag of the element, like `PROP`.
    tag: String,

    /// Names and values of the attributes, in file order. The version of the element, if it has one, is the first one.
    attributes: Vec<(String, BmdValue)>,

    /// Child elements, in file order.
    children: Vec<BmdNode>,

    /// Text of the element, only in the ones that are just a value, like `KEY`.
    text: Option<BmdValue>,
}

/// Type of a [`BmdValue`].
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum ValueType {
    U8,
    Bool,
    U16,
    U32,
    I32,
    U64,
    F32,
    Str,
}

/// Operation of a layout. The child elements are keys of [`LAYOUTS`].
#[derive(PartialEq, Clone, Debug)]
enum Operation {
    Attribute(&'static str, ValueType),
    Element(&'static str),
    List(&'static str, &'static str),
    Items(&'static str),
    Text(ValueType),
}

/// Layouts of an element.
#[derive(Default, PartialEq, Clone, Debug)]
struct ElementLayouts {

    /// Tag of the element.
    tag: &'static str,

    /// Operations of each version, to read what's after the version. An element without version only has the ones of `None`.
    versions: Vec<(Option<u16>, Vec<Operation>)>,
}

//---------------------------------------------------------------------------//
//                              Implementations
//---------------------------------------------------------------------------//

impl BmdValue {

    /// Returns the value as a string, if it is one.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(value) => Some(value),
            _ => None,
        }
    }

    /// Returns the value as a f32, if it is one.
    pub fn as_f32(&self) -> Option<f32> {
        match self {
            Self::F32(value) => Some(*value),
            _ => None,
        }
    }

    /// Returns the value as a u64, if it's an integer and it isn't negative.
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Self::U8(value) => Some(u64::from(*value)),
            Self::U16(value) => Some(u64::from(*value)),
            Self::U32(value) => Some(u64::from(*value)),
            Self::I32(value) => u64::try_from(*value).ok(),
            Self::U64(value) => Some(*value),
            Self::Bool(_) | Self::F32(_) | Self::Str(_) => None,
        }
    }

    /// Returns the type of the value.
    fn value_type(&self) -> ValueType {
        match self {
            Self::U8(_) => ValueType::U8,
            Self::Bool(_) => ValueType::Bool,
            Self::U16(_) => ValueType::U16,
            Self::U32(_) => ValueType::U32,
            Self::I32(_) => ValueType::I32,
            Self::U64(_) => ValueType::U64,
            Self::F32(_) => ValueType::F32,
            Self::Str(_) => ValueType::Str,
        }
    }

    /// Reads a value of the provided type.
    fn read<R: ReadBytes>(data: &mut R, value_type: ValueType) -> Result<Self> {
        Ok(match value_type {
            ValueType::U8 => Self::U8(data.read_u8()?),
            ValueType::Bool => Self::Bool(data.read_bool()?),
            ValueType::U16 => Self::U16(data.read_u16()?),
            ValueType::U32 => Self::U32(data.read_u32()?),
            ValueType::I32 => Self::I32(data.read_i32()?),
            ValueType::U64 => Self::U64(data.read_u64()?),
            ValueType::F32 => Self::F32(data.read_f32()?),
            ValueType::Str => Self::Str(data.read_sized_string_u8()?),
        })
    }

    /// Writes the value.
    fn write<W: WriteBytes>(&self, buffer: &mut W) -> Result<()> {
        match self {
            Self::U8(value) => buffer.write_u8(*value),
            Self::Bool(value) => buffer.write_bool(*value),
            Self::U16(value) => buffer.write_u16(*value),
            Self::U32(value) => buffer.write_u32(*value),
            Self::I32(value) => buffer.write_i32(*value),
            Self::U64(value) => buffer.write_u64(*value),
            Self::F32(value) => buffer.write_f32(*value),
            Self::Str(value) => buffer.write_sized_string_u8(value),
        }
    }
}

impl BmdNode {

    /// Returns an element with only its tag and, if it has one, its version.
    fn new(tag: &str, version: Option<u16>) -> Self {
        Self {
            tag: tag.to_owned(),
            attributes: version.map(|version| (SERIALISE_VERSION.to_owned(), BmdValue::U16(version))).into_iter().collect(),
            ..Default::default()
        }
    }

    /// Returns the value of an attribute, if the element has it.
    pub fn attribute(&self, name: &str) -> Option<&BmdValue> {
        self.attributes.iter().find(|(known, _)| known == name).map(|(_, value)| value)
    }

    /// Returns the first child with the provided tag, if any.
    pub fn child(&self, tag: &str) -> Option<&BmdNode> {
        self.children.iter().find(|child| child.tag == tag)
    }

    /// Finds the elements with the provided tag, starting by this one and going depth first.
    ///
    /// # Arguments
    ///
    /// * `tag` - Tag to look for.
    /// * `found` - Where to add the elements.
    pub fn descendants<'a>(&'a self, tag: &str, found: &mut Vec<&'a BmdNode>) {
        if self.tag == tag {
            found.push(self);
        }

        for child in &self.children {
            child.descendants(tag, found);
        }
    }

    /// Returns the version of the element, if it has one.
    fn version(&self) -> Option<u16> {
        match self.attributes.first() {
            Some((name, BmdValue::U16(version))) if name == SERIALISE_VERSION => Some(*version),
            _ => None,
        }
    }
}

impl ValueType {

    /// Returns the type with the provided name in the table.
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "u8" => Some(Self::U8),
            "bool" => Some(Self::Bool),
            "u16" => Some(Self::U16),
            "u32" => Some(Self::U32),
            "i32" => Some(Self::I32),
            "u64" => Some(Self::U64),
            "f32" => Some(Self::F32),
            "str" => Some(Self::Str),
            _ => None,
        }
    }
}

impl ElementLayouts {

    /// Returns the operations of a version of the element, if it's known.
    fn operations(&self, version: Option<u16>) -> Option<&[Operation]> {
        self.versions.iter().find(|(known, _)| *known == version).map(|(_, operations)| operations.as_slice())
    }

    /// Returns if the element starts with its version.
    fn has_version(&self) -> bool {
        self.versions.iter().all(|(version, _)| version.is_some())
    }
}

//---------------------------------------------------------------------------//
//                              Functions
//---------------------------------------------------------------------------//

/// Parses the table, and finds the key of each child element in it.
fn parse_layouts(table: &'static str) -> HashMap<&'static str, ElementLayouts> {
    let table = serde_json::from_str::<BTreeMap<&'static str, Vec<Vec<&'static str>>>>(table).expect("the layout table is not valid JSON");
    let split_key = |key: &'static str| key.split_once('@').map_or((key, None), |(element, version)| (element, Some(version)));

    let elements = table.keys().map(|&key| split_key(key).0).collect::<BTreeSet<_>>();
    let key_of = |parent: &str, tag: &'static str| elements.get(format!("{parent}>{tag}").as_str()).copied().unwrap_or(tag);

    let mut layouts = HashMap::<_, ElementLayouts>::new();
    for (&key, operations) in &table {
        let (element, version) = split_key(key);
        let tag = element.split_once('>').map_or(element, |(_, tag)| tag);
        let version = version.map(|version| version.trim_end_matches("#2").parse::<u16>().expect("a version of the layout table is not a number"));

        let operations = operations.iter().map(|operation| match operation[..] {
            ["a", name, value_type] => ValueType::from_name(value_type).map(|value_type| Operation::Attribute(name, value_type)),
            ["e", child] => Some(Operation::Element(key_of(tag, child))),
            ["l", container, item] => Some(Operation::List(container, key_of(container, item))),
            ["l", container, item, parent] => Some(Operation::List(container, key_of(parent, item))),
            ["L", item] => Some(Operation::Items(key_of(tag, item))),
            ["t", value_type] => ValueType::from_name(value_type).map(Operation::Text),
            _ => None,
        }.expect("the layout table has an unknown operation or type")).collect();

        let element_layouts = layouts.entry(element).or_default();
        element_layouts.tag = tag;
        element_layouts.versions.push((version, operations));
    }

    layouts
}

/// Returns the layouts of a version of the root element, in the order to try them.
fn root_layouts(version: u16) -> impl Iterator<Item = &'static [Operation]> {
    LAYOUTS.get(ROOT).into_iter()
        .flat_map(|layouts| &layouts.versions)
        .filter(move |(known, _)| *known == Some(version))
        .map(|(_, operations)| operations.as_slice())
}

/// Reads a file as a tree.
///
/// # Arguments
///
/// * `data` - The file, after its signature and version.
/// * `version` - Version of the file.
///
/// # Returns
///
/// The root element. If the version has more than one layout, it's read with the first one that ends where the file does.
///
/// # Errors
///
/// Returns an error if the version, or the version of an element, isn't in the table, or if the file doesn't fit its layout.
pub(crate) fn read_tree<R: ReadBytes>(data: &mut R, version: u16) -> Result<BmdNode> {
    let start = data.stream_position()?;
    let mut tree = Err(RLibError::DecodingFastBinUnsupportedVersion(String::from("Bmd"), version));
    for operations in root_layouts(version) {
        data.seek(SeekFrom::Start(start))?;
        tree = read_root(data, version, operations);
        if tree.is_ok() {
            break;
        }
    }

    tree
}

/// Reads the root element, which has to end where the file does.
fn read_root<R: ReadBytes>(data: &mut R, version: u16, operations: &[Operation]) -> Result<BmdNode> {
    let mut root = BmdNode::new(ROOT, Some(version));
    read_operations(data, operations, &mut root)?;
    check_size_mismatch(data.stream_position()? as usize, data.len()? as usize)?;

    Ok(root)
}

/// Reads an element with the layout of its version.
fn read_element<R: ReadBytes>(data: &mut R, layouts: &ElementLayouts) -> Result<BmdNode> {
    let version = if layouts.has_version() { Some(data.read_u16()?) } else { None };
    let operations = layouts.operations(version)
        .ok_or_else(|| RLibError::DecodingFastBinUnsupportedVersion(layouts.tag.to_owned(), version.unwrap_or_default()))?;

    let mut node = BmdNode::new(layouts.tag, version);
    read_operations(data, operations, &mut node)?;

    Ok(node)
}

/// Reads the contents of an element.
fn read_operations<R: ReadBytes>(data: &mut R, operations: &[Operation], node: &mut BmdNode) -> Result<()> {
    node.attributes.reserve(operations.len());

    for operation in operations {
        match operation {
            Operation::Attribute(name, value_type) => node.attributes.push(((*name).to_owned(), BmdValue::read(data, *value_type)?)),
            Operation::Element(key) => {
                let layouts = LAYOUTS.get(key).ok_or_else(|| RLibError::DecodingFastBinUnknownSection((*key).to_owned()))?;
                node.children.push(read_element(data, layouts)?);
            }
            Operation::List(container, key) => {
                let mut list = BmdNode::new(container, None);
                read_items(data, key, &mut list)?;
                node.children.push(list);
            }
            Operation::Items(key) => read_items(data, key, node)?,
            Operation::Text(value_type) => node.text = Some(BmdValue::read(data, *value_type)?),
        }
    }

    Ok(())
}

/// Reads a list of elements into the children of another one.
fn read_items<R: ReadBytes>(data: &mut R, key: &str, node: &mut BmdNode) -> Result<()> {
    let layouts = LAYOUTS.get(key);
    for _ in 0..data.read_u32()? {
        let layouts = layouts.ok_or_else(|| RLibError::DecodingFastBinUnknownSection(key.to_owned()))?;
        node.children.push(read_element(data, layouts)?);
    }

    Ok(())
}

/// Writes a tree as a file.
///
/// # Arguments
///
/// * `buffer` - Where to write it, after the signature and version of the file.
/// * `root` - Root element of the tree.
/// * `version` - Version of the file.
///
/// # Errors
///
/// Returns an error if an element of the tree doesn't fit its layout, or has something its layout doesn't have.
pub(crate) fn write_tree<W: WriteBytes>(buffer: &mut W, root: &BmdNode, version: u16) -> Result<()> {
    if root.tag != ROOT || root.version() != Some(version) {
        return Err(invalid_element(root, &format!("the root element has to be a {ROOT} of version {version}")));
    }

    // If the version has more than one layout, they differ in the amount of lists.
    let operations = root_layouts(version).find(|operations| operations.len() == root.children.len())
        .ok_or_else(|| invalid_element(root, "no layout of its version has that amount of lists"))?;

    write_operations(buffer, root, operations)
}

/// Writes an element with the layout of its version.
fn write_element<W: WriteBytes>(buffer: &mut W, node: &BmdNode, key: &str) -> Result<()> {
    let layouts = LAYOUTS.get(key).ok_or_else(|| invalid_element(node, "its layout is unknown"))?;
    if node.tag != layouts.tag {
        return Err(invalid_element(node, &format!("there should be a {} in its place", layouts.tag)));
    }

    let version = node.version();
    let operations = layouts.operations(version).ok_or_else(|| invalid_element(node, "it doesn't have a supported version"))?;
    if let Some(version) = version {
        buffer.write_u16(version)?;
    }

    write_operations(buffer, node, operations)
}

/// Writes the contents of an element, after its version. Anything that isn't in the layout would be lost, so it's an error.
fn write_operations<W: WriteBytes>(buffer: &mut W, node: &BmdNode, operations: &[Operation]) -> Result<()> {
    let mut attributes = node.attributes.iter().skip(usize::from(node.version().is_some()));
    let mut children = node.children.iter();
    let mut text = node.text.as_ref();

    for operation in operations {
        match operation {
            Operation::Attribute(name, value_type) => match attributes.next() {
                Some((known, value)) if known == name && value.value_type() == *value_type => value.write(buffer)?,
                _ => return Err(invalid_element(node, &format!("the attribute {name} ({value_type:?}) isn't in its place"))),
            },
            Operation::Element(key) => match children.next() {
                Some(child) => write_element(buffer, child, key)?,
                None => return Err(invalid_element(node, &format!("the child {key} is missing"))),
            },
            Operation::List(container, key) => match children.next() {
                Some(list) if list.tag == *container && list.attributes.is_empty() && list.text.is_none() => write_items(buffer, &list.children, key)?,
                _ => return Err(invalid_element(node, &format!("the list {container} isn't in its place"))),
            },
            Operation::Items(key) => write_items(buffer, std::mem::take(&mut children).as_slice(), key)?,
            Operation::Text(value_type) => match text.take() {
                Some(value) if value.value_type() == *value_type => value.write(buffer)?,
                _ => return Err(invalid_element(node, &format!("its text ({value_type:?}) is missing"))),
            },
        }
    }

    if attributes.next().is_some() || children.next().is_some() || text.is_some() {
        return Err(invalid_element(node, "it has something that isn't in its layout"));
    }

    Ok(())
}

/// Writes a list of elements.
fn write_items<W: WriteBytes>(buffer: &mut W, items: &[BmdNode], key: &str) -> Result<()> {
    buffer.write_u32(items.len() as u32)?;
    for item in items {
        write_element(buffer, item, key)?;
    }

    Ok(())
}

/// Error of an element that can't be written.
fn invalid_element(node: &BmdNode, reason: &str) -> RLibError {
    RLibError::EncodingBmdInvalidElement(node.tag.to_owned(), reason.to_owned())
}
