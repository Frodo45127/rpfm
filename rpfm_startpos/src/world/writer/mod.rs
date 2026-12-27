//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Writer of the `WORLD` record of a startpos.
//!
//! The writer first plans the world (the order and runtime id of every object), then writes each record from its
//! layout, filling the values the world generators compute. Runtime ids use one counter per kind of object, as the
//! game looks them up in separate registries.
//!
//! # Submodules
//!
//! - [`armies`]: the forces of each faction.
//! - [`characters`]: the characters of each faction.
//! - [`factions`]: the `FACTION` records.
//! - [`forces`]: the plan of the characters and forces.
//! - [`government`]: the plan of the government posts.
//! - [`provinces`]: the provinces and the sea regions.
//! - [`regions`]: the `REGION` records and their settlements.
//! - [`sight`]: the vision of regions, settlements and forces, and the factions' shroud.

use std::collections::{HashMap, HashSet};

use rpfm_lib::error::{RLibError, Result};
use rpfm_lib::files::esf::RecordNode;

use self::armies::ArmyWriter;
use self::characters::CharacterWriter;
use self::factions::FactionContext;
use self::forces::ForcePlan;
use self::government::PostPlan;
use self::sight::SightPlan;
use super::{CampaignIndex, CharacterEntry, FactionEntry, RegionEntry};
use super::diplomacy::Diplomacy;
use crate::layout::{child_path, RecordBuilder, StartposLayout};
use crate::region_map::RegionMap;
use crate::settlements::SettlementLayout;
use crate::tables::{Row, StartposTables};

pub mod armies;
pub mod characters;
pub(crate) mod effect_bundles;
pub mod factions;
pub mod forces;
pub mod government;
pub mod provinces;
pub mod regions;
pub mod sight;
pub mod slaves;
pub mod spying;

#[cfg(test)] pub(crate) mod writer_test;

/// Path of the `WORLD` record.
pub const WORLD_PATH: &str = "CAMPAIGN_STARTPOS/CAMPAIGN_ENV/CAMPAIGN_MODEL/WORLD";

/// Columns of `start_pos_horde_details` with building levels.
pub(crate) const HORDE_BUILDING_COLUMNS: [&str; 11] = [
    "primary_building", "secondary_building_1", "secondary_building_2", "secondary_building_3", "secondary_building_4",
    "secondary_building_5", "secondary_building_6", "secondary_building_7", "secondary_building_8",
    "secondary_building_9", "secondary_building_10",
];

/// Runtime id of the rebel faction. Real factions are numbered from the next one, in startpos order.
pub const REBEL_FACTION_ID: u32 = 1;

//---------------------------------------------------------------------------//
//                              Types
//---------------------------------------------------------------------------//

/// What the world writer needs.
#[derive(Debug, Clone, Copy)]
pub struct WorldInputs<'a> {

    /// Tables of the game and the campaign.
    pub tables: &'a StartposTables,

    /// The campaign's startpos rows.
    pub index: &'a CampaignIndex,

    /// Record layouts of the game.
    pub layout: &'a StartposLayout,

    /// Settlement layouts of the campaign map (walls only for major settlements).
    pub settlements: &'a [SettlementLayout],

    /// Region of each cell of the campaign map.
    pub region_map: &'a RegionMap,

    /// `start_pos_characters` ids of the characters with a `legacy_override` text (a localised column, so it comes
    /// from the campaign's localisation).
    pub legacy_overrides: &'a HashSet<String>,

    /// (owner, partner) of the trade routes of the starting agreements, or `None` to trade on every agreement. The
    /// game drops the agreements whose capitals have no route between them.
    pub trading: Option<&'a HashSet<(String, String)>>,

    /// Key of the game, for the values only some games store (see the writers that read it).
    pub game: &'a str,
}

/// Order and runtime ids of the objects of the world.
#[derive(Debug, Clone, Default)]
pub struct WorldPlan<'a> {

    /// Factions, in startpos order.
    factions: Vec<&'a FactionEntry>,

    /// Runtime ids of the factions, by key.
    faction_ids: HashMap<String, u32>,

    /// Regions, in startpos order (table order: the game uses a hash order).
    regions: Vec<&'a RegionEntry>,

    /// Runtime ids of the regions, by key.
    region_ids: HashMap<String, u32>,

    /// Order of the living characters of some factions, by faction key. Factions without one put their leader
    /// first, then the others in table order.
    character_orders: HashMap<String, Vec<&'a CharacterEntry>>,
}

//---------------------------------------------------------------------------//
//                              Implementations
//---------------------------------------------------------------------------//

/// Writes the `WORLD` record of a campaign.
///
/// # Arguments
///
/// * `inputs` - Tables, startpos rows and layouts.
///
/// # Errors
///
/// Returns an error if a table, column or layout is missing.
pub fn write_world(inputs: &WorldInputs) -> Result<RecordNode> {
    write_world_with_plan(inputs, &WorldPlan::new(inputs.index))
}

/// Writes the `WORLD` record of a campaign with a given plan.
///
/// # Arguments
///
/// * `inputs` - Tables, startpos rows and layouts.
/// * `plan` - Order and runtime ids of the world's objects.
///
/// # Errors
///
/// Returns an error if a table, column or layout is missing.
pub fn write_world_with_plan<'a>(inputs: &WorldInputs<'a>, plan: &WorldPlan<'a>) -> Result<RecordNode> {
    let forces = ForcePlan::new(inputs.tables, inputs.index, plan)?;
    let residences = regions::settlement_residences(inputs, plan)?;

    let posts = PostPlan::new(inputs, plan)?;
    let sight = SightPlan::new(inputs, plan);
    let characters = CharacterWriter::new(inputs, plan, &forces, &posts, &sight)?;
    let provinces = provinces::write_province_and_sea_managers(inputs, plan, &sight)?;
    let armies = ArmyWriter::new(inputs, &forces, &characters, &residences, provinces.next_recruitment)?;
    let levy_pools = factions::plan_levy_pools(inputs, plan, &provinces.province_ids, provinces.next_pool)?;
    let diplomacy = Diplomacy::new(inputs.tables, inputs.index, inputs.region_map, inputs.trading)?;
    let context = FactionContext { armies: &armies, characters: &characters, posts: &posts, levy_pools: &levy_pools, diplomacy: &diplomacy, sight: &sight };

    let mut world = inputs.layout.builder(WORLD_PATH)?;
    world.group()?
        .set_record("FACTION_ARRAY", Some(factions::write_faction_array(inputs, plan, &context)?))?
        .set_record("REBEL_FACTION", Some(factions::write_rebel_faction(inputs.layout, plan)?))?
        .set_record("REGION_MANAGER", Some(regions::write_region_manager(inputs, plan, &forces, &sight)?))?
        .set_record("PROVINCE_MANAGER", Some(provinces.provinces))?
        .set_record("SEA_REGION_MANAGER", Some(provinces.seas))?
        .set_record("FAMILY_TREE", Some(characters.write_family_tree()?))?
        .set_record("SLAVES", Some(slaves::write_slaves(inputs, plan)?))?
        .set_record("SPYING_ARRAY", Some(spying::write_spying_array(inputs, plan)?))?;
    world.build()
}

impl<'a> WorldPlan<'a> {

    /// Plans the world of a campaign: factions in startpos order, regions in table order.
    pub fn new(index: &'a CampaignIndex) -> Self {
        Self::with_orders(index.factions_in_startpos_order(), index.regions().iter().collect())
    }

    /// Plans the world of a campaign with the given object orders, for example the ones of a game-built startpos.
    ///
    /// # Arguments
    ///
    /// * `factions` - Factions, in the order of their runtime ids.
    /// * `regions` - Regions, in the order of their runtime ids.
    pub fn with_orders(factions: Vec<&'a FactionEntry>, regions: Vec<&'a RegionEntry>) -> Self {
        let faction_ids = factions.iter().zip(REBEL_FACTION_ID + 1..).map(|(faction, id)| (faction.key().to_owned(), id)).collect();
        let region_ids = regions.iter().zip(1..).map(|(region, id)| (region.key().to_owned(), id)).collect();
        Self { factions, faction_ids, regions, region_ids, character_orders: HashMap::new() }
    }

    /// Sets the order of a faction's living characters, for example the one of a game-built startpos. Living
    /// characters left out of it go after it, in table order.
    ///
    /// # Arguments
    ///
    /// * `faction` - Faction key.
    /// * `characters` - The faction's characters, in the order of their runtime ids.
    pub fn set_character_order(&mut self, faction: &str, characters: Vec<&'a CharacterEntry>) {
        self.character_orders.insert(faction.to_owned(), characters);
    }

    /// Returns the order set for a faction's living characters, if any.
    pub fn character_order(&self, faction: &str) -> Option<&[&'a CharacterEntry]> {
        self.character_orders.get(faction).map(Vec::as_slice)
    }

    /// Returns the factions, in startpos order.
    pub fn factions(&self) -> &[&'a FactionEntry] {
        &self.factions
    }

    /// Returns the regions, in startpos order.
    pub fn regions(&self) -> &[&'a RegionEntry] {
        &self.regions
    }

    /// Returns the runtime id of a region.
    pub fn region_id(&self, region: &str) -> Option<u32> {
        self.region_ids.get(region).copied()
    }

    /// Returns the runtime id of a faction.
    pub fn faction_id(&self, faction: &str) -> Option<u32> {
        self.faction_ids.get(faction).copied()
    }
}

/// Writes a localisation key (`CAMPAIGN_LOCALISATION`). The game reads a literal text after an empty key and only
/// then, so an empty key without it breaks the reading of everything after it.
///
/// # Errors
///
/// Returns an error if the layout lacks the record.
pub(crate) fn write_localisation(layout: &StartposLayout, parent: &str, key: &str) -> Result<RecordNode> {
    let mut record = child(layout, parent, "CAMPAIGN_LOCALISATION")?;
    let group = record.group()?.set_str("^+1", key)?;
    if key.is_empty() {
        group.set_str("^+2", "")?;
    } else {
        group.unset("^+2")?;
    }
    record.build()
}

/// Starts building a child record from its parent's path and its key.
pub(crate) fn child<'a>(layout: &'a StartposLayout, parent: &str, key: &str) -> Result<RecordBuilder<'a>> {
    layout.builder(&child_path(parent, key))
}

/// Returns the `start_pos_factions` row of a faction of the campaign.
pub(crate) fn start_pos_faction_row<'a>(tables: &'a StartposTables, faction: &FactionEntry) -> Result<Row<'a>> {
    for row in tables.table("start_pos_factions")?.rows() {
        if row.str("ID")? == *faction.id() {
            return Ok(row);
        }
    }
    Err(RLibError::StartposInvalidValue("start_pos_factions".to_owned(), "ID".to_owned(), faction.id().to_owned()))
}

/// Returns the `start_pos_horde_details` rows of the campaign's characters.
pub(crate) fn horde_details<'a>(inputs: &WorldInputs<'a>) -> Result<Vec<Row<'a>>> {
    let characters = inputs.index.characters().iter().map(|character| character.id().as_str()).collect::<HashSet<_>>();
    let mut rows = vec![];
    for row in inputs.tables.table("start_pos_horde_details")?.rows() {
        if characters.contains(row.str("general")?.as_ref()) {
            rows.push(row);
        }
    }
    Ok(rows)
}

/// Returns the current value of an id counter, and advances it.
pub(crate) fn next_id(counter: &mut u32) -> u32 {
    let id = *counter;
    *counter += 1;
    id
}
