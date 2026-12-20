// Copyright 2026 The bytes-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! The same benchmark, with the Rust crate.

#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}
