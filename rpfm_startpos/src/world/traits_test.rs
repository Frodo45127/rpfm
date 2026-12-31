//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Tests of the trait categories.

use super::*;
use crate::world::world_test::add_table;

/// Returns the categories of a few traits: two active categories, and an inactive one.
fn categories() -> TraitCategories {
    let mut tables = StartposTables::new();
    add_table(&mut tables, "trait_categories", &["category", "bundle", "inactive"], &[
        &["heroic", "bundle_heroic", "false"],
        &["wise", "bundle_wise", "false"],
        &["personality", "bundle_personality", "true"],
    ]);
    add_table(&mut tables, "character_traits", &["key", "icon"], &[
        &["brave", "heroic"],
        &["learned", "wise"],
        &["funny", "personality"],
    ]);
    add_table(&mut tables, "character_trait_levels", &["trait", "threshold_points", "level"], &[
        &["brave", "2", "1"],
        &["brave", "4", "2"],
        &["learned", "2", "1"],
        &["funny", "1", "1"],
    ]);
    TraitCategories::new(&tables).unwrap()
}

/// Returns the category of a character with some traits.
fn category(traits: &[(&str, i64)]) -> Option<String> {
    let traits = traits.iter().map(|(key, points)| ((*key).to_owned(), *points)).collect::<Vec<_>>();
    categories().category_of(&traits).map(|(category, _)| category.to_owned())
}

#[test]
fn test_the_category_with_the_most_levels_wins() {
    assert_eq!(category(&[("learned", 2), ("brave", 4)]), Some("heroic".to_owned()));
}

#[test]
fn test_the_first_listed_category_wins_ties() {
    assert_eq!(category(&[("learned", 2), ("brave", 2)]), Some("wise".to_owned()));
    assert_eq!(category(&[("brave", 2), ("learned", 2)]), Some("heroic".to_owned()));
}

#[test]
fn test_inactive_categories_do_not_count() {
    assert_eq!(category(&[("funny", 1)]), None);
}
