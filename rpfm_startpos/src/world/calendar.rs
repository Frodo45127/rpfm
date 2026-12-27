//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! The calendar of a campaign (`start_pos_calendars`).

use getset::{CopyGetters, Getters};

use rpfm_lib::error::{RLibError, Result};
use rpfm_lib::files::esf::RecordNode;

use crate::layout::StartposLayout;
use crate::tables::StartposTables;

#[cfg(test)] #[path = "calendar_test.rs"] mod calendar_test;

/// Seasons (`seasons` keys), in the order dates number them.
pub const SEASONS: [&str; 4] = ["season_spring", "season_summer", "season_autumn", "season_winter"];

/// Position in [`SEASONS`] of the summer.
const SUMMER: u32 = 1;

/// Weeks of the game's months.
const WEEKS_PER_MONTH: u32 = 4;

/// Months of the game's seasons, the first one starting with the year.
const MONTHS_PER_SEASON: u32 = 3;

/// Weeks of the game's years. Campaigns starting on a later week start on the first one.
pub const WEEKS_PER_YEAR: u32 = 48;

//---------------------------------------------------------------------------//
//                              Types
//---------------------------------------------------------------------------//

/// A date of the game (`DATE`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GameDate {

    /// Year.
    pub year: u32,

    /// Week of the month, from 0.
    pub week: u32,

    /// Month, from 0.
    pub month: u32,

    /// Season, as its position in [`SEASONS`].
    pub season: u32,
}

/// When a campaign starts and how many turns its years have.
#[derive(Debug, Clone, PartialEq, Eq, Default, Getters, CopyGetters)]
pub struct Calendar {

    /// Year of the first turn, as the game counts them (Attila counts from the founding of Rome).
    #[getset(get_copy = "pub")]
    start_year: u32,

    /// Turns per year.
    #[getset(get_copy = "pub")]
    turns_per_year: u32,

    /// Season the table gives (`seasons` key). Only campaigns with one or two turns per year use it.
    #[getset(get = "pub")]
    start_season: String,

    /// Date of the first turn.
    #[getset(get_copy = "pub")]
    start_date: GameDate,

    /// Turns of the first year before the first turn.
    #[getset(get_copy = "pub")]
    past_turns: u32,
}

//---------------------------------------------------------------------------//
//                              Implementations
//---------------------------------------------------------------------------//

impl GameDate {

    /// Returns a date with only a year, like the ones of deaths.
    pub fn of_year(year: u32) -> Self {
        Self { year, ..Self::default() }
    }

    /// Writes the date (`DATE`).
    ///
    /// # Arguments
    ///
    /// * `layout` - Layouts of the startpos.
    /// * `path` - Path of the date's record.
    ///
    /// # Errors
    ///
    /// Returns an error if the layout lacks the record.
    pub fn write(&self, layout: &StartposLayout, path: &str) -> Result<RecordNode> {
        let mut record = layout.builder(path)?;
        record.group()?
            .set_u32("^+1", self.year)?
            .set_u32("^+2", self.week)?
            .set_u32("^+3", self.month)?
            .set_u32("^+4", self.season)?;
        record.build()
    }

    /// Returns the week of the year of the date, from 0.
    pub fn week_of_year(&self) -> u32 {
        self.month * WEEKS_PER_MONTH + self.week
    }
}

/// Returns the date of a week of a year.
fn date_of_week(year: u32, week: u32) -> GameDate {
    let month = week / WEEKS_PER_MONTH;
    GameDate { year, week: week % WEEKS_PER_MONTH, month, season: month / MONTHS_PER_SEASON }
}

/// Returns the date of the first turn and the turns of the year before it.
///
/// Years of 24, 12 and 4 turns start on the first week of the turn `start_week_of_year` is in, and ignore the season.
/// Years of one turn take the season, and years of two leave the summer unless it's the season.
fn first_turn(year: u32, turns_per_year: u32, season: &str, week: u32) -> (GameDate, u32) {
    let week = if week < WEEKS_PER_YEAR { week } else { 0 };
    let date = date_of_week(year, week);
    let season = SEASONS.iter().position(|key| *key == season).and_then(|season| u32::try_from(season).ok());
    match turns_per_year {
        4 | 12 | 24 => {
            let weeks_per_turn = WEEKS_PER_YEAR / turns_per_year;
            let turns = week / weeks_per_turn;
            (date_of_week(year, turns * weeks_per_turn), turns)
        },
        2 if date.season == SUMMER && season != Some(SUMMER) => (date_of_week(year, week + WEEKS_PER_YEAR / 2), 1),
        1 => (GameDate { season: season.unwrap_or(date.season), ..date }, 0),
        _ => (date, 0),
    }
}

impl Calendar {

    /// Reads the calendar of a campaign.
    ///
    /// # Errors
    ///
    /// Returns an error if the campaign has no calendar, or the table lacks a column.
    pub fn new(tables: &StartposTables, campaign: &str) -> Result<Self> {
        for row in tables.table("start_pos_calendars")?.rows() {
            if row.str("campaign")? == campaign {
                let start_year = u32::try_from(row.int("start_year")?).unwrap_or_default();
                let turns_per_year = u32::try_from(row.int("turns_per_year")?).unwrap_or_default();
                let start_season = row.str("start_season")?.into_owned();
                let week = u32::try_from(row.int("start_week_of_year")?).unwrap_or_default();
                let (start_date, past_turns) = first_turn(start_year, turns_per_year, &start_season, week);
                return Ok(Self { start_year, turns_per_year, start_season, start_date, past_turns });
            }
        }
        Err(RLibError::StartposInvalidValue("start_pos_calendars".to_owned(), "campaign".to_owned(), campaign.to_owned()))
    }
    /// Returns the season of the first turn (`seasons` key).
    pub fn first_season(&self) -> &'static str {
        SEASONS.get(self.start_date.season as usize).copied().unwrap_or(SEASONS[0])
    }
}
