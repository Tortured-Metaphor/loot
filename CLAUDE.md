# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

- Build: `cargo build` (release: `cargo build --release`)
- Run: `cargo run -- [args]` (e.g. `cargo run -- --crit --sell -c 3`)
- Lint: `cargo clippy`
- Format: `cargo fmt`
- Tests: `cargo test` (single: `cargo test <name>`) — no tests currently exist

## Architecture

Single-binary Rust CLI (`src/main.rs`, ~250 lines). Structure:

- **`Cli`** (clap derive): flags `--crit`, `--sell`, `-c/--count`.
- **`Rarity`** enum (Common → Legendary) owns its ANSI color code and icon; rolled probabilistically in `roll_rarity` (or forced Legendary via `--crit`).
- **`LootDrop`** struct composes a drop from four word-banks (adjectives, items, titles, flavors) plus 1–3 stat lines drawn from positive/negative stat pools. Rarity determines stat count and (in `gold_value`) the appraisal range.
- **`Display for LootDrop`** handles all rendering, including ANSI color/dim escapes. The `main` loop generates `count` drops and optionally prints a gold appraisal per drop.

Content to extend (adjectives, items, titles, positive/negative stats, flavors) lives as inline `Vec<&str>` literals inside `generate_loot`. Adding variety = editing those vectors.
