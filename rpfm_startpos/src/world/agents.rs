//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Agent data of characters and factions: abilities (`CHARACTER_DETAILS/AGENT_ABILITIES`), attributes
//! (`AGENT_ATTRIBUTES`), skill sets and starting skills (`CAMPAIGN_SKILLS`) and the agent types of the recruitment
//! pools (`FACTION/CHARACTER_RECRUITMENT_POOL_MANAGER`).
//!
//! Verified on Attila's main campaign for every living character and every faction. The game stores the
//! recruitment pools in hash order.

use std::collections::HashMap;

use rpfm_lib::error::Result;

use super::{CampaignIndex, FactionEntry};
use crate::tables::{Row, StartposTables};

#[cfg(test)] #[path = "agents_test.rs"] mod agents_test;

/// Agent abilities, in the order the startpos stores them.
pub const ABILITIES: [&str; 9] = [
    "command_force",
    "assist_army",
    "assist_province",
    "hinder_army",
    "hinder_character",
    "hinder_agent",
    "hinder_province",
    "hinder_settlement",
    "passive_ability",
];

/// Agent attributes, in the order the startpos stores them.
pub const ATTRIBUTES: [&str; 3] = ["subterfuge", "zeal", "authority"];

//---------------------------------------------------------------------------//
//                              Implementations
//---------------------------------------------------------------------------//

/// Returns which abilities an agent type has, in [`ABILITIES`] order (`agent_to_agent_abilities`).
///
/// # Arguments
///
/// * `tables` - Tables with `agent_to_agent_abilities`.
/// * `agent` - Agent type.
///
/// # Errors
///
/// Returns an error if a table or column is missing.
pub fn agent_abilities(tables: &StartposTables, agent: &str) -> Result<[bool; ABILITIES.len()]> {
    let mut abilities = [false; ABILITIES.len()];
    for row in tables.table("agent_to_agent_abilities")?.rows() {
        if row.str("agent")? == agent {
            let ability = row.str("ability")?;
            if let Some(index) = ABILITIES.iter().position(|known| *known == ability) {
                abilities[index] = true;
            }
        }
    }
    Ok(abilities)
}

/// Returns the starting attributes of an agent type, in [`ATTRIBUTES`] order (`agent_to_agent_attributes`, 0 when
/// the agent has no row for an attribute).
///
/// # Arguments
///
/// * `tables` - Tables with `agent_to_agent_attributes`.
/// * `agent` - Agent type.
///
/// # Errors
///
/// Returns an error if a table or column is missing.
pub fn agent_attributes(tables: &StartposTables, agent: &str) -> Result<[i64; ATTRIBUTES.len()]> {
    let mut attributes = [0; ATTRIBUTES.len()];
    for row in tables.table("agent_to_agent_attributes")?.rows() {
        if row.str("agent")? == agent {
            let attribute = row.str("attribute")?;
            if let Some(index) = ATTRIBUTES.iter().position(|known| *known == attribute) {
                attributes[index] = row.int("default_value")?;
            }
        }
    }
    Ok(attributes)
}

/// Returns the skill set of a character: the `character_skill_node_sets` row for its agent type and faction, else its
/// subculture, else every faction.
///
/// # Arguments
///
/// * `tables` - Tables with `character_skill_node_sets`.
/// * `index` - The campaign's startpos rows.
/// * `agent` - Agent type.
/// * `faction` - The character's faction.
///
/// # Returns
///
/// The skill set key, or `None` if there isn't one (colonels).
///
/// # Errors
///
/// Returns an error if a table or column is missing.
pub fn skill_set(tables: &StartposTables, index: &CampaignIndex, agent: &str, faction: &FactionEntry) -> Result<Option<String>> {
    best_skill_set(tables, index, faction, |row| Ok(row.str("agent_key")? == agent))
}

/// Returns the wanted `character_skill_node_sets` row that fits a faction best: its own, else its subculture's, else
/// every faction's.
///
/// # Errors
///
/// Returns an error if a table or column is missing.
pub(crate) fn best_skill_set(tables: &StartposTables, index: &CampaignIndex, faction: &FactionEntry, wanted: impl Fn(&Row) -> Result<bool>) -> Result<Option<String>> {

    // Best match: 0 for the faction's own set, 1 for its subculture's, 2 for a set of every faction.
    let mut best: Option<(u8, String)> = None;
    for row in tables.table("character_skill_node_sets")?.rows() {
        let campaign = row.str("campaign_key")?;
        let (row_faction, row_subculture) = (row.str("faction_key")?, row.str("subculture")?);
        if !wanted(&row)? || !(campaign.is_empty() || campaign == *index.campaign()) {
            continue;
        }
        let rank = match (row_faction.is_empty(), row_subculture.is_empty()) {
            (false, _) if row_faction == *faction.key() && (row_subculture.is_empty() || row_subculture == *faction.subculture()) => 0,
            (true, false) if row_subculture == *faction.subculture() => 1,
            (true, true) => 2,
            _ => continue,
        };
        if best.as_ref().is_none_or(|(best_rank, _)| rank < *best_rank) {
            best = Some((rank, row.str("key")?.into_owned()));
        }
    }
    Ok(best.map(|(_, key)| key))
}

/// Returns the rank and skill points of a character with some experience: how many of its agent type's
/// `character_experience_skill_tiers` thresholds the experience reaches, and their skill points. Verified on
/// Thrones' campaign: 512 of 512 characters.
///
/// # Errors
///
/// Returns an error if a table or column is missing.
pub fn experience_rank(tables: &StartposTables, index: &CampaignIndex, agent: &str, experience: i64) -> Result<(u32, u32)> {
    let (mut rank, mut points) = (0, 0);
    for row in tables.table("character_experience_skill_tiers")?.rows() {
        let campaign = row.str("optional_campaign_key")?;
        if row.str("agent_key")? == agent && !row.bool("for_army")? && !row.bool("for_navy")?
            && (campaign.is_empty() || campaign == *index.campaign())
            && row.int("experience_threshold")? <= experience {
            rank += 1;
            points += u32::try_from(row.int("skill_points")?).unwrap_or_default();
        }
    }
    Ok((rank, points))
}

/// A skill a character starts with: a node of its skill set with points on creation.
#[derive(Debug, Clone, PartialEq)]
pub struct StartingSkill {

    /// Skill key.
    pub skill: String,

    /// Tier of the node in the skill set.
    pub tier: u32,

    /// Indent of the node in the skill set.
    pub indent: f32,

    /// Points the skill starts with.
    pub points: u32,
}

/// Returns the skills a character starts with: the nodes of its skill set with points on creation, by tier.
///
/// # Arguments
///
/// * `tables` - Tables with `character_skill_nodes`.
/// * `index` - The campaign's startpos rows.
/// * `skill_set` - The character's skill set.
/// * `faction` - The character's faction.
///
/// # Errors
///
/// Returns an error if a table or column is missing.
pub fn starting_skills(tables: &StartposTables, index: &CampaignIndex, skill_set: &str, faction: &FactionEntry) -> Result<Vec<StartingSkill>> {
    let mut skills = vec![];
    for row in tables.table("character_skill_nodes")?.rows() {
        let points = row.int("points_on_creation")?;
        if points <= 0 || row.str("character_skill_node_set_key")? != skill_set {
            continue;
        }
        let (campaign, row_faction, subculture) = (row.str("campaign_key")?, row.str("faction_key")?, row.str("subculture")?);
        if (campaign.is_empty() || campaign == *index.campaign())
            && (row_faction.is_empty() || row_faction == *faction.key())
            && (subculture.is_empty() || subculture == *faction.subculture()) {
            skills.push(StartingSkill {
                skill: row.str("character_skill_key")?.into_owned(),
                tier: row.f32("tier")? as u32,
                indent: row.f32("indent")?,
                points: u32::try_from(points).unwrap_or_default(),
            });
        }
    }
    skills.sort_by_key(|skill| skill.tier);
    Ok(skills)
}

/// Returns the agent types with a recruitment pool in a faction.
///
/// They're the agent types of the faction's culture in `agent_culture_details` whose `agents.faction_total_cap`
/// is above 0 (which leaves out colonels and ministers).
///
/// # Arguments
///
/// * `tables` - Tables with `agent_culture_details` and `agents`.
/// * `faction` - The faction.
///
/// # Returns
///
/// The agent types, in `agent_culture_details` order, without repeats.
///
/// # Errors
///
/// Returns an error if a table or column is missing.
pub fn recruitment_pool_agents(tables: &StartposTables, faction: &FactionEntry) -> Result<Vec<String>> {
    let mut caps = HashMap::new();
    for row in tables.table("agents")?.rows() {
        caps.insert(row.str("key")?.into_owned(), row.int("faction_total_cap")?);
    }

    let mut agents = vec![];
    for row in tables.table("agent_culture_details")?.rows() {
        let agent = row.str("agent")?.into_owned();
        if row.str("culture")? == *faction.culture() && caps.get(&agent).is_some_and(|&cap| cap > 0) && !agents.contains(&agent) {
            agents.push(agent);
        }
    }

    Ok(agents)
}
