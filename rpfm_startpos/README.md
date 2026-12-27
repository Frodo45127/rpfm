# rpfm_startpos

Generation of campaign startposes (`startpos.esf`) without launching the game, and extraction of the `start_pos_*` tables they're built from, on top of `rpfm_lib`.

> For user-facing project info (installation, building instructions, FAQ, contributing), see the [workspace README](../README.md) and the [manual][manual].
>
> This README targets developers consuming or working on the crate.

[manual]: https://frodo45127.github.io/rpfm/manual/

## Using it

The crate doesn't know how the game's files are loaded: implement `generator::StartposFiles` over yours. `rpfm_extensions::startpos::PackAndGame` is RPFM's, over a pack and the dependencies cache.

- `generator::load_tables` loads the tables of a build, `validation::validate` checks them, and `generator::generate_startpos` writes the startpos.
- `extract::extract_tables` returns the tables a startpos was built from.
- `generator::GameLayouts` gets the record layouts both need from the game's own startposes.

## Tests

The tests that compare with the game's data are ignored by default: see `src/startpos_test.rs` for the files they need.
