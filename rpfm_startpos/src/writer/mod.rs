//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Writer of whole startposes (`CAMPAIGN_STARTPOS`): the world, and the records around it.
//!
//! Records without a generator yet keep the values of their layouts.
//!
//! The AI's history (`CAMPAIGN_MODEL/CAI_HISTORY`) is left out. CA's startposes (Attila, Thrones, Rome 2) have one,
//! a log of the AI's first decisions, but no retail game writes or reads it: their `empire.retail.dll` don't even
//! have its record names, and startposes built with the retail game, like The Dawnless Days', don't have it.

use std::collections::HashMap;

use rpfm_lib::error::Result;
use rpfm_lib::files::esf::{BoolNode, Coordinates2DNode, ESF, F32Node, I32Node, NodeType, RecordNode, U32Node, VecU32Node};

use super::cai::world::{CaiContext, CaiInputs};
use super::cai::world_view::international_routes;
use super::generator::ScriptValue;
use super::layout::{COMPACT_I32, MAX_COMPACT_U32};
use super::missions::VictoryObjectives;
use super::trade::TradeNetwork;
use super::world::calendar::Calendar;
use super::world::writer::forces::ForcePlan;
use super::world::writer::{write_world_with_plan, WorldInputs, WorldPlan};
use self::dynamic_resources::DynamicResourcesInputs;

mod counters;
mod diplomacy;
mod dynamic_resources;
mod header;
mod international_routes;
mod map_data;
mod preopen;
pub mod readable;
mod script_variables;
mod trade;
pub(crate) mod victory;

#[cfg(test)] pub(crate) mod writer_test;

/// Path of the root record.
pub const ROOT_PATH: &str = "CAMPAIGN_STARTPOS";

/// Path of the campaign environment.
pub const ENV_PATH: &str = "CAMPAIGN_STARTPOS/CAMPAIGN_ENV";

/// Path of the campaign model.
pub const MODEL_PATH: &str = "CAMPAIGN_STARTPOS/CAMPAIGN_ENV/CAMPAIGN_MODEL";

/// The AI's history, which only CA's internal builds write (see the module docs).
pub(crate) const AI_HISTORY: &str = "CAI_HISTORY";

//---------------------------------------------------------------------------//
//                              Types
//---------------------------------------------------------------------------//

/// What a startpos is built from.
#[derive(Clone, Copy)]
pub struct StartposInputs<'a> {

    /// Inputs of the world: tables, startpos rows, layouts and map data.
    pub world: &'a WorldInputs<'a>,

    /// Trade network of the campaign map.
    pub trade_network: &'a TradeNetwork,

    /// Victory objectives of the campaign (its `victory_objectives.txt`).
    pub victory_objectives: &'a [VictoryObjectives],

    /// Decoded `map_data.esf` of the campaign map.
    pub map_data: &'a ESF,

    /// Decoded `hlp_data.esf` of the campaign map.
    pub hlp_data: &'a ESF,

    /// Decoded `dynamic_resources.esf` of the campaign map.
    pub dynamic_resources: &'a ESF,

    /// Key of the game, which numbers some records its own way (see [`victory`]).
    pub game: &'a str,

    /// Campaign key.
    pub campaign: &'a str,

    /// Campaign map key.
    pub map: &'a str,

    /// Localised name of the season the campaign starts in.
    pub season_name: &'a str,

    /// Localised screen names of the factions and names of the characters, by localisation key.
    pub texts: &'a HashMap<String, String>,

    /// RGB colours of the campaign map's region lookup image, by palette index.
    pub region_palette: &'a [[u8; 3]],

    /// Values the campaign's scripts save when the game builds the startpos, in order, or `None` if they couldn't run.
    pub script_variables: Option<&'a [(String, ScriptValue)]>,
}

//---------------------------------------------------------------------------//
//                              Implementations
//---------------------------------------------------------------------------//

/// Writes the startpos of a campaign.
///
/// # Arguments
///
/// * `inputs` - Tables, startpos rows, layouts and map data.
/// * `plan` - Order and runtime ids of the world's objects.
///
/// # Errors
///
/// Returns an error if a table, column or layout is missing.
pub fn write_startpos<'a>(inputs: &StartposInputs<'a>, plan: &WorldPlan<'a>) -> Result<ESF> {
    let world = inputs.world;
    let layout = world.layout;

    let calendar = Calendar::new(world.tables, inputs.campaign)?;
    let trading = international_routes::trading_factions(world.tables, world.index, plan, inputs.trade_network)?;
    let world_record = write_world_with_plan(&WorldInputs { trading: Some(&trading), ..*world }, plan)?;
    let estates = header::estates_by_owner(&world_record);
    let trade_manager = trade::write_trade_manager(layout, world.tables, world.index, plan, inputs.trade_network)?;
    let cai_inputs = CaiInputs {
        tables: world.tables,
        index: world.index,
        layout,
        world: &world_record,
        map_data: inputs.map_data,
        hlp_data: inputs.hlp_data,
        trade_splines: inputs.trade_network.splines().len(),
        trade_routes: &international_routes(layout, &trade_manager)?,
        campaign: inputs.campaign,
    };
    let cai_context = CaiContext::new(&cai_inputs)?;
    let cai = cai_context.write_interface(&cai_inputs)?;
    let campaign_director = cai_context.write_campaign_director(layout)?;
    let index_tables = counters::write_index_tables(layout, &[&world_record, &trade_manager])?;

    let dynamic_resources_inputs = DynamicResourcesInputs { layout, tables: world.tables, index: world.index, plan, map_data: inputs.map_data, dynamic_resources: inputs.dynamic_resources };

    let mut model = layout.builder(MODEL_PATH)?;
    model.group()?
        .set_record("WORLD", Some(world_record))?
        .set_record("CAI_INTERFACE", Some(cai))?
        .set_record("CAMPAIGN_DIRECTOR", Some(campaign_director))?
        .set_record("CAMPAIGN_COMMAND_QUEUE_INDEX_TABLES", Some(index_tables))?
        .set_record("CAMPAIGN_TRADE_MANAGER", Some(trade_manager))?
        .set_record("DIPLOMACY_MANAGER", Some(diplomacy::write_diplomacy_manager(layout, plan)?))?
        .set_record("CAMPAIGN_CALENDAR", Some(header::write_calendar(layout, &calendar)?))?
        .set_record("CAMPAIGN_MAP_DATA", Some(map_data::write_map_data(world, plan, inputs.map)?))?
        .set_record("DYNAMIC_RESOURCES_MANAGER", Some(dynamic_resources::write_dynamic_resources_manager(&dynamic_resources_inputs)?))?
        .set_record("EPISODIC_RESTRICTIONS", Some(script_variables::write_episodic_restrictions(layout, inputs.script_variables)?))?;

    let mut model = model.build()?;
    remove_child_record(&mut model, AI_HISTORY);
    let mut env = layout.builder(ENV_PATH)?;
    env.group()?
        .set_record("CAMPAIGN_SETUP", Some(preopen::write_campaign_setup(layout, plan, inputs.campaign)?))?
        .set_record("CAMPAIGN_SETUP_LOCAL", Some(header::write_setup_local(layout, plan)?))?
        .set_record("CAMPAIGN_MODEL", Some(model))?;

    let forces = ForcePlan::new(world.tables, world.index, plan)?;
    let mut root = layout.builder(ROOT_PATH)?;
    root.group()?
        .set_record("SAVE_GAME_HEADER", Some(header::write_save_game_header(inputs, plan, &forces, &calendar, &estates)?))?
        .set_record("CAMPAIGN_PREOPEN_MAP_INFO", Some(preopen::write_preopen_map_info(inputs, plan, &forces, &calendar)?))?
        .set_record("CAMPAIGN_ENV", Some(env.build()?))?;

    let mut startpos = ESF::default();
    startpos.set_root_node(NodeType::Record(Box::new(root.build()?)));
    Ok(startpos)
}

/// Removes the child records with a name from every group of a record.
fn remove_child_record(record: &mut RecordNode, name: &str) {
    for group in record.children_mut() {
        group.retain(|node| !matches!(node, NodeType::Record(child) if child.name() == name));
    }
}

/// Returns a boolean leaf, with the compact encoding the game uses for them.
pub(super) fn bool_node(value: bool) -> NodeType {
    let mut node = BoolNode::default();
    node.set_value(value);
    node.set_optimized(true);
    NodeType::Bool(node)
}

/// Returns an unsigned leaf, compact when the value fits.
pub(super) fn u32_node(value: u32) -> NodeType {
    let mut node = U32Node::default();
    node.set_value(value);
    node.set_optimized(value <= MAX_COMPACT_U32);
    NodeType::U32(node)
}

/// Returns an unsigned array leaf, compact when it has values and every one fits.
pub(super) fn u32s_node(values: Vec<u32>) -> NodeType {
    let mut node = VecU32Node::default();
    let optimized = !values.is_empty() && values.iter().all(|value| *value <= MAX_COMPACT_U32);
    node.set_value(values);
    node.set_optimized(optimized);
    NodeType::U32Array(node)
}

/// Returns a signed leaf, compact when the value fits.
pub(super) fn i32_node(value: i32) -> NodeType {
    let mut node = I32Node::default();
    node.set_value(value);
    node.set_optimized(COMPACT_I32.contains(&value));
    NodeType::I32(node)
}

/// Returns a float leaf, compact when it's zero.
pub(super) fn f32_node(value: f32) -> NodeType {
    let mut node = F32Node::default();
    node.set_value(value);
    node.set_optimized(value == 0.0);
    NodeType::F32(node)
}

/// Returns a `Coord2d` leaf.
pub(super) fn coordinates_node(x: f32, y: f32) -> NodeType {
    let mut node = Coordinates2DNode::default();
    node.set_x(x);
    node.set_y(y);
    NodeType::Coord2d(node)
}
