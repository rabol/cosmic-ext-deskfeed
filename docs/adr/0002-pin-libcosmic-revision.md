# 0002. Pin libcosmic to a reviewed revision

- Status: Accepted
- Date: 2026-10-17

## Context

The COSMIC app template depends on libcosmic as a Git dependency without a revision, so `cargo update` can move to any new upstream commit. The spec (§2, §11) requires Git dependencies pinned to reviewed revisions, a committed `Cargo.lock`, and a documented libcosmic revision.

## Decision

Pin `libcosmic` in `Cargo.toml` with `rev = "e1f2cd2e52226aa50d59bb2cd6d43ffe290106ed"` (libcosmic `master`, committed 2026-10-14, "fix(text_input): remove capture_escape property"). This is the revision the template resolved when the project was generated, so pinning it changes no code. `cargo check` passes with it on Rust 1.99.0.

Also remove the template's `markdown` and `qr_code` features, which the app does not use (4 fewer packages in `Cargo.lock`; see [ADR 0003](0003-essential-dependencies.md)). Keep `about`, `single-instance`, `wgpu` and `xdg-portal`.

To update libcosmic: change `rev`, run `cargo update -p libcosmic`, build and run the app, check the libcosmic changes for anything that affects us, and record the new revision here or in a new ADR.

## Consequences

- Builds are reproducible from `Cargo.toml` and `Cargo.lock`.
- libcosmic fixes arrive only through deliberate updates.
- The minimum supported Rust version still has to be decided and documented (§11).

## Update (2026-12-05): 93eb5d7

Moved to `93eb5d71aa748795465b2ec2e8f3f2f845c967ae` (libcosmic `master`, 2026-12-03, "fix(app): keep left padding when the overlay context drawer is open"), 42 commits after e1f2cd2. What touched Deskfeed:

- **zbus 6** (`feat: update to zbus 6`): libcosmic now uses zbus 6. Deskfeed stays on zbus 5: ksni (the tray, 0.3.8 the newest) and atspi still need 5, so moving would keep two zbus versions anyway, and zbus 6 removes the blocking API, renames `Value` to `Variant` and changes the error types, which would rewrite the keyring, tray, single-instance and keep-awake code. No zbus types pass between libcosmic and Deskfeed. Look again when ksni moves to zbus 6.
- **jiff 1.0, base64 0.23, dirs 7, roxmltree 0.21, getrandom 0.4:** libcosmic's dependencies moved, so Deskfeed's own did too, to build one version of each. Code changes: `jiff::Zoned` is `ZonedDateTime` (`to_zoned_datetime`), and roxmltree's `ParsingOptions` has `entity_resolver` (`None`: the feed's external entities stay unresolved). base64 0.22 and roxmltree 0.20 remain only through libcosmic's usvg and fontconfig-parser.
- **cosmic-client-toolkit unpinned**, iced updated twice: no code change; `just session-checks` (workspaces, full screen, keep-awake with real FreeRDP windows) passed on COSMIC 1.12.
- The rest (cosmic-launch, theme and nav-bar changes, translations) needs nothing here.

Checked with Rust 1.100.1: formatting, strict clippy, all tests, `cargo deny`, rust-analyzer 2026-11-30 with no errors, a build with Rust 1.93 (`rust-version`), the release build with its desktop entry and AppStream checks, `--check`, and the session checks.

