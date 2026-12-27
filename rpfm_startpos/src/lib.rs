//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Generation of campaign startpos files (`startpos.esf`) without the game.
//!
//! The game builds a startpos by creating a new campaign from the `start_pos_*` tables, the DB and the campaign
//! map files, running its normal campaign initialisation, and saving the result with its save game code. This
//! module reproduces that process piece by piece, so startpos generation can report clear errors instead of
//! failing silently inside the game.
//!
//! Each submodule builds one part of the startpos and is verified against startposes built by the game
//! (Attila's main campaign for now). Parts not covered yet are listed in each submodule's docs.
//!
//! The game's files come through [`generator::StartposFiles`], so programs can use the crate with their own way of
//! loading them. RPFM's is `rpfm_extensions::startpos`.
//!
//! # Submodules
//!
//! - [`coords`]: coordinate systems of the campaign map (world, raw map units, hex cells).
//! - [`extract`]: extraction of the `start_pos_*` tables from a startpos, the inverse of the build.
//! - [`generator`]: generation of a campaign's startpos from a pack and the game's files.
//! - [`validation`]: validation of the tables a startpos is built from.
//! - [`trade`]: the trade network (`CAMPAIGN_TRADE_MANAGER` splines and routes), from `trade_routes.ptd`.
//! - [`settlements`]: settlement layouts (slots and sprawl cells of each region).
//! - [`split`]: splitting of the `start_pos_*` tables by campaign, as BOB does.
//! - [`layout`]: record layouts used to write startposes.
//! - [`missions`]: mission scripts and the victory objectives they define.
//! - [`region_map`]: the region of each cell of the campaign map.
//! - [`tables`]: access to the database tables the build reads.
//! - [`vision`]: vision areas (line of sight and shroud) and their quad tree encoding.
//! - [`world`]: the world stage (factions, characters, armies, regions, provinces and seas).
//! - [`writer`]: the writer of whole startposes.

pub mod cai;
pub mod coords;
mod esf_nav;
pub mod extract;
pub mod generator;
pub mod layout;
pub mod missions;
pub mod region_map;
pub mod settlements;
pub mod split;
pub mod tables;
pub mod trade;
pub mod validation;
pub mod vision;
pub mod world;
pub mod writer;

#[cfg(test)] mod startpos_test;
