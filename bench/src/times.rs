// Copyright 2026 The bytes-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the buffers' work. This file also compiles against the Rust crate `bytes`, with which it compares: see
// README.md.

use bytes::{Buf, BufMut, Bytes, BytesMut};
use std::hint::black_box;
use std::time::Instant;

// The least time of several runs, in microseconds, and a number that the work gave, which both versions should agree
// on.
struct Least {
    nanos: u64,
    check: usize,
}

fn report(name: &str, least: &Least) {
    let hundredths = least.nanos / 10;
    println!("{:<48} {:>9} {:>8}.{:02} us", name, least.check, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 30;
const MIB: usize = 1 << 20;

fn timed(name: &str, work: &dyn Fn() -> usize) {
    let mut least = Least { nanos: u64::MAX, check: 0 };
    for _ in 0..RUNS {
        let start = Instant::now();
        let check = work();
        let nanos = start.elapsed().as_nanos() as u64;
        least.nanos = if nanos < least.nanos { nanos } else { least.nanos };
        least.check = check;
    }
    report(name, &least);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

fn noise(len: usize) -> Vec<u8> {
    let mut all: Vec<u8> = Vec::new();
    let mut state: u64 = 20261220;
    for _ in 0..len {
        state = next(state);
        all.push((state >> 56) as u8);
    }
    all
}

// 1 MiB of integers, one at a time.
fn put_integers() -> usize {
    let mut buffer = BytesMut::with_capacity(MIB);
    let mut n: u32 = 0;
    while buffer.len() < MIB {
        buffer.put_u32_le(black_box(n));
        n += 1;
    }
    buffer.len()
}

// 1 MiB in pieces of 16 bytes, into a buffer that starts empty and grows.
fn grow_by_pieces(piece: &[u8]) -> usize {
    let mut buffer = BytesMut::new();
    while buffer.len() < MIB {
        buffer.extend_from_slice(black_box(piece));
    }
    buffer.len()
}

// Reads 1 MiB of integers back.
fn get_integers(data: &Bytes) -> usize {
    let mut buf = data.clone();
    let mut sum: u32 = 0;
    while buf.remaining() >= 4 {
        sum = sum.wrapping_add(buf.get_u32_le());
    }
    sum as usize
}

// The same from a slice.
fn get_integers_from_slice(data: &[u8]) -> usize {
    let mut buf = data;
    let mut sum: u32 = 0;
    while buf.remaining() >= 4 {
        sum = sum.wrapping_add(buf.get_u32_le());
    }
    sum as usize
}

// Cuts 1 MiB into frames of 64 bytes, as a decoder does, and freezes each.
fn frames(data: &[u8]) -> usize {
    let mut buffer = BytesMut::with_capacity(data.len());
    buffer.extend_from_slice(data);
    let mut count = 0;
    while buffer.len() >= 64 {
        let frame = buffer.split_to(64).freeze();
        count += black_box(&frame).len();
    }
    count
}

// A decoder's loop: read a chunk, split it off, drop it, and reuse the memory for the next.
fn reuse(chunk: &[u8]) -> usize {
    let mut buffer = BytesMut::with_capacity(4096);
    let mut count = 0;
    for _ in 0..4096 {
        buffer.reserve(chunk.len());
        buffer.extend_from_slice(chunk);
        let frame = buffer.split();
        count += black_box(&frame).len();
    }
    count + buffer.capacity()
}

// Splits a buffer and puts it back together, which takes no copy.
fn split_and_unsplit(data: &[u8]) -> usize {
    let mut buffer = BytesMut::with_capacity(data.len());
    buffer.extend_from_slice(data);
    let mut count = 0;
    for i in 0..100_000 {
        let at = i % data.len();
        if at <= buffer.capacity() {
            let back = buffer.split_off(at);
            count += back.len();
            buffer.unsplit(back);
        }
    }
    count
}

fn clones(data: &Bytes) -> usize {
    let mut count = 0;
    for _ in 0..1_000_000 {
        let other = black_box(data).clone();
        count += other.len();
    }
    count
}

fn slices(data: &Bytes) -> usize {
    let mut count = 0;
    for i in 0..1_000_000 {
        let at = i % 1024;
        if at + 100 <= data.len() {
            let part = black_box(data).slice(at..at + 100);
            count += part.len();
        }
    }
    count
}

fn from_vectors(data: &[u8]) -> usize {
    let mut count = 0;
    for i in 0..100_000 {
        let at = i % 1024;
        let bytes = Bytes::from(black_box(&data[at..at + 100]).to_vec());
        count += bytes.len();
    }
    count
}

fn copies(data: &[u8]) -> usize {
    let mut count = 0;
    for i in 0..100_000 {
        let at = i % 1024;
        let bytes = Bytes::copy_from_slice(black_box(&data[at..at + 100]));
        count += bytes.len();
    }
    count
}

fn compares(one: &Bytes, other: &Bytes) -> usize {
    let mut count = 0;
    for _ in 0..100 {
        if black_box(one) == black_box(other) {
            count += 1;
        }
    }
    count
}

pub fn all() {
    let data = noise(MIB);
    let shared = Bytes::from(data.clone());
    let copy = Bytes::copy_from_slice(&data);
    let piece = noise(16);
    let chunk = noise(1500);
    let mut integers = BytesMut::with_capacity(MIB);
    let mut n: u32 = 0;
    while integers.len() < MIB {
        integers.put_u32_le(n);
        n += 1;
    }
    let integers = integers.freeze();
    timed("put_u32_le, 1 MiB", &|| put_integers());
    timed("extend_from_slice by 16 bytes, 1 MiB", &|| grow_by_pieces(&piece));
    timed("get_u32_le from a Bytes, 1 MiB", &|| get_integers(&integers));
    timed("get_u32_le from a slice, 1 MiB", &|| get_integers_from_slice(&integers));
    timed("split_to and freeze, 64-byte frames of 1 MiB", &|| frames(&data));
    timed("reserve, extend 1500 bytes, split; 4096 times", &|| reuse(&chunk));
    timed("split_off and unsplit, 100000 times", &|| split_and_unsplit(&data[..4096]));
    timed("clone and drop a Bytes, 1000000 times", &|| clones(&shared));
    timed("slice of 100 bytes, 1000000 times", &|| slices(&shared));
    timed("Bytes::from(Vec) of 100 bytes, 100000 times", &|| from_vectors(&data));
    timed("copy_from_slice of 100 bytes, 100000 times", &|| copies(&data));
    timed("compare two equal 1 MiB Bytes, 100 times", &|| compares(&shared, &copy));
}
