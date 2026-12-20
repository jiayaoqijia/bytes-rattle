// Copyright 2026 The bytes-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark, in a program that starts a thread, so that its atomic operations stay atomic.

mod times;

fn main() {
    let _ = std::thread::spawn(|| {}).join();
    times::all();
}
