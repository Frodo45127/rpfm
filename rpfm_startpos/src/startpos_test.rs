//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Shared helpers of the startpos tests.
//!
//! Tests that compare against game data are `#[ignore]`d, because the game files can't be distributed. To run
//! them, point `RPFM_STARTPOS_TEST_DATA` to a folder with Attila's main campaign files (`map_data.esf`,
//! `trade_routes.ptd`), a game-built `startpos.esf`, the game's `data.pack`, the campaign's `main_attila.pack` (as
//! built by the Assembly Kit) and the game's schema as `schema.ron`, then run `cargo test -- --ignored`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use rpfm_lib::error::{RLibError, Result};
use rpfm_lib::files::{Container, Decodeable, DecodeableExtraData, FileType, RFile, RFileDecoded};
use rpfm_lib::files::db::DB;
use rpfm_lib::files::esf::{ESF, NodeType, RecordNode};
use rpfm_lib::files::pack::Pack;
use rpfm_lib::games::GameInfo;
use rpfm_lib::games::supported_games::{SupportedGames, KEY_ATTILA};
use rpfm_lib::integrations::assembly_kit::table_data::RawTable;
use rpfm_lib::schema::Schema;

use super::extract::EXTRACTION_TABLES;
use super::generator::{add_optional_columns, decoded_db, ScriptValue, StartposFiles, STARTPOS_TABLES, VICTORY_OBJECTIVES_PATH};
use super::esf_nav::{as_record, as_u32, child_record};
use super::layout::{child_path, id_lists, list_items, StartposLayout};
use super::region_map::RegionMap;
use super::tables::StartposTables;

/// Environment variable with the folder of the game data used by the ignored tests.
const TEST_DATA_VAR: &str = "RPFM_STARTPOS_TEST_DATA";

/// Relative difference under which two floats of a startpos count as equal.
const FLOAT_TOLERANCE: f32 = 1e-3;

/// Campaign of the test data.
pub(crate) const TEST_CAMPAIGN: &str = "main_attila";

/// Files of a startpos build read from packs, and the tables of an Assembly Kit.
pub(crate) struct TestFiles {
    pack: Pack,
    texts: HashMap<String, String>,
    kit_tables: HashMap<String, DB>,
    script_values: Option<Vec<(String, ScriptValue)>>,
}

impl TestFiles {

    /// Returns the files of a pack.
    pub(crate) fn new(mut pack: Pack) -> Self {
        let mut texts = HashMap::new();
        for file in pack.files_by_type_mut(&[FileType::Loc]) {
            if let Ok(Some(RFileDecoded::Loc(loc))) = file.decode(&None, false, true) {
                texts.extend(loc.data().iter().map(|row| (row[0].data_to_string().into_owned(), row[1].data_to_string().into_owned())));
            }
        }
        Self { pack, texts, kit_tables: HashMap::new(), script_values: None }
    }

    /// Returns the files of a game, with the tables only its Assembly Kit has. `kit` is the kit's `raw_data` folder.
    pub(crate) fn from_game(game: &GameInfo, game_path: &Path, kit: &Path, schema: &Schema) -> Self {
        let packs = game.ca_packs_paths(game_path).unwrap();
        let mut files = Self::new(Pack::read_and_merge(&packs, game, true, true, false).unwrap());
        for table in RawTable::read_all(&kit.join("db"), *game.raw_db_version(), &[]).unwrap() {
            let file_name = table.definition.as_ref().and_then(|definition| definition.name.clone()).unwrap();
            let name = format!("{}_tables", file_name.trim_end_matches(".xml"));
            let definition = schema.definitions().get(&name).and_then(|definitions| definitions.first());
            files.kit_tables.insert(name, table.to_db(definition).unwrap());
        }
        files
    }

    /// Sets the victory objectives of a campaign, from the Assembly Kit, and the values its scripts save.
    pub(crate) fn set_campaign(&mut self, kit: &Path, campaign: &str, script_values: Vec<(String, ScriptValue)>) {
        let path = kit.join("EmpireDesignData").join("campaigns").join(campaign).join("victory_objectives.txt");
        if let Ok(bytes) = std::fs::read(path) {
            let mut file = RFile::new_from_vec(&bytes, FileType::Text, 0, VICTORY_OBJECTIVES_PATH);
            file.guess_file_type().unwrap();
            self.pack.insert(file).unwrap();
        }
        self.script_values = Some(script_values);
    }
}

impl StartposFiles for TestFiles {
    fn bytes(&self, path: &str) -> Result<Vec<u8>> {
        let file = self.pack.file(path, true).ok_or_else(|| RLibError::FileNotFound(path.to_owned()))?;
        file.clone().encode(&None, false, false, true)?.ok_or_else(|| RLibError::FileNotFound(path.to_owned()))
    }

    fn table(&self, table: &str, extra: &Option<DecodeableExtraData>) -> Result<Vec<DB>> {
        let folder = format!("db/{table}/");
        let mut files = self.pack.files().iter().filter(|(path, _)| path.starts_with(&folder)).collect::<Vec<_>>();
        files.sort_by_key(|(path, _)| *path);
        let mut fragments = vec![];
        for (_, file) in files {
            fragments.extend(decoded_db(file, extra)?);
        }
        if fragments.is_empty() {
            fragments.extend(self.kit_tables.get(table).cloned());
        }
        Ok(fragments)
    }

    fn text(&self, key: &str) -> Option<String> {
        self.texts.get(key).cloned()
    }

    fn text_keys(&self, prefix: &str) -> HashSet<String> {
        self.texts.iter().filter(|(_, text)| !text.is_empty()).filter_map(|(key, _)| key.strip_prefix(prefix).map(str::to_owned)).collect()
    }

    fn script_values(&self, _campaign: &str) -> Option<Vec<(String, ScriptValue)>> {
        self.script_values.clone()
    }
}

/// Returns the path of a file of the startpos test data folder.
pub(crate) fn test_data_path(file_name: &str) -> PathBuf {
    let folder = std::env::var(TEST_DATA_VAR).unwrap_or_else(|_| panic!("set {TEST_DATA_VAR} to run this test"));
    PathBuf::from(folder).join(file_name)
}

/// Decodes an ESF file of the startpos test data folder.
pub(crate) fn test_data_esf(file_name: &str) -> ESF {
    let mut reader = BufReader::new(File::open(test_data_path(file_name)).unwrap());
    ESF::decode(&mut reader, &None).unwrap()
}

/// Returns the game-built startpos of the test data, decoded once for every test.
pub(crate) fn test_startpos() -> &'static ESF {
    static STARTPOS: OnceLock<ESF> = OnceLock::new();
    STARTPOS.get_or_init(|| test_data_esf("startpos.esf"))
}

/// Returns the region of each cell of the test data's campaign map, read once for every test.
pub(crate) fn test_region_map() -> &'static RegionMap {
    static MAP: OnceLock<RegionMap> = OnceLock::new();
    MAP.get_or_init(|| RegionMap::from_map_data(&test_data_esf("map_data.esf")).unwrap())
}

/// Returns the tables of the test data packs (`data.pack`, then `main_attila.pack`), decoded once for every test.
pub(crate) fn test_data_tables() -> &'static StartposTables {
    static TABLES: OnceLock<StartposTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let schema = Schema::load(&test_data_path("schema.ron"), None).unwrap();
        let games = SupportedGames::default();
        let game = games.game(KEY_ATTILA).unwrap();
        let mut extra = DecodeableExtraData::default();
        extra.set_schema(Some(&schema));
        let extra = Some(extra);

        let mut tables = StartposTables::new();
        for pack_name in ["data.pack", "main_attila.pack"] {
            let mut pack = Pack::read_and_merge(&[test_data_path(pack_name)], game, true, false, false).unwrap();
            let paths = pack.files().keys()
                .filter(|path| STARTPOS_TABLES.iter().chain(&EXTRACTION_TABLES).any(|table| path.starts_with(&format!("db/{table}_tables/"))))
                .cloned()
                .collect::<Vec<_>>();
            for path in paths {
                let file = pack.file_mut(&path, false).unwrap();
                file.decode(&extra, true, false).unwrap();
                if let Ok(RFileDecoded::DB(db)) = file.decoded() {
                    tables.add_db(db).unwrap();
                }
            }
        }

        // The tables without rows aren't in the packs.
        for table in STARTPOS_TABLES {
            if tables.table(table).is_err() {
                tables.add_rows::<&str>(table, &[], &[]).unwrap();
            }
        }
        add_optional_columns(&mut tables);
        tables
    })
}

/// Returns the `WORLD` record of a startpos.
pub(crate) fn world(startpos: &ESF) -> &RecordNode {
    ["CAMPAIGN_ENV", "CAMPAIGN_MODEL", "WORLD"].iter()
        .try_fold(as_record(startpos.root_node()).unwrap(), |record, name| child_record(record, name))
        .unwrap()
}

/// Returns the records of an array record (one per group, the group's first record), in order.
pub(crate) fn array_items<'a>(array: &'a RecordNode, item: &'a str) -> Vec<&'a RecordNode> {
    array.children().iter()
        .filter_map(|group| group.iter().filter_map(as_record).find(|record| record.name() == item))
        .collect()
}

/// Returns the factions of a startpos `WORLD`, in order.
pub(crate) fn world_factions(world: &RecordNode) -> Vec<&RecordNode> {
    child_record(world, "FACTION_ARRAY").map(|array| array_items(array, "FACTION")).unwrap_or_default()
}

/// Returns the child at a position of a record's first group (`#n` in the research notes).
pub(crate) fn field(record: &RecordNode, position: usize) -> &NodeType {
    &record.children()[0][position]
}

/// Returns the string at a position of a record's first group.
pub(crate) fn field_str(record: &RecordNode, position: usize) -> &str {
    match field(record, position) {
        NodeType::Ascii(value) | NodeType::Utf16(value) => value,
        other => panic!("not a string: {other:?}"),
    }
}

/// Returns the regions of a startpos `WORLD`, in order.
pub(crate) fn world_regions(world: &RecordNode) -> Vec<&RecordNode> {
    child_record(world, "REGION_MANAGER")
        .and_then(|manager| child_record(manager, "REGIONS_ARRAY"))
        .map(|array| array_items(array, "REGION"))
        .unwrap_or_default()
}

/// Returns the unsigned number at a position of a record's first group.
pub(crate) fn field_u32(record: &RecordNode, position: usize) -> u32 {
    as_u32(field(record, position)).unwrap_or_else(|| panic!("not a number: {:?}", field(record, position)))
}

/// Returns the unit keys of every force of a startpos `WORLD`, by force id.
pub(crate) fn force_units(world: &RecordNode) -> HashMap<u32, Vec<String>> {
    let mut forces = HashMap::new();
    for faction in world_factions(world) {
        let Some(armies) = child_record(faction, "ARMY_ARRAY") else { continue };
        for force in array_items(armies, "MILITARY_FORCE") {
            let units = child_record(force, "UNIT_CONTAINER")
                .and_then(|container| child_record(container, "UNITS_ARRAY"))
                .map(|array| array_items(array, "UNIT"))
                .unwrap_or_default()
                .into_iter()
                .filter_map(|unit| child_record(unit, "UNIT_RECORD_KEY").map(|key| field_str(key, 0).to_owned()))
                .collect();
            forces.insert(field_u32(force, 0), units);
        }
    }
    forces
}

/// Matches and totals of each field, by `path:field`.
#[derive(Debug, Default)]
pub(crate) struct Report {
    fields: BTreeMap<String, (usize, usize)>,

    /// Leaves out the localised texts (UTF-16 leaves), for game-built startposes in another language than the
    /// localisation the test reads.
    pub(crate) ignore_localised: bool,
}

impl Report {

    /// Counts a comparison of a field.
    pub(crate) fn count(&mut self, field: String, matches: bool) {
        let entry = self.fields.entry(field).or_default();
        entry.0 += usize::from(matches);
        entry.1 += 1;
    }

    /// Returns the matches and the total over every field.
    pub(crate) fn totals(&self) -> (usize, usize) {
        self.fields.values().fold((0, 0), |(matches, total), (field_matches, field_total)| (matches + field_matches, total + field_total))
    }

    /// Returns the fields with mismatches, leaving out the given ones.
    pub(crate) fn mismatches_except(&self, ignored: &[&str]) -> Vec<&str> {
        self.fields.iter()
            .filter(|(field, (matches, total))| matches < total && !ignored.contains(&field.as_str()))
            .map(|(field, _)| field.as_str())
            .collect()
    }

    /// Returns the fields with mismatches, worst first, as text.
    pub(crate) fn worst(&self, count: usize) -> String {
        let mut fields = self.fields.iter().filter(|(_, (matches, total))| matches < total).collect::<Vec<_>>();
        fields.sort_by_key(|(_, (matches, total))| std::cmp::Reverse(total - matches));
        fields.iter().take(count).map(|(field, (matches, total))| format!("{matches}/{total} {field}")).collect::<Vec<_>>().join("\n")
    }
}

/// Kinds of identity keys of an array group, tried in order until one is unique on both sides.
#[derive(Debug, Clone, Copy)]
pub(crate) enum KeyKind {

    /// The group's first string, or its first record's first string.
    String,

    /// The group's first two leaves (ids, or the cell of cell lists, which the game stores in hash order).
    Leaves,
}

/// Returns an identity key of an array group.
pub(crate) fn group_key(group: &[NodeType], kind: KeyKind) -> Option<String> {
    match kind {
        KeyKind::String => group.iter().find_map(|node| match node {
            NodeType::Ascii(value) | NodeType::Utf16(value) => Some(value.to_owned()),
            _ => None,
        }).or_else(|| group.iter().find_map(|node| match node {
            NodeType::Record(record) => record.children().first().and_then(|first| group_key(first, KeyKind::String)),
            _ => None,
        })),
        KeyKind::Leaves => {
            let leaves = group.iter().filter(|node| !matches!(node, NodeType::Record(_))).take(2).collect::<Vec<_>>();
            match leaves.as_slice() {
                [] => group.iter().find_map(|node| match node {
                    NodeType::Record(record) => record.children().first().and_then(|first| group_key(first, KeyKind::Leaves)),
                    _ => None,
                }),
                leaves => Some(format!("{leaves:?}")),
            }
        },
    }
}

/// Pairs the groups of two records: single groups together, by the first kind of key unique on both sides, by
/// position otherwise.
pub(crate) fn pair_groups<'a>(ours: &'a [Vec<NodeType>], theirs: &'a [Vec<NodeType>]) -> Vec<(Option<&'a [NodeType]>, &'a [NodeType])> {
    if let ([our_group], [their_group]) = (ours, theirs) {
        return vec![(Some(our_group.as_slice()), their_group.as_slice())];
    }
    for kind in [KeyKind::String, KeyKind::Leaves] {
        let keys = |groups: &'a [Vec<NodeType>]| groups.iter().map(|group| group_key(group, kind)).collect::<Option<Vec<_>>>();
        if let (Some(our_keys), Some(their_keys)) = (keys(ours), keys(theirs)) {
            let ours_by_key = our_keys.iter().zip(ours).map(|(key, group)| (key.as_str(), group.as_slice())).collect::<HashMap<_, _>>();
            let unique = ours_by_key.len() == ours.len() && their_keys.iter().collect::<std::collections::HashSet<_>>().len() == theirs.len();
            if unique {
                return their_keys.iter().zip(theirs).map(|(key, group)| (ours_by_key.get(key.as_str()).copied(), group.as_slice())).collect();
            }
        }
    }
    theirs.iter().enumerate().map(|(index, group)| (ours.get(index).map(Vec::as_slice), group.as_slice())).collect()
}

/// Compares a written record with a game-built one, adding every field to the report.
pub(crate) fn compare(layout: &StartposLayout, ours: &RecordNode, theirs: &RecordNode, path: &str, report: &mut Report) {
    let Some(record_layout) = layout.record(path) else {
        report.count(format!("{path}:<no layout>"), false);
        return;
    };

    for (our_group, their_group) in pair_groups(ours.children(), theirs.children()) {
        let Some(our_group) = our_group else {
            for _ in 0..leaf_count(their_group) {
                report.count(format!("{path}:<missing group>"), false);
            }
            continue;
        };

        if record_layout.free_form() {
            report.count(format!("{path}:<children>"), our_group == their_group);
            continue;
        }

        let fields = |group: &'_ [NodeType]| -> HashMap<String, NodeType> {
            record_layout.match_children(group).map(|slots| slots.into_iter().map(|(slot, node)| (slot.id().to_owned(), node.clone())).collect()).unwrap_or_default()
        };
        let (our_fields, their_fields) = (fields(our_group), fields(their_group));
        let (our_list, their_list) = (list_items(ours.name(), our_group), list_items(theirs.name(), their_group));
        if !(our_list.is_empty() && their_list.is_empty()) {
            report.count(format!("{path}:<list>"), our_list == their_list);
        }
        let (our_ids, their_ids) = (id_lists(ours.name(), our_group), id_lists(theirs.name(), their_group));
        if our_ids.iter().chain(&their_ids).any(|ids| !ids.is_empty()) {
            report.count(format!("{path}:<ids>"), our_ids == their_ids);
        }

        for slot in record_layout.slots() {
            let id = slot.id().to_owned();
            match (our_fields.get(&id), their_fields.get(&id)) {
                (Some(NodeType::Record(our_child)), Some(NodeType::Record(their_child))) => compare(layout, our_child, their_child, &child_path(path, &id), report),
                (None, Some(NodeType::Record(their_child))) => {
                    for _ in 0..their_child.children().iter().map(|group| leaf_count(group)).sum::<usize>().max(1) {
                        report.count(format!("{path}:{id}<missing>"), false);
                    }
                },
                (_, Some(NodeType::Utf16(_))) if report.ignore_localised => {},
                (ours, Some(theirs)) => report.count(format!("{path}:{id}"), ours.is_some_and(|ours| same_leaf(ours, theirs))),
                (Some(_), None) => report.count(format!("{path}:{id}<extra>"), false),
                (None, None) => {},
            }
        }
    }
}

/// Counts the leaves under each record path of a record (occurrences of a path add up).
fn leaves_by_path(record: &RecordNode, path: &str, counts: &mut HashMap<String, usize>) {
    for node in record.children().iter().flatten() {
        match node {
            NodeType::Record(child) => leaves_by_path(child, &format!("{path}/{}", child.name()), counts),
            _ => *counts.entry(path.to_owned()).or_default() += 1,
        }
    }
}

/// Returns the record paths with leaves in the game's record and none in ours: records the writer leaves out or
/// empty. Paths starting with one of `known` are expected to be empty.
pub(crate) fn missing_records(ours: &RecordNode, theirs: &RecordNode, path: &str, known: &[&str]) -> Vec<String> {
    let (mut our_counts, mut their_counts) = (HashMap::new(), HashMap::new());
    leaves_by_path(ours, path, &mut our_counts);
    leaves_by_path(theirs, path, &mut their_counts);
    let mut missing = their_counts.keys()
        .filter(|path| !our_counts.contains_key(*path) && !known.iter().any(|known| path.starts_with(known)))
        .cloned()
        .collect::<Vec<_>>();
    missing.sort();
    missing
}

/// Returns if two leaves are equal. Floats only need to be close: the game's float rounding isn't always
/// reproducible (trade spline points are off by one ulp in 10% of the cases).
pub(crate) fn same_leaf(ours: &NodeType, theirs: &NodeType) -> bool {
    let close = |ours: f32, theirs: f32| (ours - theirs).abs() <= FLOAT_TOLERANCE * theirs.abs().max(1.0);
    match (ours, theirs) {
        (NodeType::F32(ours), NodeType::F32(theirs)) => close(*ours.value(), *theirs.value()) && ours.optimized() == theirs.optimized(),
        (NodeType::Coord2d(ours), NodeType::Coord2d(theirs)) => close(*ours.x(), *theirs.x()) && close(*ours.y(), *theirs.y()),
        (NodeType::F32Array(ours), NodeType::F32Array(theirs)) => ours.len() == theirs.len() && ours.iter().zip(theirs).all(|(ours, theirs)| close(*ours, *theirs)),
        _ => ours == theirs,
    }
}

/// Returns the number of leaves in a group and everything under it.
pub(crate) fn leaf_count(group: &[NodeType]) -> usize {
    group.iter().map(|node| match node {
        NodeType::Record(record) => record.children().iter().map(|group| leaf_count(group)).sum(),
        _ => 1,
    }).sum()
}

