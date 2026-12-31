//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Trait categories (Thrones of Britannia only).
//!
//! Each trait has a category, its `character_traits.icon`. A character is of the `trait_categories` category whose traits
//! add up to the most levels, not counting the inactive ones; of the category it has a trait of first, if several do.
//! It gets the category's effect bundle. Verified on Thrones' campaign: the 19 characters with a category, and the 88
//! with traits of inactive categories only.

use std::collections::HashMap;

use rpfm_lib::error::Result;

use crate::tables::StartposTables;

#[cfg(test)] #[path = "traits_test.rs"] mod traits_test;

/// What the tables say about trait categories.
#[derive(Debug, Clone, Default)]
pub struct TraitCategories {

    /// Category of each trait.
    categories: HashMap<String, String>,

    /// Effect bundle of each active category.
    bundles: HashMap<String, String>,

    /// Level of each trait at a number of points.
    levels: HashMap<(String, i64), i64>,
}

impl TraitCategories {

    /// Reads the categories from the tables.
    ///
    /// # Errors
    ///
    /// Returns an error if a table or column is missing.
    pub fn new(tables: &StartposTables) -> Result<Self> {
        let mut bundles = HashMap::new();
        for row in tables.table("trait_categories")?.rows() {
            let bundle = row.str("bundle")?;
            if !row.bool("inactive")? && !bundle.is_empty() {
                bundles.insert(row.str("category")?.into_owned(), bundle.into_owned());
            }
        }
        let mut categories = HashMap::new();
        for row in tables.table("character_traits")?.rows() {
            categories.insert(row.str("key")?.into_owned(), row.str("icon")?.into_owned());
        }
        let mut levels = HashMap::new();
        for row in tables.table("character_trait_levels")?.rows() {
            levels.insert((row.str("trait")?.into_owned(), row.int("threshold_points")?), row.int("level")?);
        }
        Ok(Self { categories, bundles, levels })
    }

    /// Returns the category of a character and its effect bundle, if it has traits of an active one.
    ///
    /// # Arguments
    ///
    /// * `traits` - Key and points of the character's traits, in the order it lists them.
    pub fn category_of(&self, traits: &[(String, i64)]) -> Option<(&str, &str)> {
        let mut totals: Vec<(&str, &str, i64)> = vec![];
        for (key, points) in traits {
            let Some((category, bundle)) = self.categories.get(key).and_then(|category| self.bundles.get_key_value(category)) else { continue };
            let level = self.levels.get(&(key.to_owned(), *points)).copied().unwrap_or_default();
            match totals.iter_mut().find(|(listed, ..)| listed == category) {
                Some((.., total)) => *total += level,
                None => totals.push((category, bundle, level)),
            }
        }

        // The last of the highest ones, from the end: the first listed.
        totals.into_iter().rev().max_by_key(|(.., total)| *total).map(|(category, bundle, _)| (category, bundle))
    }
}
