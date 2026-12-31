//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Extraction of the character tables: characters (living and dead), traits, settlement links, family relationships,
//! the units of their forces and their horde details.

use std::collections::{HashMap, HashSet};

use rpfm_lib::error::Result;
use rpfm_lib::files::esf::{NodeType, RecordNode};

use super::regions::Regions;
use super::{FactionSource, Ids, Source, TableRows, FACTION_PATH};
use crate::coords::HexCell;
use crate::esf_nav::{as_record, as_str, as_u32};
use crate::layout::{child_path, GroupView};
use crate::tables::StartposTables;
use crate::world::government::FACTION_LEADER_POSITION;
use crate::world::legacy::OVERRIDE_KEY_PREFIX;
use crate::world::writer::characters::family::DEATH_TYPE_CODES;
use crate::world::NAME_COLUMNS;
use crate::world::writer::characters::{COLONEL_AGENT, NAME_KEY_PREFIX};
use crate::world::writer::HORDE_BUILDING_COLUMNS;

#[cfg(test)] #[path = "characters_test.rs"] mod characters_test;

/// Path of a character.
const CHARACTER_PATH: &str = "CAMPAIGN_STARTPOS/CAMPAIGN_ENV/CAMPAIGN_MODEL/WORLD/FACTION_ARRAY/FACTION/CHARACTER_ARRAY/CHARACTER";

/// Path of a force.
const FORCE_PATH: &str = "CAMPAIGN_STARTPOS/CAMPAIGN_ENV/CAMPAIGN_MODEL/WORLD/FACTION_ARRAY/FACTION/ARMY_ARRAY/MILITARY_FORCE";

/// Path of a family member.
const MEMBER_PATH: &str = "CAMPAIGN_STARTPOS/CAMPAIGN_ENV/CAMPAIGN_MODEL/WORLD/FAMILY_TREE/FAMILY_MEMBER";

/// Name of the family member records.
const FAMILY_MEMBER: &str = "FAMILY_MEMBER";

/// Name of the record with a character's art set.
const ART_SET_INFO: &str = "CHARACTER_DETAILS_ART_SET_INFO";

/// Name of the records with the posts of a government, and of each post.
const CHARACTER_POSTS: &str = "CHARACTER_POSTS";
const CHARACTER_POST: &str = "CHARACTER_POST";

/// Name of the record followed by a character's own values: its governed province and its skills, among others.
const BODYGUARD_DETAILS: &str = "GENERAL_BODYGUARD_DETAILS";

/// Field with the province a character governs, in the games that have governors.
pub(crate) const GOVERNED_PROVINCE_FIELD: &str = "GENERAL_BODYGUARD_DETAILS+10";

/// Position of the count of a character's listed skills, after the [`BODYGUARD_DETAILS`]. The key and level of each follow.
const SKILL_COUNT_OFFSET: usize = 11;

/// Field a character's details only have in the games with ambition, whose political party comes after it.
pub(crate) const AMBITION_LAYOUT_FIELD: &str = "CAMPAIGN_EFFECT_BUNDLES+5";

/// Relationships of `start_pos_family_relationships`.
const CHILD_RELATIONSHIP: &str = "child";
const SPOUSE_RELATIONSHIP: &str = "spouse";

/// Share of a unit's men the tables give in percent.
const FULL_UNIT: u32 = 100;

//---------------------------------------------------------------------------//
//                              Types
//---------------------------------------------------------------------------//

/// A family member of the family tree (`WORLD/FAMILY_TREE`).
#[derive(Debug, Clone, Default)]
struct Member<'a> {
    faction: Option<&'a str>,
    details: Option<&'a RecordNode>,
    spouse: u32,
    former_spouses: Vec<u32>,
    children: Vec<u32>,
    adopted_children: Vec<u32>,
    bastard: bool,
    progenitor: bool,
}

/// What the tables keep of a character's details (`CHARACTER_DETAILS`).
struct Details<'a> {
    group: GroupView<'a>,
    names: Vec<String>,
    birth_year: u32,
    death: Option<(u32, i32)>,
    art_set: String,
    traits: Vec<(String, i32)>,
    skills: Vec<(&'a str, u32)>,
    ambition: u32,
    party: &'a str,
    experience: u32,
}

/// A table character found in the startpos, with its new row id.
struct Character<'a> {
    id: String,
    faction: &'a FactionSource<'a>,
    details: Details<'a>,
    family_id: u32,
    group: Option<GroupView<'a>>,
}

/// What tells where characters start: the settlements, and the first army of each faction without capital.
struct Placements<'a, 's> {
    source: &'s Source<'a>,
    regions: &'s Regions,
    army_cells: HashMap<u32, HexCell>,

    /// Ministerial position of each government post, by post id.
    posts: HashMap<u32, &'a str>,
}

/// The tables being extracted.
struct CharacterTables {
    characters: TableRows,
    traits: TableRows,
    settlements: TableRows,
    family: TableRows,
    land_units: TableRows,
    naval_units: TableRows,
    hordes: TableRows,
    skills: TableRows,
    governors: TableRows,
}

//---------------------------------------------------------------------------//
//                              Implementations
//---------------------------------------------------------------------------//

/// Extracts the character tables.
pub(super) fn extract(source: &Source, tables: &StartposTables, regions: &Regions, ids: &mut Ids) -> Result<Vec<(&'static str, TableRows)>> {
    let mut trait_levels = HashMap::new();
    for row in tables.table("character_trait_levels")?.rows() {
        trait_levels.insert((row.str("trait")?.into_owned(), row.int("threshold_points")?), row.str("key")?.into_owned());
    }
    let members = family_members(source);

    // The characters forces are named after keep their ids: the names are localisation keys with them.
    let named = override_ids(source)?;
    ids.reserve(named.values());

    let mut characters = vec![];
    for faction in &source.factions {
        for (_, group) in source.layout.read_items(&child_path(FACTION_PATH, "CHARACTER_ARRAY"), &faction.group, "CHARACTER_ARRAY", "CHARACTER")? {
            if group.str("CHARACTER_DETAILS+1") == Some(COLONEL_AGENT) {
                continue;
            }
            let Some(record) = group.record("CHARACTER_DETAILS") else { continue };
            let details = read_details(source, &child_path(CHARACTER_PATH, "CHARACTER_DETAILS"), record)?;

            // Wives moved to their husband's faction come from their own.
            let origin = details.group.str("GENERAL_BODYGUARD_DETAILS+8").and_then(|key| source.faction_by_key(key)).unwrap_or(faction);
            let family_id = details.group.u32("GENERAL_BODYGUARD_DETAILS+1").unwrap_or_default();
            let id = group.u32("LOCOMOTABLE+1").and_then(|id| named.get(&id)).cloned().unwrap_or_else(|| ids.next());
            characters.push(Character { id, faction: origin, details, family_id, group: Some(group) });
        }
    }
    let mut family_ids = members.keys().copied().collect::<Vec<_>>();
    family_ids.sort_unstable();
    for family_id in family_ids {
        let member = &members[&family_id];
        let (Some(faction), Some(record)) = (member.faction.and_then(|key| source.faction_by_key(key)), member.details) else { continue };
        let details = read_details(source, &child_path(MEMBER_PATH, "CHARACTER_DETAILS"), record)?;
        characters.push(Character { id: ids.next(), faction, details, family_id, group: None });
    }

    let mut output = CharacterTables {
        characters: TableRows::new(&[
            "ID", "faction", "Name", "Surname", "clan_name", "other_name", "Age", "Type", "startx", "starty", "ministerial_position",
            "immortal", "override_general_unit", "is_male", "loyalty", "ambition", "political_party", "death_type", "turns_died_before_start",
            "progenitor", "portrait_id", "xp",
        ]),
        traits: TableRows::new(&["id", "character_id", "trait_level"]),
        settlements: TableRows::new(&["character", "settlement"]),
        family: TableRows::new(&["character", "related_to", "relationship", "bastard", "adopted"]),
        land_units: TableRows::new(&["id", "unit_type", "general", "soldiers"]),
        naval_units: TableRows::new(&["ID", "unit_type", "admiral"]),
        hordes: TableRows::new(&std::iter::once("general").chain(HORDE_BUILDING_COLUMNS).chain(["starting_dev_points"]).collect::<Vec<_>>()),
        skills: TableRows::new(&["id", "level", "skill"]),
        governors: TableRows::new(&["character", "province"]),
    };

    let placements = Placements { source, regions, army_cells: first_army_cells(source, &characters)?, posts: government_posts(source)? };
    let by_runtime_id = characters.iter()
        .filter_map(|character| Some((character.group.as_ref()?.u32("LOCOMOTABLE+1")?, character)))
        .collect::<HashMap<_, _>>();
    for character in &characters {
        push_character(&placements, &mut output, character, members.get(&character.family_id))?;
        for (key, points) in &character.details.traits {
            if let Some(level) = trait_levels.get(&(key.to_owned(), i64::from(*points))) {
                output.traits.push(vec![ids.next(), character.id.to_owned(), level.to_owned()]);
            }
        }
        for (skill, level) in &character.details.skills {
            output.skills.push(vec![character.id.to_owned(), level.to_string(), (*skill).to_owned()]);
        }
        if let Some(province) = character.details.group.str(GOVERNED_PROVINCE_FIELD).filter(|province| !province.is_empty()) {
            output.governors.push(vec![character.id.to_owned(), province.to_owned()]);
        }
    }

    for faction in &source.factions {
        push_forces(source, &mut output, faction, &by_runtime_id, ids)?;
    }

    let by_family_id = characters.iter().map(|character| (character.family_id, character.id.as_str())).collect::<HashMap<_, _>>();
    push_family(&mut output, &members, &by_family_id);
    let estates = character_estates(source, &placements, &by_runtime_id);

    Ok(vec![
        ("start_pos_characters", output.characters),
        ("start_pos_character_traits", output.traits),
        ("start_pos_character_to_settlements", output.settlements),
        ("start_pos_family_relationships", output.family),
        ("start_pos_land_units", output.land_units),
        ("start_pos_naval_units", output.naval_units),
        ("start_pos_horde_details", output.hordes),
        ("start_pos_character_skills", output.skills),
        ("start_pos_governors", output.governors),
        ("start_pos_character_estates", estates),
    ])
}

/// Returns the `start_pos_characters` ids the startpos keeps, by the runtime id of the character: the ones of the
/// generals whose force is named by their `legacy_override`.
fn override_ids(source: &Source) -> Result<HashMap<u32, String>> {
    let legacy_path = child_path(FORCE_PATH, "MILITARY_FORCE_LEGACY");
    let mut override_ids = HashMap::new();
    let mut used = HashSet::new();
    for faction in &source.factions {
        for (_, force) in source.layout.read_items(&child_path(FACTION_PATH, "ARMY_ARRAY"), &faction.group, "ARMY_ARRAY", "MILITARY_FORCE")? {
            let (Some(general), Some(legacy)) = (force.u32("^+2"), force.record("MILITARY_FORCE_LEGACY")) else { continue };
            let legacy = source.layout.read_single(&legacy_path, legacy)?;
            if let Some(id) = legacy.str("CAMPAIGN_LOCALISATION+1").and_then(|name| name.strip_prefix(OVERRIDE_KEY_PREFIX)) {
                if used.insert(id.to_owned()) {
                    override_ids.insert(general, id.to_owned());
                }
            }
        }
    }
    Ok(override_ids)
}

/// Adds the row of a character, and its settlement link if it starts in one.
fn push_character(placements: &Placements, output: &mut CharacterTables, character: &Character, member: Option<&Member>) -> Result<()> {
    let start_year = placements.source.start_year();
    let details = &character.details.group;
    let death_type = character.details.death.and_then(|(_, code)| DEATH_TYPE_CODES.iter().find(|(_, death_code)| *death_code == code)).map(|(death_type, _)| *death_type);
    let (age, died_before) = match character.details.death {
        Some((year, _)) => (i64::from(year) - i64::from(character.details.birth_year), (i64::from(start_year) - i64::from(year)).to_string()),
        None => (i64::from(start_year) - i64::from(character.details.birth_year), String::new()),
    };

    let mut cell = HexCell::new(0, 0);
    let mut ministerial_position = "";
    let mut override_unit = "";
    if let Some(group) = &character.group {
        ministerial_position = group.u32("CHARACTER_DETAILS+6").and_then(|post| placements.posts.get(&post)).copied().unwrap_or_default();
        override_unit = group.str("LINE_OF_SIGHT+16").unwrap_or_default();

        cell = character_cell(placements.source, group)?;

        // Characters standing on one of their faction's settlements start there, and the ones of factions without
        // capital standing with their faction's first army start with it. The others start on their cell.
        let commands_force = group.u32("CHARACTER_DETAILS+2").unwrap_or_default() != 0;
        if let Some(settlement) = placements.regions.settlement_at(cell, character.faction.id) {
            output.settlements.push(vec![character.id.to_owned(), settlement.id.to_owned()]);
            cell = HexCell::new(0, 0);
        } else if !commands_force && placements.army_cells.get(&character.faction.id) == Some(&cell) {
            cell = HexCell::new(0, 0);
        }
    }

    let mut row = vec![character.id.to_owned(), character.faction.table_id.to_owned()];
    row.extend(character.details.names.iter().cloned());
    row.extend([
        age.to_string(),
        details.str("AGENT_ATTRIBUTES+6").unwrap_or_default().to_owned(),
        cell.x().to_string(),
        cell.y().to_string(),
        ministerial_position.to_owned(),
        details.bool("GENERAL_BODYGUARD_DETAILS+2").unwrap_or_default().to_string(),
        override_unit.to_owned(),
        details.bool("AGENT_ATTRIBUTES+3").unwrap_or(true).to_string(),
        details.i32("GENERAL_BODYGUARD_DETAILS+4").unwrap_or_default().to_string(),
        character.details.ambition.to_string(),
        character.details.party.to_owned(),
        death_type.unwrap_or_default().to_owned(),
        died_before,
        member.is_some_and(|member| member.progenitor).to_string(),
        character.details.art_set.to_owned(),
        character.details.experience.to_string(),
    ]);
    output.characters.push(row);
    Ok(())
}

/// Returns the cell a character stands on.
fn character_cell(source: &Source, character: &GroupView) -> Result<HexCell> {
    let Some(locomotable) = character.record("LOCOMOTABLE") else { return Ok(HexCell::new(0, 0)) };
    let locomotable = source.layout.read_single(&child_path(CHARACTER_PATH, "LOCOMOTABLE"), locomotable)?;
    let coordinate = |name: &str| locomotable.u32(name).and_then(|value| u16::try_from(value).ok()).unwrap_or_default();
    Ok(HexCell::new(coordinate("^+2"), coordinate("^+3")))
}

/// Returns the cell of the first general commanding a force of each faction without capital, by faction runtime id.
fn first_army_cells(source: &Source, characters: &[Character]) -> Result<HashMap<u32, HexCell>> {
    let mut cells = HashMap::new();
    for character in characters {
        let Some(group) = &character.group else { continue };
        let faction = character.faction;
        if faction.group.u32("MORGUE+3").unwrap_or_default() != 0 || cells.contains_key(&faction.id) || group.u32("CHARACTER_DETAILS+2").unwrap_or_default() == 0 {
            continue;
        }
        cells.insert(faction.id, character_cell(source, group)?);
    }
    Ok(cells)
}

/// Adds the units and horde details of a faction's general forces. Garrisons and the commander's own unit (its
/// bodyguard or flagship) aren't rows.
fn push_forces(source: &Source, output: &mut CharacterTables, faction: &FactionSource, characters: &HashMap<u32, &Character>, ids: &mut Ids) -> Result<()> {
    let layout = source.layout;
    let container_path = child_path(FORCE_PATH, "UNIT_CONTAINER");
    let unit_path = format!("{container_path}/UNITS_ARRAY/UNIT");
    for (_, force) in layout.read_items(&child_path(FACTION_PATH, "ARMY_ARRAY"), &faction.group, "ARMY_ARRAY", "MILITARY_FORCE")? {
        let is_garrison = force.u32("UNIT_CONTAINER+11").unwrap_or_default() != 0 || force.u32("UNIT_CONTAINER+12").unwrap_or_default() != 0;
        let Some(character) = force.u32("^+2").and_then(|id| characters.get(&id)).filter(|_| !is_garrison) else { continue };
        let own_unit = character.group.as_ref().and_then(|group| group.u32("CHARACTER_DETAILS+3")).unwrap_or_default();
        let navy = force.bool("UNIT_CONTAINER+13").unwrap_or_default();

        let Some(container) = force.record("UNIT_CONTAINER") else { continue };
        let container = layout.read_single(&container_path, container)?;
        for (_, unit) in layout.read_items(&child_path(&container_path, "UNITS_ARRAY"), &container, "UNITS_ARRAY", "UNIT")? {
            if unit.u32("^+1") == Some(own_unit) {
                continue;
            }
            let key = match unit.record("UNIT_RECORD_KEY") {
                Some(record) => layout.read_single(&child_path(&unit_path, "UNIT_RECORD_KEY"), record)?.str("^+1").unwrap_or_default().to_owned(),
                None => continue,
            };
            if navy {
                output.naval_units.push(vec![ids.next(), key, character.id.to_owned()]);
            } else {
                let soldiers = soldiers(unit.u32("COMMANDER_DETAILS+1").unwrap_or_default(), unit.u32("COMMANDER_DETAILS+2").unwrap_or_default());
                output.land_units.push(vec![ids.next(), key, character.id.to_owned(), soldiers.to_string()]);
            }
        }

        if let Some(horde) = force.record("MILITARY_FORCE_HORDE_DETAILS") {
            if let Some(row) = horde_row(source, horde, &character.id)? {
                output.hordes.push(row);
            }
        }
    }
    Ok(())
}

/// Returns the percentage of a unit's men present: the lowest one the build turns into the same number of men.
fn soldiers(men: u32, max_men: u32) -> u32 {
    if max_men == 0 || men >= max_men {
        return FULL_UNIT;
    }
    (men * FULL_UNIT).div_ceil(max_men).max(1)
}

/// Builds the `start_pos_horde_details` row of a horde army: the building of each slot, and its development points
/// (stored plus one). Hordes without buildings nor points don't need a row.
fn horde_row(source: &Source, horde: &RecordNode, general: &str) -> Result<Option<Vec<String>>> {
    let layout = source.layout;
    let horde_path = child_path(FORCE_PATH, "MILITARY_FORCE_HORDE_DETAILS");
    let slot_manager_path = child_path(&horde_path, "MILITARY_FORCE_SLOT_MANAGER");
    let slot_path = format!("{slot_manager_path}/SLOT_BLOCK/MILITARY_FORCE_SLOT");
    let building_manager_path = child_path(&slot_path, "MILITARY_FORCE_BUILDING_MANAGER");
    let horde = layout.read_single(&horde_path, horde)?;

    let mut buildings = vec![String::new(); HORDE_BUILDING_COLUMNS.len()];
    if let Some(manager) = horde.record("MILITARY_FORCE_SLOT_MANAGER") {
        let manager = layout.read_single(&slot_manager_path, manager)?;
        for (index, (_, slot)) in layout.read_items(&child_path(&slot_manager_path, "SLOT_BLOCK"), &manager, "SLOT_BLOCK", "MILITARY_FORCE_SLOT")?.into_iter().enumerate() {
            let Some(building_manager) = slot.record("MILITARY_FORCE_BUILDING_MANAGER") else { continue };
            let building_manager = layout.read_single(&building_manager_path, building_manager)?;
            let Some(base) = building_manager.record("BUILDING_BASE") else { continue };
            let key = layout.read_single(&child_path(&building_manager_path, "BUILDING_BASE"), base)?.str("^+2").unwrap_or_default().to_owned();
            if let Some(column) = buildings.get_mut(index) {
                *column = key;
            }
        }
    }

    let development = match horde.record("MILITARY_FORCE_DEVELOPMENT") {
        Some(record) => layout.read_single(&child_path(&horde_path, "MILITARY_FORCE_DEVELOPMENT"), record)?.u32("^+1").unwrap_or_default().saturating_sub(1),
        None => 0,
    };

    if development == 0 && buildings.iter().all(String::is_empty) {
        return Ok(None);
    }
    let mut row = vec![general.to_owned()];
    row.extend(buildings);
    row.push(development.to_string());
    Ok(Some(row))
}

/// Adds the family relationships between table characters: each parent's children (adopted or not), then each
/// couple, current or former, once.
fn push_family(output: &mut CharacterTables, members: &HashMap<u32, Member>, characters: &HashMap<u32, &str>) {
    let mut family_ids = members.keys().copied().collect::<Vec<_>>();
    family_ids.sort_unstable();

    for &parent_id in &family_ids {
        let (Some(parent), Some(member)) = (characters.get(&parent_id), members.get(&parent_id)) else { continue };
        let children = member.children.iter().map(|child| (child, false)).chain(member.adopted_children.iter().map(|child| (child, true)));
        for (child_id, adopted) in children {
            let Some(child) = characters.get(child_id) else { continue };
            let bastard = members.get(child_id).is_some_and(|child| child.bastard);
            output.family.push(vec![child.to_string(), parent.to_string(), CHILD_RELATIONSHIP.to_owned(), bastard.to_string(), adopted.to_string()]);
        }
    }

    for &member_id in &family_ids {
        let (Some(character), Some(member)) = (characters.get(&member_id), members.get(&member_id)) else { continue };
        for spouse_id in std::iter::once(&member.spouse).chain(&member.former_spouses).filter(|spouse| **spouse > member_id) {
            if let Some(spouse) = characters.get(spouse_id) {
                output.family.push(vec![character.to_string(), spouse.to_string(), SPOUSE_RELATIONSHIP.to_owned(), false.to_string(), false.to_string()]);
            }
        }
    }
}

/// Reads what the tables keep of a character's details.
fn read_details<'a>(source: &Source<'a>, path: &str, record: &'a RecordNode) -> Result<Details<'a>> {
    let layout = source.layout;
    let group = layout.read_single(path, record)?;
    let date_year = |key: &str| -> Result<Option<u32>> {
        group.record(key).map(|date| Ok(layout.read_single(&child_path(path, key), date)?.u32("^+1").unwrap_or_default())).transpose()
    };
    let birth_year = date_year("DATE")?.unwrap_or_default();
    let death_code = group.i32("DATE@2+1").unwrap_or_default();
    let death = if death_code != 0 { Some((date_year("DATE@2")?.unwrap_or_default(), death_code)) } else { None };

    let traits_path = child_path(path, "TRAITS");
    let mut traits = vec![];
    if let Some(record) = group.record("TRAITS") {
        let traits_group = layout.read_single(&traits_path, record)?;
        if let Some(list) = traits_group.record("TRAIT") {
            for entry in layout.read(&child_path(&traits_path, "TRAIT"), list)? {
                traits.push((entry.str("^+1").unwrap_or_default().to_owned(), entry.i32("^+2").unwrap_or_default()));
            }
        }
    }

    let art_set = match group.record(ART_SET_INFO) {
        Some(record) => layout.read_single(&child_path(path, ART_SET_INFO), record)?.str("^+5").unwrap_or_default().to_owned(),
        None => String::new(),
    };

    let experience = match group.record("CAMPAIGN_SKILLS") {
        Some(record) => layout.read_single(&child_path(path, "CAMPAIGN_SKILLS"), record)?.u32("^+7").unwrap_or_default(),
        None => 0,
    };

    let has_ambition = layout.record(path).is_some_and(|details| details.has_slot(AMBITION_LAYOUT_FIELD));
    let ambition = if has_ambition { group.u32("CAMPAIGN_EFFECT_BUNDLES+3").unwrap_or_default() } else { 0 };
    let party = group.str(if has_ambition { "CAMPAIGN_EFFECT_BUNDLES+4" } else { "CAMPAIGN_EFFECT_BUNDLES+3" }).unwrap_or_default();

    Ok(Details { names: names(source, path, &group)?, group, birth_year, death, art_set, traits, skills: listed_skills(record), ambition, party, experience })
}

/// Returns the skills (followers and backgrounds) a character's details list, with their levels. The games that don't
/// list them have none.
fn listed_skills(details: &RecordNode) -> Vec<(&str, u32)> {
    let Some(group) = details.children().first() else { return vec![] };
    let Some(bodyguard) = group.iter().position(|node| as_record(node).is_some_and(|record| record.name() == BODYGUARD_DETAILS)) else { return vec![] };
    let mut nodes = group.iter().skip(bodyguard + SKILL_COUNT_OFFSET);
    let count = nodes.next().and_then(as_u32).unwrap_or_default();
    (0..count).map_while(|_| Some((nodes.next().and_then(as_str)?, nodes.next().and_then(as_u32)?))).collect()
}

/// Returns the ministerial position of each post of the factions' governments, by post id.
fn government_posts<'a>(source: &Source<'a>) -> Result<HashMap<u32, &'a str>> {
    let mut posts = HashMap::new();
    for faction in &source.factions {
        let Some(government) = source.faction_record(faction, "GOVERNMENT")? else { continue };
        let Some(groups) = government.record(CHARACTER_POSTS) else { continue };
        for post in groups.children().iter().flatten().filter_map(as_record).filter(|record| record.name() == CHARACTER_POST) {
            if let Some([id, position, ..]) = post.children().first().map(Vec::as_slice) {
                if let (Some(id), Some(position)) = (as_u32(id), as_str(position)) {
                    posts.insert(id, position);
                }
            }
        }
    }
    Ok(posts)
}

/// Builds `start_pos_character_estates`: the estates that aren't of the leader of the region's owner, whom the build
/// gives the ones without a row. A row has the estate's place among the ones of its type in its region, from 1.
fn character_estates(source: &Source, placements: &Placements, characters: &HashMap<u32, &Character>) -> TableRows {
    let mut rows = TableRows::new(&["character", "number", "region", "estate_type"]);
    let is_leader = |character: &Character| character.group.as_ref()
        .and_then(|group| group.u32("CHARACTER_DETAILS+6"))
        .is_some_and(|post| placements.posts.get(&post) == Some(&FACTION_LEADER_POSITION));

    for estate in &placements.regions.estates {
        let Some(character) = characters.get(&estate.character) else { continue };
        if source.faction(estate.region_owner).is_some_and(|owner| owner.id == character.faction.id) && is_leader(character) {
            continue;
        }
        rows.push(vec![character.id.to_owned(), estate.number.to_string(), estate.region.to_owned(), estate.estate_type.to_owned()]);
    }
    rows
}

/// Reads the names of a character, in [`NAME_COLUMNS`] order: each name block holds its kind, the column's position.
fn names(source: &Source, path: &str, details: &GroupView) -> Result<Vec<String>> {
    let layout = source.layout;
    let name_path = child_path(path, "CHARACTER_NAME");
    let block_path = child_path(&name_path, "NAMES_BLOCK");
    let mut names = vec![String::new(); NAME_COLUMNS.len()];
    let Some(record) = details.record("CHARACTER_NAME") else { return Ok(names) };
    let name = layout.read_single(&name_path, record)?;
    let Some(blocks) = name.record("NAMES_BLOCK") else { return Ok(names) };

    for block in layout.read(&block_path, blocks)? {
        let kind = block.i32("CAMPAIGN_LOCALISATION+1").and_then(|kind| usize::try_from(kind).ok()).unwrap_or_default();
        let Some(localisation) = block.record("CAMPAIGN_LOCALISATION") else { continue };
        let key = layout.read_single(&child_path(&block_path, "CAMPAIGN_LOCALISATION"), localisation)?.str("^+1").unwrap_or_default();
        if let (Some(name), Some(slot)) = (key.strip_prefix(NAME_KEY_PREFIX), names.get_mut(kind)) {
            *slot = name.to_owned();
        }
    }
    Ok(names)
}

/// Reads the members of the family tree, by family member id.
///
/// The family tree is a list without layout: its count, then each `FAMILY_MEMBER` with its children in a fixed order
/// (see the family tree writer): id, dead flag, the faction and details of the dead, a 0, mother, father, spouse,
/// marriage date, three counted lists (former spouses, children, adopted children), then flags, among them the
/// bastard (6th) and progenitor (11th) ones.
fn family_members<'a>(source: &Source<'a>) -> HashMap<u32, Member<'a>> {
    let Some(tree) = source.world.record("FAMILY_TREE") else { return HashMap::new() };
    tree.children().iter()
        .flatten()
        .filter_map(as_record)
        .filter(|record| record.name() == FAMILY_MEMBER)
        .filter_map(|record| read_member(&record.children().iter().flatten().collect::<Vec<_>>()))
        .collect()
}

/// Reads a family member from its children, or `None` if they don't have the expected shape.
fn read_member<'a>(nodes: &[&'a NodeType]) -> Option<(u32, Member<'a>)> {
    let mut nodes = nodes.iter().copied();
    let id = as_u32(nodes.next()?)?;
    let mut member = Member::default();
    if as_bool(nodes.next()?)? {
        member.faction = Some(as_str(nodes.next()?)?);
        member.details = Some(as_record(nodes.next()?)?);
    }

    // The 0 before the parents, the mother and the father, which the children lists give from the other side.
    nodes.nth(2)?;
    member.spouse = as_u32(nodes.next()?)?;
    nodes.next()?;
    member.former_spouses = read_list(&mut nodes)?;
    member.children = read_list(&mut nodes)?;
    member.adopted_children = read_list(&mut nodes)?;

    let flags = nodes.collect::<Vec<_>>();
    member.bastard = as_bool(flags.get(5)?)?;
    member.progenitor = as_bool(flags.get(10)?)?;
    Some((id, member))
}

/// Reads a counted list of ids: its length, then each id.
fn read_list<'a>(nodes: &mut impl Iterator<Item = &'a NodeType>) -> Option<Vec<u32>> {
    let count = as_u32(nodes.next()?)?;
    (0..count).map(|_| nodes.next().and_then(as_u32)).collect()
}

/// Returns the value of a boolean leaf.
fn as_bool(node: &NodeType) -> Option<bool> {
    match node {
        NodeType::Bool(node) => Some(*node.value()),
        _ => None,
    }
}
