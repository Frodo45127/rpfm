//---------------------------------------------------------------------------//
// Copyright (c) 2017-2026 Ismael Gutiérrez González. All rights reserved.
//
// This file is part of the Rusted PackFile Manager (RPFM) project,
// which can be found here: https://github.com/Frodo45127/rpfm.
//
// This file is licensed under the MIT license, which can be found here:
// https://github.com/Frodo45127/rpfm/blob/master/LICENSE.
//---------------------------------------------------------------------------//

//! Module containing tests for decoding/encoding RFiles.

use std::io::{BufReader, BufWriter, Write};
use std::fs::File;

use crate::binary::ReadBytes;
use crate::files::*;

#[test]
fn test_encode_rfile() {
    let path_1 = "../test_files/test_decode_rfile.pack";
    let path_2 = "../test_files/test_encode_rfile.pack";

    let mut reader = BufReader::new(File::open(path_1).unwrap());
    let data_len = reader.len().unwrap();
    let before = reader.read_slice(data_len as usize, true).unwrap();

    let games = SupportedGames::default();
    let game = games.game(KEY_WARHAMMER_3).unwrap();
    let mut dec_extra_data = DecodeableExtraData::default();
    dec_extra_data.lazy_load = true;
    dec_extra_data.timestamp = last_modified_time_from_file(reader.get_ref()).unwrap();
    dec_extra_data.game_info = Some(game);

    let mut pack_dec_extra_data = dec_extra_data.clone();
    pack_dec_extra_data.disk_file_path = Some(path_1);

    let mut rfile = RFile::new_from_file(path_1).unwrap();
    rfile.file_type = FileType::Pack;
    let mut decoded = rfile.decode(&Some(pack_dec_extra_data.clone()), false, true).unwrap().unwrap();

    match decoded {
        RFileDecoded::Pack(ref mut pack) => {
            for file in pack.files_mut().values_mut() {
                file.decode(&Some(dec_extra_data.clone()), true, true).unwrap();
            }

            let mut encodeable_extra_data = EncodeableExtraData::new_from_game_info(game);
            encodeable_extra_data.test_mode = true;

            let mut after = vec![];
            pack.encode(&mut after, &Some(encodeable_extra_data)).unwrap();

            let mut writer = BufWriter::new(File::create(path_2).unwrap());
            writer.write_all(&after).unwrap();

            assert_eq!(before, after);
        }
        _ => panic!("Incorrect file type"),
    }
}

#[test]
fn test_enclosed_extract_path_cases() {
    let base = Path::new("extract_base");
    let cases = [
        // Safe relative container paths.
        ("db/units_tables/data__", true),
        ("readme.txt", true),
        ("a/.hidden", true),
        ("..foo/bar.txt", true),
        ("data/my:file?.txt", true),

        // Empty, dot-only, and slash edge cases (Go filepath.Localize / zip-rs).
        ("", false),
        (".", false),
        ("..", false),
        ("/", false),
        ("db/folder/", false),
        ("a//b.txt", false),
        ("a/./b.txt", false),
        ("a/..", false),

        // Parent traversal.
        ("../outside.txt", false),
        ("a/../b.txt", false),
        ("a/b/../../../outside.txt", false),
        ("a/../b:/../../c", false),

        // Absolute Unix and UNC paths.
        ("/etc/passwd", false),
        ("//server/share/file.txt", false),

        // Backslashes and Windows verbatim/device prefixes (zip-rs path.rs).
        (r"\", false),
        (r"\Windows\evil.dll", false),
        (r"..\outside.txt", false),
        (r"a\..\..\outside.txt", false),
        (r"\\server\share\file.txt", false),
        (r"\\?\C:\foo\bar.txt", false),
        (r"\\?\C:\../b", false),
        (r"\\?\UNC\server\share\../b", false),
        (r"\\.\C:\foo\bar.txt", false),

        // Windows drive prefixes anywhere in the path (zip-rs path.rs).
        ("C:", false),
        ("C:/Windows/evil.dll", false),
        ("C:evil.bat", false),
        ("/c:x", false),
        ("./c:x", false),
        ("b/c:x", false),
        ("b/c:", false),
        ("b/C:/y", false),
        ("b/c:..", false),

        // Windows trailing dot/space variants.
        ("a/.. /outside.txt", false),
        ("a/.../outside.txt", false),
        ("a/ .. /outside.txt", false),

        // NUL bytes.
        ("\0", false),
        ("foo\0bar.txt", false),
    ];

    for (path, expected_ok) in cases {
        let result = enclosed_extract_path(base, path);
        if expected_ok {
            assert_eq!(result.unwrap(), base.join(path), "expected '{path}' to be accepted");
        } else {
            assert!(matches!(result, Err(RLibError::InvalidExtractPath(_))), "expected '{path}' to be rejected");
        }
    }
}

#[test]
fn test_extract_file_rejects_traversal_path() {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("out");
    let mut pack = Pack::default();
    pack.insert(RFile::new_from_vec(b"payload", FileType::Text, 0, "../escaped.txt")).unwrap();

    let result = pack.extract(ContainerPath::File("../escaped.txt".to_owned()), &dest, true, &None, false, false, &None);

    assert!(matches!(result, Err(RLibError::InvalidExtractPath(_))));
    assert!(!root.path().join("escaped.txt").exists());
    assert!(!dest.exists());
}

#[test]
fn test_extract_folder_rejects_traversal_before_writing_anything() {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("out");
    let mut pack = Pack::default();
    pack.insert(RFile::new_from_vec(b"safe", FileType::Text, 0, "script/ok.lua")).unwrap();
    pack.insert(RFile::new_from_vec(b"payload", FileType::Text, 0, "script/../../escaped.lua")).unwrap();

    let result = pack.extract(ContainerPath::Folder(String::new()), &dest, true, &None, false, false, &None);

    assert!(matches!(result, Err(RLibError::InvalidExtractPath(_))));
    assert!(!root.path().join("escaped.lua").exists());
    assert!(!dest.join("script/ok.lua").exists());
}

#[test]
fn test_extract_allows_safe_file_and_flat_mode() {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("out");
    let mut pack = Pack::default();
    pack.insert(RFile::new_from_vec(b"hello", FileType::Text, 0, "script/ok.lua")).unwrap();

    // Leading slash in the lookup argument still resolves `script/ok.lua`.
    let extracted = pack.extract(ContainerPath::File("/script/ok.lua".to_owned()), &dest, true, &None, false, false, &None).unwrap();
    assert_eq!(extracted, vec![dest.join("script/ok.lua")]);
    assert_eq!(std::fs::read(&extracted[0]).unwrap(), b"hello");

    // Flat extraction (`keep_container_path_structure = false`) writes directly to the caller's target path.
    let flat_target = root.path().join("flat.lua");
    let extracted_flat = pack.extract(ContainerPath::File("script/ok.lua".to_owned()), &flat_target, false, &None, false, false, &None).unwrap();
    assert_eq!(extracted_flat, vec![flat_target.clone()]);
    assert_eq!(std::fs::read(&flat_target).unwrap(), b"hello");
}

#[cfg(feature = "format_animpack")]
#[test]
fn test_animpack_extract_rejects_traversal_path() {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("out");
    let mut animpack = AnimPack::default();
    animpack.insert(RFile::new_from_vec(b"payload", FileType::Unknown, 0, "../escaped.anim")).unwrap();

    let result = animpack.extract(ContainerPath::Folder(String::new()), &dest, true, &None, false, false, &None);

    assert!(matches!(result, Err(RLibError::InvalidExtractPath(_))));
    assert!(!root.path().join("escaped.anim").exists());
}
