//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use rpfm_lib::files::esf::{BoolNode, U32Node, VecU32Node};

use super::*;
use crate::startpos_test::test_startpos;

/// Builds a record from its name, flags and groups.
fn record(name: &str, flags: RecordNodeFlags, groups: Vec<Vec<NodeType>>) -> NodeType {
    let mut record = RecordNode::default();
    record.set_name(name.to_owned());
    record.set_version(1);
    record.set_record_flags(flags | RecordNodeFlags::IS_RECORD_NODE);
    record.set_children(groups);
    NodeType::Record(Box::new(record))
}

/// An `ITEM` record: a leaf, a record `A`, a leaf, an optional `OPT` record, a second `A` and a last leaf.
fn item(first: u16, with_optional: bool, last: u8) -> NodeType {
    let mut group = vec![NodeType::U16(first), record("A", RecordNodeFlags::empty(), vec![vec![NodeType::U8(9)]]), NodeType::U8(2)];
    if with_optional {
        group.push(record("OPT", RecordNodeFlags::empty(), vec![vec![]]));
    }
    group.push(record("A", RecordNodeFlags::empty(), vec![vec![NodeType::U8(9)]]));
    group.push(NodeType::U8(last));
    record("ITEM", RecordNodeFlags::empty(), vec![group])
}

/// A small startpos: a root with two leaves and an array of three items.
fn sample() -> ESF {
    let items = [(1, false, 3), (1, true, 3), (5, false, 4)].iter()
        .map(|&(first, optional, last)| vec![NodeType::Ascii(format!("key_{first}")), item(first, optional, last)])
        .collect();
    let root = record("ROOT", RecordNodeFlags::empty(), vec![vec![NodeType::U16(7), NodeType::Ascii("a".to_owned()), record("ITEMS", RecordNodeFlags::HAS_NESTED_BLOCKS, items)]]);
    let mut esf = ESF::default();
    esf.set_root_node(root);
    esf
}

/// Returns the slots of a path as (name or key, optional) pairs.
fn slot_names(layout: &StartposLayout, path: &str) -> Vec<(String, bool)> {
    layout.record(path).unwrap().slots().iter().map(|slot| match slot {
        Slot::Leaf { name, optional, .. } => (name.to_owned(), *optional),
        Slot::Record { key, optional, .. } => (key.to_owned(), *optional),
    }).collect()
}

#[test]
fn test_extraction_aligns_optional_records() {
    let layout = StartposLayout::from_esf(&sample()).unwrap();

    assert!(layout.record("ROOT/ITEMS").unwrap().array());
    assert_eq!(slot_names(&layout, "ROOT/ITEMS/ITEM"), vec![
        ("^+1".to_owned(), false),
        ("A".to_owned(), false),
        ("A+1".to_owned(), false),
        ("OPT".to_owned(), true),
        ("A@2".to_owned(), false),
        ("A@2+1".to_owned(), false),
    ]);
}

#[test]
fn test_defaults_are_the_most_common_values() {
    let layout = StartposLayout::from_esf(&sample()).unwrap();

    let defaults = layout.record("ROOT/ITEMS/ITEM").unwrap().slots().iter()
        .filter_map(|slot| match slot { Slot::Leaf { default, .. } => Some(default.clone()), Slot::Record { .. } => None })
        .collect::<Vec<_>>();

    assert_eq!(defaults, vec![NodeType::U16(1), NodeType::U8(2), NodeType::U8(3)]);
}

#[test]
fn test_builder_sets_fields_and_optional_records() {
    let layout = StartposLayout::from_esf(&sample()).unwrap();

    let mut builder = layout.builder("ROOT/ITEMS/ITEM").unwrap();
    builder.group().unwrap()
        .set_u32("^+1", 5).unwrap()
        .set_u32("A@2+1", 4).unwrap();
    let built = builder.build().unwrap();

    assert_eq!(NodeType::Record(Box::new(built)), item(5, false, 4));
    assert!(layout.builder("ROOT/ITEMS/ITEM").unwrap().group().unwrap().set_str("^+1", "text").is_err());
    assert!(layout.builder("ROOT/ITEMS/ITEM").unwrap().group().unwrap().set_record("A", None).is_err());
}

#[test]
fn test_reader_names_the_children_of_each_group() {
    let layout = StartposLayout::from_esf(&sample()).unwrap();
    let NodeType::Record(item) = item(5, true, 4) else { unreachable!() };

    let groups = layout.read("ROOT/ITEMS/ITEM", &item).unwrap();

    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].u32("^+1"), groups[0].u32("A@2+1")), (Some(5), Some(4)));
    assert!(groups[0].record("OPT").is_some());
    assert!(groups[0].u32("A").is_none());
    assert!(layout.read("ROOT/MISSING", &item).is_err());
}

#[test]
fn test_arrays_start_empty() {
    let layout = StartposLayout::from_esf(&sample()).unwrap();

    let mut items = layout.builder("ROOT/ITEMS").unwrap();
    assert!(items.group().is_err());
    items.push_group().unwrap().set_str("^+1", "key_x").unwrap();

    assert_eq!(items.build().unwrap().children().len(), 1);
}

#[test]
fn test_items_of_arrays_only_seen_empty_are_left_out() {
    let mut array = RecordNode::default();
    array.set_name("EMPTY".to_owned());
    array.set_record_flags(RecordNodeFlags::IS_RECORD_NODE | RecordNodeFlags::HAS_NESTED_BLOCKS);
    let mut root = RecordNode::default();
    root.set_name("ROOT".to_owned());
    root.set_record_flags(RecordNodeFlags::IS_RECORD_NODE);
    root.set_children(vec![vec![NodeType::Record(Box::new(array))]]);
    let mut esf = ESF::default();
    esf.set_root_node(NodeType::Record(Box::new(root)));
    let layout = StartposLayout::from_esf(&esf).unwrap();

    let mut items = layout.builder("ROOT/EMPTY").unwrap();
    items.push_group().unwrap().set_i32("^+1", 5).unwrap();

    assert!(items.build().unwrap().children().is_empty());
}

#[test]
fn test_optional_leaves() {
    let short_item = record("ITEM", RecordNodeFlags::empty(), vec![vec![NodeType::U16(1), NodeType::U8(2)]]);
    let long_item = record("ITEM", RecordNodeFlags::empty(), vec![vec![NodeType::U16(1), NodeType::Ascii("extra".to_owned()), NodeType::U8(2)]]);
    let items = vec![vec![short_item.clone()], vec![short_item.clone()], vec![long_item]];
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::empty(), vec![vec![record("ITEMS", RecordNodeFlags::HAS_NESTED_BLOCKS, items)]]));
    let layout = StartposLayout::from_esf(&esf).unwrap();

    assert_eq!(slot_names(&layout, "ROOT/ITEMS/ITEM"), vec![("^+1".to_owned(), false), ("^+2".to_owned(), true), ("^+3".to_owned(), false)]);
    assert_eq!(NodeType::Record(Box::new(layout.default_record("ROOT/ITEMS/ITEM").unwrap())), short_item);

    let mut builder = layout.builder("ROOT/ITEMS/ITEM").unwrap();
    builder.group().unwrap().set_str("^+2", "set").unwrap().unset("^+2").unwrap();
    assert!(builder.group().unwrap().unset("^+1").is_err());
}

/// Rebuilds a record from the layout, setting every leaf by name and every child record recursively.
fn rebuild(layout: &StartposLayout, record: &RecordNode, path: &str) -> RecordNode {
    let record_layout = layout.record(path).unwrap_or_else(|| panic!("no layout for {path}"));
    let mut builder = layout.builder(path).unwrap();

    for (index, group) in record.children().iter().enumerate() {
        let target = if record_layout.array() { builder.push_group().unwrap() } else { assert_eq!(index, 0); builder.group().unwrap() };

        // Clear the optional slots first: only the ones in this instance come back.
        for slot in record_layout.slots() {
            match slot {
                Slot::Record { key, optional: true, .. } => { target.set_record(key, None).unwrap(); },
                Slot::Leaf { name, optional: true, .. } => { target.unset(name).unwrap(); },
                _ => {},
            }
        }

        if record_layout.free_form() {
            for (key, node) in group_tokens(group) {
                match (key, node) {
                    (Some(key), NodeType::Record(child)) => { target.push_child(NodeType::Record(Box::new(rebuild(layout, child, &child_path(path, &key))))).unwrap(); },
                    (_, leaf) => { target.push_child(leaf.clone()).unwrap(); },
                }
            }
            continue;
        }

        let slots = record_layout.match_children(group).unwrap_or_else(|| panic!("{path}: a group doesn't fit the layout"));
        let items = list_items(record.name(), group).into_iter().map(|(text, number)| (text.to_owned(), number)).collect::<Vec<_>>();
        target.set_list(&items).unwrap();
        for (field, ids) in ID_LIST_COUNT_FIELDS.into_iter().zip(id_lists(record.name(), group)) {
            target.set_id_list(field, &ids).unwrap();
        }
        for (slot, node) in slots {
            match (node, slot) {
                (NodeType::Record(child), Slot::Record { key, .. }) => { target.set_record(key, Some(rebuild(layout, child, &child_path(path, key)))).unwrap(); },
                (leaf, Slot::Leaf { name, .. }) => { target.set(name, leaf.clone()).unwrap(); },
                _ => panic!("{path}: a child matched a slot of another kind"),
            }
        }
    }

    builder.build().unwrap()
}

/// Returns a startpos with a character for each list of skills, whose details end with the same fields.
fn characters_with_skills(lists: &[&[(&str, u32)]]) -> ESF {
    let characters = lists.iter().map(|skills| {
        let mut group = vec![record("GENERAL_BODYGUARD_DETAILS", RecordNodeFlags::empty(), vec![vec![]])];
        group.extend((1..LIST_COUNT_OFFSET).map(|_| NodeType::Bool(BoolNode::default())));
        group.push(NodeType::U32(compact_u32(skills.len() as u32)));
        group.extend(skills.iter().flat_map(|(skill, level)| [NodeType::Ascii(skill.to_string()), NodeType::U32(compact_u32(*level))]));
        group.extend([NodeType::U32(compact_u32(7)), NodeType::Ascii("category".to_owned())]);
        vec![record("CHARACTER_DETAILS", RecordNodeFlags::empty(), vec![group])]
    }).collect();
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::HAS_NESTED_BLOCKS, characters));
    esf
}

#[test]
fn test_counted_lists_take_any_number_of_items() {
    let one = StartposLayout::from_esf(&characters_with_skills(&[&[("a", 1)], &[("b", 1)]])).unwrap();
    let startpos = characters_with_skills(&[&[], &[("a", 1), ("b", 2), ("c", 3)], &[("a", 1)]]);
    let layout = StartposLayout::from_esf(&startpos).unwrap();

    // The number of items a layout has seen changes neither its fields nor what it can read and write.
    let path = "ROOT/CHARACTER_DETAILS";
    assert_eq!(slot_names(&layout, path), slot_names(&one, path));
    assert!(layout.record(path).unwrap().has_slot("GENERAL_BODYGUARD_DETAILS+13"));
    let NodeType::Record(root) = startpos.root_node() else { unreachable!() };
    for node in root.children().iter().flatten() {
        let NodeType::Record(character) = node else { unreachable!() };
        assert_eq!(one.read_single(path, character).unwrap().str("GENERAL_BODYGUARD_DETAILS+13"), Some("category"));
        assert_eq!(rebuild(&one, character, path), **character);
    }

    let empty = one.default_record(path).unwrap();
    assert!(list_items(empty.name(), &empty.children()[0]).is_empty());
    assert_eq!(one.read_single(path, &empty).unwrap().u32(LIST_COUNT_FIELD), Some(0));
}

/// Returns a startpos with a faction for each pair of id lists at its end.
fn factions_with_ids(factions: &[[&[u32]; 2]]) -> ESF {
    let factions = factions.iter().map(|lists| {
        let mut group = (0..4).map(|_| record("CAMPAIGN_LOCALISATION", RecordNodeFlags::empty(), vec![vec![]])).collect::<Vec<_>>();
        group.extend((0..4).map(|_| NodeType::U32(compact_u32(0))));
        for ids in lists {
            group.push(NodeType::U32(compact_u32(ids.len() as u32)));
            group.extend(ids.iter().map(|id| NodeType::U32(compact_u32(*id))));
        }
        group.push(NodeType::U32(compact_u32(0)));
        vec![record("FACTION", RecordNodeFlags::empty(), vec![group])]
    }).collect();
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::HAS_NESTED_BLOCKS, factions));
    esf
}

#[test]
fn test_factions_end_with_any_number_of_ids() {
    let empty = StartposLayout::from_esf(&factions_with_ids(&[[&[], &[]]])).unwrap();
    let startpos = factions_with_ids(&[[&[2], &[12, 14, 15]], [&[3], &[]], [&[], &[]]]);
    let layout = StartposLayout::from_esf(&startpos).unwrap();

    let path = "ROOT/FACTION";
    assert_eq!(slot_names(&layout, path), slot_names(&empty, path));
    let NodeType::Record(root) = startpos.root_node() else { unreachable!() };
    for node in root.children().iter().flatten() {
        let NodeType::Record(faction) = node else { unreachable!() };
        assert_eq!(rebuild(&empty, faction, path), **faction);
    }
    assert_eq!(id_lists("FACTION", &empty.default_record(path).unwrap().children()[0]), [vec![], vec![]] as [Vec<u32>; 2]);
}

#[test]
#[ignore = "needs the game data, see startpos_test.rs"]
fn test_layout_rebuilds_the_game_startpos() {
    let startpos = test_startpos();
    let layout = StartposLayout::from_esf(startpos).unwrap();

    let NodeType::Record(root) = startpos.root_node() else { panic!("the root isn't a record") };
    let rebuilt = rebuild(&layout, root, root.name());
    assert!(rebuilt == **root, "the rebuilt startpos differs from the original");

    let path = std::env::temp_dir().join("rpfm_startpos_layout_test.ron");
    layout.save(&path).unwrap();
    let loaded = StartposLayout::load(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(loaded, layout);
}

#[test]
fn test_long_records_are_free_form() {
    let long = record("LIST", RecordNodeFlags::empty(), vec![(0..=MAX_LAYOUT_SLOTS as u16).map(NodeType::U16).collect()]);
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::empty(), vec![vec![long.clone()]]));
    let layout = StartposLayout::from_esf(&esf).unwrap();

    assert!(layout.record("ROOT/LIST").unwrap().free_form());
    assert!(layout.record("ROOT/LIST").unwrap().slots().is_empty());

    let mut builder = layout.builder("ROOT/LIST").unwrap();
    for value in 0..=MAX_LAYOUT_SLOTS as u16 {
        builder.group().unwrap().push_child(NodeType::U16(value)).unwrap();
    }
    assert_eq!(NodeType::Record(Box::new(builder.build().unwrap())), long);
    assert!(layout.builder("ROOT").unwrap().group().unwrap().push_child(NodeType::U8(1)).is_err());
}

#[test]
fn test_repeated_records_keep_their_contents_by_slot() {
    let numbered = |value: u8| record("STANCE", RecordNodeFlags::empty(), vec![vec![NodeType::U8(value)]]);
    let manager = record("MANAGER", RecordNodeFlags::empty(), vec![vec![numbered(0), numbered(1), numbered(2)]]);
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::empty(), vec![vec![manager.clone(), manager.clone()]]));
    let layout = StartposLayout::from_esf(&esf).unwrap();

    assert_eq!(NodeType::Record(Box::new(layout.default_record("ROOT/MANAGER").unwrap())), manager);

    // The first occurrence matches the path's default, so it doesn't need its own.
    let defaults = layout.record("ROOT/MANAGER").unwrap().slots().iter()
        .map(|slot| matches!(slot, Slot::Record { default: Some(_), .. }))
        .collect::<Vec<_>>();
    assert_eq!(defaults, vec![false, true, true]);
}

#[test]
fn test_variant_arrays_keep_defaults_by_type() {
    let desire = |code: u32, value: u8| vec![
        NodeType::U32({ let mut node = U32Node::default(); node.set_value(code); node }),
        record("CAI_BDI_COMPONENT", RecordNodeFlags::empty(), vec![vec![NodeType::U8(value), NodeType::U8(value + 1), NodeType::U8(value + 2)]]),
    ];
    let pool = record("CAI_BDI_POOL_DESIRES", RecordNodeFlags::HAS_NESTED_BLOCKS, vec![desire(1, 5), desire(1, 5), desire(2, 7), desire(2, 7), desire(2, 7)]);
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::empty(), vec![vec![pool]]));
    let layout = StartposLayout::from_esf(&esf).unwrap();

    let mut builder = layout.builder("ROOT/CAI_BDI_POOL_DESIRES").unwrap();
    builder.push_group().unwrap();
    builder.push_variant(1).unwrap();
    let built = builder.build().unwrap();

    assert_eq!(built.children(), &vec![desire(2, 7), desire(1, 5)]);
    assert!(layout.builder("ROOT/CAI_BDI_POOL_DESIRES").unwrap().push_variant(3).is_err());
}

#[test]
fn test_slot_defaults_drop_long_arrays() {
    let long = NodeType::U32Array({ let mut node = VecU32Node::default(); node.set_value((0..=MAX_DEFAULT_ARRAY_LEN as u32).collect()); node });
    let analyser = record("ANALYSER", RecordNodeFlags::empty(), vec![vec![long, NodeType::U8(3)]]);
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::empty(), vec![vec![analyser]]));
    let layout = StartposLayout::from_esf(&esf).unwrap();

    let built = layout.default_record("ROOT").unwrap();
    let NodeType::Record(analyser) = &built.children()[0][0] else { panic!("not a record") };
    assert_eq!(analyser.children()[0], vec![NodeType::U32Array(VecU32Node::default()), NodeType::U8(3)]);
}

/// Returns the layout of a startpos whose root holds one record with the given leaves.
fn layout_with_child(name: &str, leaves: Vec<NodeType>) -> StartposLayout {
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::IS_RECORD_NODE, vec![vec![record(name, RecordNodeFlags::IS_RECORD_NODE, vec![leaves])]]));
    StartposLayout::from_esf(&esf).unwrap()
}

#[test]
fn test_fallback_adds_missing_records_and_slots_only() {
    let fallback = layout_with_child("A", vec![NodeType::U16(2), NodeType::U16(3)]).with_fallback(&layout_with_child("B", vec![NodeType::U16(4)]));
    let layout = layout_with_child("A", vec![NodeType::U16(1)]).with_fallback(&fallback);

    // Own slots keep their defaults, and slots only the fallback has start out of the record.
    assert_eq!(layout.default_record("ROOT/A").unwrap().children(), &vec![vec![NodeType::U16(1)]]);
    assert!(layout.record("ROOT/B").is_some());

    let mut builder = layout.builder("ROOT/A").unwrap();
    builder.group().unwrap().set("^+2", NodeType::U16(5)).unwrap();
    assert_eq!(builder.build().unwrap().children(), &vec![vec![NodeType::U16(1), NodeType::U16(5)]]);
}

