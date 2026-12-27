//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use std::io::Cursor;

use crate::files::{Decodeable, Encodeable};

use super::*;

/// Tests that string arrays survive a CAAB round-trip, including empty ones and ones followed by more nodes.
#[test]
fn test_encode_caab_string_arrays() {
    let mut root = RecordNode::default();
    root.set_name("ROOT".to_owned());
    root.set_record_flags(RecordNodeFlags::IS_RECORD_NODE);
    root.set_children(vec![vec![
        NodeType::Utf16Array(vec![]),
        NodeType::Utf16Array(vec!["first".to_owned(), "second".to_owned()]),
        NodeType::AsciiArray(vec!["third".to_owned()]),
        NodeType::Ascii("after".to_owned()),
    ]]);
    let mut data = ESF::default();
    data.set_signature(ESFSignature::CAAB);
    data.set_root_node(NodeType::Record(Box::new(root)));

    let mut encoded = vec![];
    data.encode(&mut encoded, &None).unwrap();
    let decoded = ESF::decode(&mut Cursor::new(encoded), &None).unwrap();

    assert_eq!(decoded.root_node(), data.root_node());
}

/// Tests that empty optimized arrays are saved as plain arrays, the way the games save every empty array.
#[test]
fn test_encode_caab_empty_optimized_arrays() {
    let mut u32_array = VecU32Node::default();
    u32_array.set_optimized(true);
    let mut i32_array = VecI32Node::default();
    i32_array.set_optimized(true);

    let mut root = RecordNode::default();
    root.set_name("ROOT".to_owned());
    root.set_record_flags(RecordNodeFlags::IS_RECORD_NODE);
    root.set_children(vec![vec![NodeType::U32Array(u32_array), NodeType::I32Array(i32_array), NodeType::Ascii("after".to_owned())]]);
    let mut data = ESF::default();
    data.set_signature(ESFSignature::CAAB);
    data.set_root_node(NodeType::Record(Box::new(root)));

    let mut encoded = vec![];
    data.encode(&mut encoded, &None).unwrap();
    let decoded = ESF::decode(&mut Cursor::new(encoded), &None).unwrap();

    let NodeType::Record(root) = decoded.root_node() else { panic!("the root isn't a record") };
    assert_eq!(root.children()[0], vec![
        NodeType::U32Array(VecU32Node::default()),
        NodeType::I32Array(VecI32Node::default()),
        NodeType::Ascii("after".to_owned()),
    ]);
}

/// Tests that records keep their names and versions when these don't fit in the two-byte record header.
#[test]
fn test_encode_caab_records_that_need_the_long_header() {
    let record = |name: String, version: u8, children: Vec<NodeType>| {
        let mut record = RecordNode::default();
        record.set_name(name);
        record.set_version(version);
        record.set_record_flags(RecordNodeFlags::IS_RECORD_NODE);
        record.set_children(vec![children]);
        NodeType::Record(Box::new(record))
    };

    // The root takes the first name, so the children go up to index 600.
    let children = (1..=600).map(|index| record(format!("RECORD_{index}"), 0, vec![])).chain([record("LATE_VERSION".to_owned(), 16, vec![])]).collect();
    let mut data = ESF::default();
    data.set_signature(ESFSignature::CAAB);
    data.set_root_node(record("ROOT".to_owned(), 0, children));

    let mut encoded = vec![];
    data.encode(&mut encoded, &None).unwrap();
    let decoded = ESF::decode(&mut Cursor::new(encoded), &None).unwrap();

    let headers = |esf: &ESF| {
        let NodeType::Record(root) = esf.root_node() else { panic!("the root isn't a record") };
        root.children()[0].iter().map(|node| {
            let NodeType::Record(child) = node else { panic!("a child isn't a record") };
            (child.name().to_owned(), *child.version(), child.record_flags().contains(RecordNodeFlags::HAS_NON_OPTIMIZED_INFO))
        }).collect::<Vec<_>>()
    };
    let decoded = headers(&decoded);
    assert_eq!(decoded.iter().map(|(name, version, _)| (name, version)).collect::<Vec<_>>(), headers(&data).iter().map(|(name, version, _)| (name, version)).collect::<Vec<_>>());
    assert_eq!(decoded.iter().map(|(_, _, long)| *long).collect::<Vec<_>>(), (1..=601).map(|index| index > 511).collect::<Vec<_>>());
}
