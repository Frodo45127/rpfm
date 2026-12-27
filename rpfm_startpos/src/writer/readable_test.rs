//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

use super::*;

/// Returns a startpos with a single record in its root.
fn startpos(name: &str, flags: RecordNodeFlags, groups: Vec<Vec<NodeType>>) -> ESF {
    let record = |name: &str, flags, groups| {
        let mut record = RecordNode::default();
        record.set_name(name.to_owned());
        record.set_record_flags(flags | RecordNodeFlags::IS_RECORD_NODE);
        record.set_children(groups);
        NodeType::Record(Box::new(record))
    };
    let mut esf = ESF::default();
    esf.set_root_node(record("ROOT", RecordNodeFlags::empty(), vec![vec![record(name, flags, groups)]]));
    esf
}

/// Returns a text field.
fn ascii(value: &str) -> NodeType {
    NodeType::Ascii(value.to_owned())
}

#[test]
fn test_items_without_children_are_not_readable() {
    let array = |groups| startpos("ITEMS", RecordNodeFlags::HAS_NESTED_BLOCKS, groups);

    assert!(check_readable(&array(vec![])).is_ok());
    assert!(check_readable(&array(vec![vec![ascii("a")]])).is_ok());
    assert!(check_readable(&array(vec![vec![ascii("a")], vec![]])).unwrap_err().to_string().contains("ROOT/ITEMS"));
}

#[test]
fn test_only_empty_localisation_keys_have_a_text() {
    let localisation = |fields| startpos(LOCALISATION_RECORD, RecordNodeFlags::empty(), vec![fields]);
    let text = || NodeType::Utf16(String::new());

    assert!(check_readable(&localisation(vec![ascii("key")])).is_ok());
    assert!(check_readable(&localisation(vec![ascii(""), text()])).is_ok());
    assert!(check_readable(&localisation(vec![ascii("")])).is_err());
    assert!(check_readable(&localisation(vec![ascii("key"), text()])).is_err());
}
