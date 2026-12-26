//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Paths and extensions used to detect the [`FileType`] of formats that can be disabled through cargo features.
//!
//! They live outside their format's module so [`RFile::guess_file_type`] detects these files even
//! when their format is disabled. Each format's module re-exports its own.
//!
//! [`FileType`]: super::FileType
//! [`RFile::guess_file_type`]: super::RFile::guess_file_type

/// Detection data of Anim files.
pub mod anim {

    /// Extension for animation files.
    pub const EXTENSION: &str = ".anim";
}

/// Detection data of AnimPack files.
pub mod animpack {

    /// File extension for AnimPack files.
    ///
    /// AnimPacks use the `.animpack` extension to distinguish them from other
    /// container formats like PackFiles (`.pack`).
    pub const EXTENSION: &str = ".animpack";
}

/// Detection data of AnimsTable files.
pub mod anims_table {

    /// Base directory path for animation files.
    pub const BASE_PATH: &str = "animations/";

    /// File extension pattern for animation table files.
    ///
    /// To differentiate animation tables from other `.bin` files, RPFM only recognizes
    /// files ending in `_tables.bin` as AnimsTable files.
    ///
    /// **Note**: This is a library-specific requirement for disambiguation, not a game
    /// limitation. The game itself doesn't require this specific naming pattern.
    pub const EXTENSION: &str = "_tables.bin";
}

/// Detection data of AnimFragmentBattle files.
pub mod anim_fragment_battle {

    /// Base directory path for animation files.
    pub const BASE_PATH: &str = "animations/";

    /// Middle path component for battle animations.
    pub const MID_PATH: &str = "/battle/";

    /// Modern file extension for animation fragment files.
    pub const EXTENSION_NEW: &str = ".bin";

    /// Legacy file extension for animation fragment files.
    pub const EXTENSION_OLD: &str = ".frg";
}

/// Detection data of MatchedCombat files.
pub mod matched_combat {

    /// Matched combat files go under these folders.
    pub const BASE_PATHS: [&str; 3] = ["animations/matched_combat", "animations/database/matched", "animations/database/trigger"];

    /// Extension of MatchedCombat files.
    pub const EXTENSION: &str = ".bin";
}

/// Detection data of GroupFormations files.
pub mod group_formations {

    /// Fixed path to the Group Formations file.
    pub const PATH: &str = "groupformations.bin";
}

/// Detection data of SoundBank files.
pub mod sound_bank {

    /// Extension used by SoundBank files.
    pub const EXTENSION: &str = ".bnk";
}

/// Detection data of Audio files.
pub mod audio {

    /// Extension used by audio files.
    pub const EXTENSIONS: [&str; 3] = [".mp3", ".wem", ".wav"];
}

/// Detection data of UIC files.
pub mod uic {

    /// Path where all uics are in.
    pub const BASE_PATH: &str = "ui";

    /// Extension of UIC files in some games (they don't have extensions in some games).
    pub const EXTENSIONS: [&str; 2] = [".cml", ".xml"];
}

/// Detection data of PortraitSettings files.
pub mod portrait_settings {

    /// Extension used by portrait settings files.
    pub const EXTENSION: &str = ".bin";
}

/// Detection data of Font files.
pub mod font {

    /// File extension for CUF font files.
    pub const EXTENSION: &str = ".cuf";
}

/// Detection data of Atlas files.
pub mod atlas {

    /// File extension for atlas files.
    pub const EXTENSION: &str = ".atlas";
}

/// Detection data of Dat files.
pub mod dat {

    /// File extension for DAT audio configuration files.
    pub const EXTENSION: &str = ".dat";
}

/// Detection data of TradeRoutes files.
pub mod trade_routes {

    /// File extension of trade routes files.
    pub const EXTENSION: &str = ".ptd";
}

/// Detection data of UnitVariant files.
pub mod unit_variant {

    /// Extension used by UnitVariants.
    pub const EXTENSION: &str = ".unit_variant";
}

/// Detection data of HlslCompiled files.
pub mod hlsl_compiled {

    /// File extension for HLSL compiled shader files.
    pub const EXTENSION: &str = ".hlsl_compiled";
}

/// Detection data of Image files.
pub mod image {

    /// Extensions used by Images.
    pub const EXTENSIONS: [&str; 6] = [
        ".jpg",
        ".jpeg",
        ".tga",
        ".dds",
        ".png",
        ".gif"
    ];
}
