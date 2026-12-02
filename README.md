# doctrine--event-manager-rs

An unofficial partial Rust port of [doctrine/event-manager](https://github.com/doctrine/event-manager). The upstream revision and current scope are recorded in `parity/packages.tsv` and the [crate README](crates/php2rust-doctrine-event-manager/README.md).

Not affiliated with or endorsed by the Doctrine Project. See LICENSE and LICENSE-UPSTREAM for the MIT licenses and copyright notices.

## Checks

`python scripts/port_check.py` (from any directory) runs every local check:
`cargo +nightly fmt --all --check` (rustfmt.toml has nightly-only options),
then `python scripts/dev_check.py full` (script self-tests, `cargo fmt --check`,
`cargo clippy --workspace --all-targets -- -D warnings` with and without
`--all-features`, `cargo test --workspace --all-features`, and the sources,
parity and classes checks). It runs them all and lists the failures at the end.
