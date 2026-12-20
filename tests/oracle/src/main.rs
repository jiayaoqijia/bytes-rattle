// Copyright 2026 The bytes-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random programs of buffer operations, with what the Rust crate gives after each step.
//
// A program starts with a line `case N`. It has four `BytesMut` slots, `m0` to `m3`, and four `Bytes` slots, `b0` to
// `b3`, which start empty. Each line after it is one step: the operation and its numbers, then `;`, then what the
// crate gave. A `BytesMut` is shown as its bytes and its capacity, a `Bytes` as its bytes, and a list of bytes as `x`
// and two hex digits for each, or `x` alone if it is empty. The operations are those of `step` below. The program
// asks only what the crate allows, so no step panics.

use bytes::{Buf, BufMut, Bytes, BytesMut};
use std::cmp::Ordering;
use std::fmt::Write;
use std::ops::Bound;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    fn upto(&mut self, limit: usize) -> usize {
        self.below(limit + 1)
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        let small = self.below(3) == 0;
        (0..len).map(|_| if small { b'a' + self.below(3) as u8 } else { self.below(256) as u8 }).collect()
    }

    // A length: mostly short, sometimes about a kibibyte, which the crate treats otherwise.
    fn size(&mut self) -> usize {
        match self.below(40) {
            0 => 1000 + self.below(2000),
            1..=8 => 16 + self.below(100),
            _ => self.below(16),
        }
    }
}

fn shown(bytes: &[u8]) -> String {
    let mut all = "x".to_string();
    for byte in bytes {
        write!(all, "{byte:02x}").unwrap();
    }
    all
}

// What a step gave: up to 64 bytes in full, and more as their number and their FNV-1a hash.
fn seen(bytes: &[u8]) -> String {
    if bytes.len() <= 64 {
        return shown(bytes);
    }
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash = (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
    }
    format!("#{}-{hash:016x}", bytes.len())
}

static STATICS: [&[u8]; 4] = [b"", b"static", b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09", b"hello world"];

struct State {
    m: Vec<BytesMut>,
    b: Vec<Bytes>,
}

fn mut_shown(m: &BytesMut) -> String {
    format!("{} {}", seen(m), m.capacity())
}

// Writes one integer of this kind, and gives the number that it wrote.
fn put_int(m: &mut BytesMut, kind: usize, random: &mut Random) -> String {
    let wide = ((random.0 as u128) << 64) | random.0.rotate_left(17) as u128;
    let random = wide >> random.below(128);
    match kind {
        0 => { let n = random as u8; m.put_u8(n); n.to_string() }
        1 => { let n = random as i8; m.put_i8(n); n.to_string() }
        2 => { let n = random as u16; m.put_u16(n); n.to_string() }
        3 => { let n = random as u16; m.put_u16_le(n); n.to_string() }
        4 => { let n = random as i16; m.put_i16(n); n.to_string() }
        5 => { let n = random as i16; m.put_i16_le(n); n.to_string() }
        6 => { let n = random as u32; m.put_u32(n); n.to_string() }
        7 => { let n = random as u32; m.put_u32_le(n); n.to_string() }
        8 => { let n = random as i32; m.put_i32(n); n.to_string() }
        9 => { let n = random as i32; m.put_i32_le(n); n.to_string() }
        10 => { let n = random as u64; m.put_u64(n); n.to_string() }
        11 => { let n = random as u64; m.put_u64_le(n); n.to_string() }
        12 => { let n = random as i64; m.put_i64(n); n.to_string() }
        13 => { let n = random as i64; m.put_i64_le(n); n.to_string() }
        14 => { let n = random; m.put_u128(n); n.to_string() }
        15 => { let n = random; m.put_u128_le(n); n.to_string() }
        16 => { let n = random as i128; m.put_i128(n); n.to_string() }
        _ => { let n = random as i128; m.put_i128_le(n); n.to_string() }
    }
}

const WIDTHS: [usize; 18] = [1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 8, 8, 8, 8, 16, 16, 16, 16];

fn get_int<B: Buf>(buf: &mut B, kind: usize) -> String {
    match kind {
        0 => buf.get_u8().to_string(),
        1 => buf.get_i8().to_string(),
        2 => buf.get_u16().to_string(),
        3 => buf.get_u16_le().to_string(),
        4 => buf.get_i16().to_string(),
        5 => buf.get_i16_le().to_string(),
        6 => buf.get_u32().to_string(),
        7 => buf.get_u32_le().to_string(),
        8 => buf.get_i32().to_string(),
        9 => buf.get_i32_le().to_string(),
        10 => buf.get_u64().to_string(),
        11 => buf.get_u64_le().to_string(),
        12 => buf.get_i64().to_string(),
        13 => buf.get_i64_le().to_string(),
        14 => buf.get_u128().to_string(),
        15 => buf.get_u128_le().to_string(),
        16 => buf.get_i128().to_string(),
        _ => buf.get_i128_le().to_string(),
    }
}

// The ends of a range from `a` to `b`, in one of seven ways of writing it.
fn slice_of(b: &Bytes, form: usize, a: usize, e: usize) -> Bytes {
    match form {
        0 => b.slice(a..e),
        1 => b.slice(a..=e - 1),
        2 => b.slice(..e),
        3 => b.slice(a..),
        4 => b.slice(..),
        5 => b.slice(..=e - 1),
        _ => b.slice((Bound::Excluded(a - 1), Bound::Excluded(e))),
    }
}

fn order(o: Ordering) -> &'static str {
    match o {
        Ordering::Less => "<",
        Ordering::Equal => "=",
        Ordering::Greater => ">",
    }
}

// One random step that the crate allows, and what it gives.
fn step(random: &mut Random, s: &mut State) -> String {
    let i = random.below(4);
    let j = (i + 1 + random.below(3)) % 4;
    let k = random.below(4);
    let l = (k + 1 + random.below(3)) % 4;
    match random.below(31) {
        0 => {
            let n = random.size();
            s.m[i] = BytesMut::with_capacity(n);
            format!("mw {i} {n} ; {}", mut_shown(&s.m[i]))
        }
        1 => {
            s.m[i] = BytesMut::new();
            format!("mn {i} ; {}", mut_shown(&s.m[i]))
        }
        2 => {
            let n = random.size();
            let bytes = random.bytes(n);
            s.m[i] = BytesMut::from(&bytes[..]);
            format!("mf {i} {} ; {}", shown(&bytes), mut_shown(&s.m[i]))
        }
        3 | 4 => {
            let n = random.size();
            let bytes = random.bytes(n);
            let put = random.below(2) == 0;
            if put { s.m[i].put_slice(&bytes) } else { s.m[i].extend_from_slice(&bytes) }
            format!("{} {i} {} ; {}", if put { "mp" } else { "me" }, shown(&bytes), mut_shown(&s.m[i]))
        }
        5 => {
            let n = random.size();
            s.m[i].reserve(n);
            format!("mr {i} {n} ; {}", mut_shown(&s.m[i]))
        }
        6 => {
            let n = random.size();
            let done = s.m[i].try_reclaim(n);
            format!("mc {i} {n} ; {} {}", done as u8, mut_shown(&s.m[i]))
        }
        7 => {
            let n = random.size();
            let v = random.below(256) as u8;
            s.m[i].resize(n, v);
            format!("mz {i} {n} {v} ; {}", mut_shown(&s.m[i]))
        }
        8 => {
            if random.below(4) == 0 {
                s.m[i].clear();
                return format!("ml {i} ; {}", mut_shown(&s.m[i]));
            }
            let n = random.upto(s.m[i].len() + 2);
            s.m[i].truncate(n);
            format!("mt {i} {n} ; {}", mut_shown(&s.m[i]))
        }
        9 | 10 => {
            let at = random.upto(s.m[i].capacity());
            s.m[j] = s.m[i].split_off(at);
            format!("mo {i} {j} {at} ; {} {}", mut_shown(&s.m[i]), mut_shown(&s.m[j]))
        }
        11 | 12 => {
            let at = random.upto(s.m[i].len());
            s.m[j] = s.m[i].split_to(at);
            format!("ms {i} {j} {at} ; {} {}", mut_shown(&s.m[i]), mut_shown(&s.m[j]))
        }
        13 => {
            s.m[j] = s.m[i].split();
            format!("mx {i} {j} ; {} {}", mut_shown(&s.m[i]), mut_shown(&s.m[j]))
        }
        14 | 15 => {
            let other = std::mem::take(&mut s.m[j]);
            s.m[i].unsplit(other);
            format!("mu {i} {j} ; {} {}", mut_shown(&s.m[i]), mut_shown(&s.m[j]))
        }
        16 => {
            let len = s.m[i].len();
            if len == 0 {
                return format!("mn {i} ; {}", { s.m[i] = BytesMut::new(); mut_shown(&s.m[i]) });
            }
            let at = random.below(len);
            let v = random.below(256) as u8;
            s.m[i][at] = v;
            format!("mk {i} {at} {v} ; {}", mut_shown(&s.m[i]))
        }
        17 => {
            s.b[k] = std::mem::take(&mut s.m[i]).freeze();
            format!("mq {i} {k} ; {} {}", mut_shown(&s.m[i]), seen(&s.b[k]))
        }
        18 => {
            let kind = random.below(18);
            let n = put_int(&mut s.m[i], kind, random);
            format!("mi {i} {kind} {n} ; {}", mut_shown(&s.m[i]))
        }
        19 => {
            let kind = random.below(18);
            if s.m[i].remaining() < WIDTHS[kind] {
                let n = random.upto(s.m[i].len());
                s.m[i].advance(n);
                return format!("ma {i} {n} ; {}", mut_shown(&s.m[i]));
            }
            let n = get_int(&mut s.m[i], kind);
            format!("mg {i} {kind} ; {n} {}", mut_shown(&s.m[i]))
        }
        20 => {
            let n = random.size();
            let bytes = random.bytes(n);
            let how = random.below(3);
            s.b[k] = match how {
                0 => Bytes::copy_from_slice(&bytes),
                1 => Bytes::from(bytes.clone()),
                _ => Bytes::from(bytes.iter().map(|&c| (b'a' + c % 26) as char).collect::<String>()),
            };
            format!("bf {k} {how} {} ; {}", shown(&bytes), seen(&s.b[k]))
        }
        21 => {
            let which = random.below(STATICS.len());
            let fresh = random.below(4) == 0;
            s.b[k] = if fresh { Bytes::new() } else { Bytes::from_static(STATICS[which]) };
            format!("bs {k} {which} {} ; {}", fresh as u8, seen(&s.b[k]))
        }
        22 => {
            s.b[l] = s.b[k].clone();
            format!("bk {k} {l} ; {} {}", seen(&s.b[k]), seen(&s.b[l]))
        }
        23 | 24 => {
            let len = s.b[k].len();
            let a = random.upto(len);
            let e = a + random.upto(len - a);
            let mut form = random.below(7);
            if (form == 1 || form == 5) && e == 0 || form == 6 && a == 0 {
                form = 0;
            }
            let (a, e) = match form {
                2 | 5 => (0, e),
                3 => (a, len),
                4 => (0, len),
                _ => (a, e),
            };
            s.b[l] = slice_of(&s.b[k], form, a, e);
            format!("bl {k} {l} {form} {a} {e} ; {}", seen(&s.b[l]))
        }
        25 => {
            let at = random.upto(s.b[k].len());
            s.b[l] = s.b[k].split_off(at);
            format!("bo {k} {l} {at} ; {} {}", seen(&s.b[k]), seen(&s.b[l]))
        }
        26 => {
            let at = random.upto(s.b[k].len());
            s.b[l] = s.b[k].split_to(at);
            format!("bp {k} {l} {at} ; {} {}", seen(&s.b[k]), seen(&s.b[l]))
        }
        27 => {
            if random.below(4) == 0 {
                s.b[k].clear();
                return format!("bz {k} ; {}", seen(&s.b[k]));
            }
            let n = random.upto(s.b[k].len() + 2);
            s.b[k].truncate(n);
            format!("bt {k} {n} ; {}", seen(&s.b[k]))
        }
        28 => {
            let kind = random.below(18);
            if s.b[k].remaining() < WIDTHS[kind] {
                let n = random.upto(s.b[k].len());
                s.b[k].advance(n);
                return format!("ba {k} {n} ; {}", seen(&s.b[k]));
            }
            let n = get_int(&mut s.b[k], kind);
            format!("bg {k} {kind} ; {n} {}", seen(&s.b[k]))
        }
        29 => {
            let (x, y) = (&s.b[k], &s.b[l]);
            format!("bq {k} {l} ; {} {} {}", (x == y) as u8, order(x.cmp(y)), order(x.partial_cmp(y).unwrap()))
        }
        _ => {
            let kind = random.below(18);
            let n = WIDTHS[kind] + random.below(4);
            let bytes = random.bytes(n);
            let mut slice: &[u8] = &bytes;
            let got = get_int(&mut slice, kind);
            format!("sg {kind} {} ; {got} {}", shown(&bytes), seen(slice))
        }
    }
}

fn main() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    let mut out = String::new();
    let mut steps = 0;
    let cases = 3000;
    for case in 0..cases {
        let mut s = State {
            m: (0..4).map(|_| BytesMut::new()).collect(),
            b: (0..4).map(|_| Bytes::new()).collect(),
        };
        writeln!(out, "case {case}").unwrap();
        for _ in 0..40 {
            let line = step(&mut random, &mut s);
            out.push_str(&line);
            out.push('\n');
            steps += 1;
        }
    }
    print!("{out}");
    eprintln!("{cases} programs, {steps} steps");
}
