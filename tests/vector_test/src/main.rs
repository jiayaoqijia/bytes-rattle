// Copyright 2026 The bytes-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Runs the programs in the files named on the command line, which tests/oracle wrote, and compares what each step
// gives with what the Rust crate gave. Capacities are compared too.

use bytes::{Buf, BufMut, Bytes, BytesMut};
use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::Bound;

// The parts of a text between these bytes.
fn parts(text: &[u8], end: u8) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= text.len() {
        if i == text.len() || text[i] == end {
            all.push(&text[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn wide(shown: &[u8]) -> u128 {
    let mut n: u128 = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as u128;
    }
    n
}

fn signed(shown: &[u8]) -> i128 {
    if !shown.is_empty() && shown[0] == b'-' {
        let n = wide(&shown[1..]);
        if n == 1u128 << 127 { i128::MIN } else { -(n as i128) }
    } else {
        wide(shown) as i128
    }
}

fn digit(c: u8) -> u8 {
    if c < b'a' { c - b'0' } else { c - b'a' + 10 }
}

// `x` and two hex digits for each byte.
fn bytes_of(shown: &[u8]) -> Vec<u8> {
    let mut all: Vec<u8> = Vec::new();
    let mut i = 1;
    while i < shown.len() {
        all.push(digit(shown[i]) * 16 + digit(shown[i + 1]));
        i += 2;
    }
    all
}

fn decimal(all: &mut Vec<u8>, n: u128) {
    if n >= 10 {
        decimal(all, n / 10);
    }
    all.push(b'0' + (n % 10) as u8);
}

fn decimal_signed(all: &mut Vec<u8>, n: i128) {
    if n < 0 {
        all.push(b'-');
        decimal(all, n.unsigned_abs());
    } else {
        decimal(all, n as u128);
    }
}

fn hex(all: &mut Vec<u8>, bytes: &[u8]) {
    let digits = b"0123456789abcdef";
    all.push(b'x');
    for &byte in bytes {
        all.push(digits[(byte >> 4) as usize]);
        all.push(digits[(byte & 15) as usize]);
    }
}

// Up to 64 bytes in full, and more as their number and their FNV-1a hash, as in tests/oracle.
fn seen(all: &mut Vec<u8>, bytes: &[u8]) {
    if bytes.len() <= 64 {
        hex(all, bytes);
        return;
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash = (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
    }
    all.push(b'#');
    decimal(all, bytes.len() as u128);
    all.push(b'-');
    let digits = b"0123456789abcdef";
    let mut shift = 64;
    while shift > 0 {
        shift -= 4;
        all.push(digits[((hash >> shift) & 15) as usize]);
    }
}

fn space(all: &mut Vec<u8>) {
    if !all.is_empty() {
        all.push(b' ');
    }
}

fn mut_seen(all: &mut Vec<u8>, m: &BytesMut) {
    space(all);
    seen(all, m);
    all.push(b' ');
    decimal(all, m.capacity() as u128);
}

fn bytes_seen(all: &mut Vec<u8>, b: &Bytes) {
    space(all);
    seen(all, b);
}

fn statics(which: usize) -> &'static [u8] {
    match which {
        0 => b"",
        1 => b"static",
        2 => b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09",
        _ => b"hello world",
    }
}

fn put_int(m: &mut BytesMut, kind: usize, shown: &[u8]) -> bool {
    let negative = !shown.is_empty() && shown[0] == b'-';
    let n = if negative { 0 } else { wide(shown) };
    let i = signed(shown);
    if m.remaining_mut() < 16 {
        return false;
    }
    match kind {
        0 => m.put_u8(n as u8),
        1 => m.put_i8(i as i8),
        2 => m.put_u16(n as u16),
        3 => m.put_u16_le(n as u16),
        4 => m.put_i16(i as i16),
        5 => m.put_i16_le(i as i16),
        6 => m.put_u32(n as u32),
        7 => m.put_u32_le(n as u32),
        8 => m.put_i32(i as i32),
        9 => m.put_i32_le(i as i32),
        10 => m.put_u64(n as u64),
        11 => m.put_u64_le(n as u64),
        12 => m.put_i64(i as i64),
        13 => m.put_i64_le(i as i64),
        14 => m.put_u128(n),
        15 => m.put_u128_le(n),
        16 => m.put_i128(i),
        _ => m.put_i128_le(i),
    }
    true
}

// Reads one integer of this kind, if there are enough bytes, and writes it.
fn get_int<B: Buf>(all: &mut Vec<u8>, buf: &mut B, kind: usize) -> bool {
    let left = buf.remaining();
    space(all);
    if kind == 0 && left >= 1 {
        decimal(all, buf.get_u8() as u128);
    } else if kind == 1 && left >= 1 {
        decimal_signed(all, buf.get_i8() as i128);
    } else if kind == 2 && left >= 2 {
        decimal(all, buf.get_u16() as u128);
    } else if kind == 3 && left >= 2 {
        decimal(all, buf.get_u16_le() as u128);
    } else if kind == 4 && left >= 2 {
        decimal_signed(all, buf.get_i16() as i128);
    } else if kind == 5 && left >= 2 {
        decimal_signed(all, buf.get_i16_le() as i128);
    } else if kind == 6 && left >= 4 {
        decimal(all, buf.get_u32() as u128);
    } else if kind == 7 && left >= 4 {
        decimal(all, buf.get_u32_le() as u128);
    } else if kind == 8 && left >= 4 {
        decimal_signed(all, buf.get_i32() as i128);
    } else if kind == 9 && left >= 4 {
        decimal_signed(all, buf.get_i32_le() as i128);
    } else if kind == 10 && left >= 8 {
        decimal(all, buf.get_u64() as u128);
    } else if kind == 11 && left >= 8 {
        decimal(all, buf.get_u64_le() as u128);
    } else if kind == 12 && left >= 8 {
        decimal_signed(all, buf.get_i64() as i128);
    } else if kind == 13 && left >= 8 {
        decimal_signed(all, buf.get_i64_le() as i128);
    } else if kind == 14 && left >= 16 {
        decimal(all, buf.get_u128());
    } else if kind == 15 && left >= 16 {
        decimal(all, buf.get_u128_le());
    } else if kind == 16 && left >= 16 {
        decimal_signed(all, buf.get_i128());
    } else if kind == 17 && left >= 16 {
        decimal_signed(all, buf.get_i128_le());
    } else {
        return false;
    }
    true
}

// The range from `a` to `e` of `b`, in one of seven ways of writing it, or nothing if that way can't write it.
fn slice_of(b: &Bytes, form: usize, a: usize, e: usize) -> Option<Bytes> {
    let len = b.len();
    if a > e || e > len {
        return None;
    }
    if form == 0 {
        Some(b.slice(a..e))
    } else if form == 1 && e > 0 {
        Some(b.slice(a..=e - 1))
    } else if form == 2 && a == 0 {
        Some(b.slice(..e))
    } else if form == 3 && e == len {
        Some(b.slice(a..))
    } else if form == 4 && a == 0 && e == len {
        Some(b.slice(..))
    } else if form == 5 && a == 0 && e > 0 {
        Some(b.slice(..=e - 1))
    } else if form == 6 && a > 0 {
        Some(b.slice((Bound::Excluded(a - 1), Bound::Excluded(e))))
    } else {
        None
    }
}

fn order(all: &mut Vec<u8>, o: Ordering) {
    space(all);
    all.push(match o {
        Ordering::Less => b'<',
        Ordering::Equal => b'=',
        Ordering::Greater => b'>',
    });
}

fn hash_of(b: &Bytes) -> u64 {
    let mut state = DefaultHasher::new();
    b.hash(&mut state);
    state.finish()
}

struct State {
    m: Vec<BytesMut>,
    b: Vec<Bytes>,
}

// Does one step, and gives what it gave, written as tests/oracle writes it.
fn step(s: &mut State, w: &Vec<&[u8]>) -> Vec<u8> {
    let mut all: Vec<u8> = Vec::new();
    let op = w[0];
    let at = |n: usize| number(w[n]);
    if op == b"mw" {
        s.m[at(1)] = BytesMut::with_capacity(at(2));
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mn" {
        s.m[at(1)] = BytesMut::new();
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mf" {
        s.m[at(1)] = BytesMut::from(&bytes_of(w[2])[..]);
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mp" {
        let i = at(1);
        let bytes = bytes_of(w[2]);
        if s.m[i].remaining_mut() < bytes.len() {
            return b"full".to_vec();
        }
        s.m[i].put_slice(&bytes);
        mut_seen(&mut all, &s.m[i]);
    } else if op == b"me" {
        s.m[at(1)].extend_from_slice(&bytes_of(w[2]));
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mr" {
        s.m[at(1)].reserve(at(2));
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mc" {
        let done = s.m[at(1)].try_reclaim(at(2));
        all.push(if done { b'1' } else { b'0' });
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mz" {
        s.m[at(1)].resize(at(2), at(3) as u8);
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mt" {
        s.m[at(1)].truncate(at(2));
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"ml" {
        s.m[at(1)].clear();
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mo" || op == b"ms" || op == b"mx" {
        let (i, j) = (at(1), at(2));
        let other = if op == b"mo" {
            let n = at(3);
            if n > s.m[i].capacity() {
                return b"outside".to_vec();
            }
            s.m[i].split_off(n)
        } else if op == b"ms" {
            let n = at(3);
            if n > s.m[i].len() {
                return b"outside".to_vec();
            }
            s.m[i].split_to(n)
        } else {
            s.m[i].split()
        };
        s.m[j] = other;
        mut_seen(&mut all, &s.m[i]);
        mut_seen(&mut all, &s.m[j]);
    } else if op == b"mu" {
        let (i, j) = (at(1), at(2));
        let other = std::mem::replace(&mut s.m[j], BytesMut::new());
        s.m[i].unsplit(other);
        mut_seen(&mut all, &s.m[i]);
        mut_seen(&mut all, &s.m[j]);
    } else if op == b"mk" {
        s.m[at(1)][at(2)] = at(3) as u8;
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"mq" {
        let (i, k) = (at(1), at(2));
        s.b[k] = std::mem::replace(&mut s.m[i], BytesMut::new()).freeze();
        mut_seen(&mut all, &s.m[i]);
        bytes_seen(&mut all, &s.b[k]);
    } else if op == b"mi" {
        if !put_int(&mut s.m[at(1)], at(2), w[3]) {
            return b"full".to_vec();
        }
        mut_seen(&mut all, &s.m[at(1)]);
    } else if op == b"ma" {
        let (i, n) = (at(1), at(2));
        if n > s.m[i].remaining() {
            return b"outside".to_vec();
        }
        s.m[i].advance(n);
        mut_seen(&mut all, &s.m[i]);
    } else if op == b"mg" {
        let i = at(1);
        if !get_int(&mut all, &mut s.m[i], at(2)) {
            return b"short".to_vec();
        }
        mut_seen(&mut all, &s.m[i]);
    } else if op == b"bf" {
        let bytes = bytes_of(w[3]);
        let k = at(1);
        s.b[k] = match at(2) {
            0 => Bytes::copy_from_slice(&bytes),
            1 => Bytes::from(bytes),
            _ => {
                let mut text = String::new();
                for &c in &bytes {
                    text.push((b'a' + c % 26) as char);
                }
                Bytes::from(text)
            }
        };
        bytes_seen(&mut all, &s.b[k]);
    } else if op == b"bs" {
        let k = at(1);
        s.b[k] = if w[3] == b"1" { Bytes::new() } else { Bytes::from_static(statics(at(2))) };
        bytes_seen(&mut all, &s.b[k]);
    } else if op == b"bk" {
        let (k, l) = (at(1), at(2));
        s.b[l] = s.b[k].clone();
        bytes_seen(&mut all, &s.b[k]);
        bytes_seen(&mut all, &s.b[l]);
    } else if op == b"bl" {
        let (k, l) = (at(1), at(2));
        match slice_of(&s.b[k], at(3), at(4), at(5)) {
            Some(part) => s.b[l] = part,
            None => return b"outside".to_vec(),
        }
        bytes_seen(&mut all, &s.b[l]);
    } else if op == b"bo" || op == b"bp" {
        let (k, l, n) = (at(1), at(2), at(3));
        if n > s.b[k].len() {
            return b"outside".to_vec();
        }
        s.b[l] = if op == b"bo" { s.b[k].split_off(n) } else { s.b[k].split_to(n) };
        bytes_seen(&mut all, &s.b[k]);
        bytes_seen(&mut all, &s.b[l]);
    } else if op == b"bt" {
        s.b[at(1)].truncate(at(2));
        bytes_seen(&mut all, &s.b[at(1)]);
    } else if op == b"bz" {
        s.b[at(1)].clear();
        bytes_seen(&mut all, &s.b[at(1)]);
    } else if op == b"ba" {
        let (k, n) = (at(1), at(2));
        if n > s.b[k].remaining() {
            return b"outside".to_vec();
        }
        s.b[k].advance(n);
        bytes_seen(&mut all, &s.b[k]);
    } else if op == b"bg" {
        let k = at(1);
        if !get_int(&mut all, &mut s.b[k], at(2)) {
            return b"short".to_vec();
        }
        bytes_seen(&mut all, &s.b[k]);
    } else if op == b"bq" {
        let (x, y) = (&s.b[at(1)], &s.b[at(2)]);
        all.push(if x == y { b'1' } else { b'0' });
        order(&mut all, x.cmp(y));
        order(&mut all, x.partial_cmp(y).unwrap());
        if x == y && hash_of(x) != hash_of(y) {
            return b"hashes differ".to_vec();
        }
    } else if op == b"sg" {
        let bytes = bytes_of(w[2]);
        let mut slice: &[u8] = &bytes;
        if !get_int(&mut all, &mut slice, at(1)) {
            return b"short".to_vec();
        }
        space(&mut all);
        seen(&mut all, slice);
    } else {
        return b"unknown".to_vec();
    }
    all
}

// Runs each program from empty slots, and counts the steps that give what the crate gave.
fn replay(data: &[u8]) -> (usize, usize) {
    let (mut passed, mut failed) = (0, 0);
    let mut s = State { m: Vec::new(), b: Vec::new() };
    for line in parts(data, b'\n') {
        if line.is_empty() {
            continue;
        }
        let words = parts(line, b' ');
        if words[0] == b"case" {
            s = State { m: Vec::new(), b: Vec::new() };
            for _ in 0..4 {
                s.m.push(BytesMut::new());
                s.b.push(Bytes::new());
            }
            continue;
        }
        let mut split = 0;
        while words[split] != b";" {
            split += 1;
        }
        let asked: Vec<&[u8]> = words[..split].to_vec();
        let mut expected: Vec<u8> = Vec::new();
        for word in &words[split + 1..] {
            space(&mut expected);
            expected.extend_from_slice(word);
        }
        let got = step(&mut s, &asked);
        if got == expected {
            passed += 1;
        } else {
            failed += 1;
            if failed < 10 {
                println!("failed: {}", String::from_utf8_lossy(line));
                println!("   got: {}", String::from_utf8_lossy(&got));
            }
        }
    }
    (passed, failed)
}

fn main() {
    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("{passed} passed, {failed} failed");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
