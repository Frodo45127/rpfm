//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Generation of campaign startpos files with the files RPFM has loaded: the [`rpfm_startpos`] crate, and
//! [`PackAndGame`], which reads a pack over the dependencies cache for it.

use std::collections::{HashMap, HashSet};

use rpfm_lib::error::{RLibError, Result};
use rpfm_lib::files::{Container, DecodeableExtraData, FileType, RFile, RFileDecoded};
use rpfm_lib::files::db::DB;
use rpfm_lib::files::pack::Pack;

pub use rpfm_startpos::*;

use crate::dependencies::Dependencies;
use crate::lua::LuaApi;
use crate::lua::harness::{save_campaign, LuaScripts, LuaTestOptions};
use self::generator::{decoded_db, ScriptValue, StartposFiles, CAMPAIGNS_FOLDER};

#[cfg(test)] mod startpos_test;

/// Script the game runs first from a campaign's folder.
const CAMPAIGN_SCRIPT: &str = "scripting.lua";

/// Events the game triggers while building a startpos, before saving it.
const STARTPOS_BUILD_EVENTS: [&str; 2] = ["NewSession", "WorldCreated"];

/// The files of a startpos build: a pack's first, then the ones of the dependencies cache.
pub struct PackAndGame<'a> {

    /// Pack with the campaign's startpos tables.
    pack: &'a Pack,

    /// The game's files.
    dependencies: &'a Dependencies,

    /// Localised texts of the pack, by key.
    pack_texts: HashMap<String, String>,
}

impl<'a> PackAndGame<'a> {

    /// Prepares the files of a startpos build.
    ///
    /// # Arguments
    ///
    /// * `pack` - Pack with the campaign's startpos tables.
    /// * `dependencies` - The game's files.
    pub fn new(pack: &'a Pack, dependencies: &'a Dependencies) -> Self {
        let pack_texts = pack.files_by_type(&[FileType::Loc]).into_iter().flat_map(loc_texts).collect();
        Self { pack, dependencies, pack_texts }
    }
}

impl StartposFiles for PackAndGame<'_> {

    fn bytes(&self, path: &str) -> Result<Vec<u8>> {
        let file = match self.pack.file(path, true) {
            Some(file) => file,
            None => self.dependencies.file(path, true, true, true)?,
        };

        // Files are cloned so the pack's and the cache's copies keep their state.
        file.clone().encode(&None, false, false, true)?.ok_or_else(|| RLibError::FileNotFound(path.to_owned()))
    }

    fn table(&self, table: &str, extra: &Option<DecodeableExtraData>) -> Result<Vec<DB>> {
        let folder = format!("db/{table}/");
        let mut pack_files = self.pack.files().iter().filter(|(path, _)| path.starts_with(&folder)).collect::<Vec<_>>();
        pack_files.sort_by_key(|(path, _)| *path);

        let mut files = self.dependencies.db_data(table, true, true)?;
        files.extend(pack_files.into_iter().map(|(_, file)| file));
        let mut fragments = vec![];
        for file in files {
            fragments.extend(decoded_db(file, extra)?);
        }

        if fragments.is_empty() {
            fragments.extend(self.dependencies.asskit_only_db_tables().get(table).cloned());
        }
        Ok(fragments)
    }

    fn text(&self, key: &str) -> Option<String> {
        self.pack_texts.get(key).or_else(|| self.dependencies.localisation_data().get(key)).cloned()
    }

    fn text_keys(&self, prefix: &str) -> HashSet<String> {
        self.dependencies.localisation_data().iter().chain(&self.pack_texts)
            .filter(|(_, text)| !text.is_empty())
            .filter_map(|(key, _)| key.strip_prefix(prefix).map(str::to_owned))
            .collect()
    }

    fn script_values(&self, campaign: &str) -> Option<Vec<(String, ScriptValue)>> {
        let scripts = LuaScripts::from_game_and_packs(self.dependencies, [self.pack]);
        let campaign_script = format!("{CAMPAIGNS_FOLDER}/{campaign}/{CAMPAIGN_SCRIPT}");
        if !scripts.contains(&campaign_script) {
            log::warn!("{campaign_script} isn't in the pack nor the game's files, so the startpos keeps the script variables of its layout");
            return None;
        }

        let mut options = LuaTestOptions::default();
        options.set_campaign(Some(campaign.to_owned()));

        // The games with startposes have no scripting docs, so the engine has no typed methods.
        match save_campaign(&LuaApi::default(), &scripts, &options, &STARTPOS_BUILD_EVENTS) {
            Ok(save) => {
                for error in save.errors() {
                    log::warn!("The scripts of {campaign} raised an error while saving its startpos: {error}");
                }
                Some(save.values().to_owned())
            },
            Err(error) => {
                log::warn!("The scripts of {campaign} couldn't run, so its startpos keeps the script variables of its layout: {error}");
                None
            },
        }
    }
}

/// Returns the (key, text) pairs of a localisation file, or none if it can't be decoded.
fn loc_texts(file: &RFile) -> Vec<(String, String)> {
    let decoded = match file.decoded() {
        Ok(decoded) => Some(decoded.clone()),
        Err(_) => file.clone().decode(&None, false, true).ok().flatten(),
    };
    match decoded {
        Some(RFileDecoded::Loc(loc)) => loc.data().iter()
            .filter_map(|row| Some((row.first()?.data_to_string().into_owned(), row.get(1)?.data_to_string().into_owned())))
            .collect(),
        _ => vec![],
    }
}
