//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for the XML reader.

use super::*;

#[test]
fn test_parse_elements_text() {
    let xml = "<values>\r\n\t<value>dry</value><!-- a <comment> -->\r\n\t<value>snow &amp;<!-- another --> ice</value>\r\n\t<value/>\r\n</values>";
    let (elements, roots) = parse_elements(xml).unwrap();

    let values = &elements[roots[0]];
    let texts = values.children.iter().map(|&index| elements[index].text.as_str()).collect::<Vec<_>>();
    assert_eq!(texts, ["dry", "snow & ice", ""]);
    assert_eq!(values.text, "\r\n\t\r\n\t\r\n\t\r\n");
}
