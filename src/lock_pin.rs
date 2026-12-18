// SPDX-License-Identifier: MIT

//! libcosmic is pinned to a reviewed revision in Cargo.lock (spec §2,
//! ADR 0002 update 2026-12-18). Cargo.toml names it without `rev`, so a
//! plain `cargo update` could move it to libcosmic's newest commit; this
//! test fails then, so the move is a decision and not a side effect.
//!
//! To update libcosmic: `cargo update -p libcosmic --precise <commit>`,
//! read its changes, set [`REVIEWED_LIBCOSMIC`], and record it in ADR 0002.

/// The libcosmic commit last reviewed (ADR 0002).
const REVIEWED_LIBCOSMIC: &str = "b126d48f19c658ee51058606ef1d65f783c9e74d";

/// Every libcosmic commit Cargo.lock names, from its `source` lines.
fn libcosmic_commits(lock: &str) -> Vec<&str> {
    let mut commits: Vec<&str> = lock
        .lines()
        .filter_map(|l| l.strip_prefix("source = \"git+https://github.com/pop-os/libcosmic"))
        .filter_map(|rest| rest.rsplit_once('#'))
        .map(|(_, commit)| commit.trim_end_matches('"'))
        .collect();
    commits.sort_unstable();
    commits.dedup();
    commits
}

#[test]
fn libcosmic_is_the_reviewed_revision() {
    let commits = libcosmic_commits(include_str!("../Cargo.lock"));
    assert_eq!(
        commits,
        [REVIEWED_LIBCOSMIC],
        "Cargo.lock has another libcosmic revision than the reviewed one (src/lock_pin.rs)"
    );
}

#[test]
fn reads_every_libcosmic_source_form() {
    let lock = concat!(
        "source = \"git+https://github.com/pop-os/libcosmic#aaa\"\n",
        "source = \"git+https://github.com/pop-os/libcosmic.git?rev=bbb#bbb\"\n",
        "source = \"git+https://github.com/pop-os/libcosmic#aaa\"\n",
        "source = \"git+https://github.com/pop-os/cosmic-protocols#ccc\"\n",
    );
    assert_eq!(libcosmic_commits(lock), ["aaa", "bbb"]);
}
