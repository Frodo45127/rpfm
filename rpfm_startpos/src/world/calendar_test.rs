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
use crate::world::world_test::{add_table, FIXTURE_CAMPAIGN};

/// Returns the calendars of the fixture campaign and another one.
fn calendar_tables() -> StartposTables {
    let mut tables = StartposTables::new();
    add_table(&mut tables, "start_pos_calendars", &["campaign", "start_year", "turns_per_year", "start_season", "start_week_of_year"], &[
        &["other", "1147", "4", "season_spring", "0"],
        &[FIXTURE_CAMPAIGN, "1285", "12", "season_summer", "20"],
    ]);
    tables
}

#[test]
fn test_calendar_of_the_campaign() {
    let tables = calendar_tables();

    let calendar = Calendar::new(&tables, FIXTURE_CAMPAIGN).unwrap();

    assert_eq!((calendar.start_year(), calendar.turns_per_year(), calendar.start_season().as_str()), (1285, 12, "season_summer"));
}

#[test]
fn test_starts_are_the_first_week_of_their_turn() {
    let date = |week, month, season| GameDate { year: 7, week, month, season };

    // Turns per year, season, week, and the date and past turns the game writes. The first one is TDD's.
    let cases = [
        (24, "season_summer", 4, date(0, 1, 0), 2),
        (24, "season_spring", 47, date(2, 11, 3), 23),
        (12, "season_spring", 21, date(0, 5, 1), 5),
        (4, "season_winter", 0, date(0, 0, 0), 0),
        (4, "season_spring", 26, date(0, 6, 2), 2),
        (4, "season_spring", 48, date(0, 0, 0), 0),
        (2, "season_spring", 13, date(1, 9, 3), 1),
        (2, "season_summer", 13, date(1, 3, 1), 0),
        (1, "season_winter", 0, date(0, 0, 3), 0),
        (6, "season_spring", 26, date(2, 6, 2), 0),
    ];
    for (turns_per_year, season, week, date, past_turns) in cases {
        assert_eq!(first_turn(7, turns_per_year, season, week), (date, past_turns), "{turns_per_year} turns, {season}, week {week}");
    }
}

#[test]
fn test_weeks_of_the_year_come_back_from_the_dates() {
    for week in [0, 5, 26, 47] {
        assert_eq!(date_of_week(7, week).week_of_year(), week);
    }
}

#[test]
fn test_the_season_is_the_one_of_the_date() {
    let calendar = Calendar::new(&calendar_tables(), FIXTURE_CAMPAIGN).unwrap();

    assert_eq!((calendar.start_date().month, calendar.past_turns(), calendar.first_season()), (5, 5, "season_summer"));
}

#[test]
fn test_calendar_of_a_campaign_without_one() {
    assert!(Calendar::new(&calendar_tables(), "missing").is_err());
}
