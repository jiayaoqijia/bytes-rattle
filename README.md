<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">bytes-rattle</h1>

<p align="center">
  <strong>Byte buffers that share their memory without copying, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/tokio-rs/bytes"><code>bytes</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20bytes%201.12.2-120%2C000%20steps-blue" alt="tested against bytes 1.12.2: 120,000 steps" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/tokio-rs/bytes"><img src="https://img.shields.io/badge/port%20of-bytes-dea584?logo=rust&amp;logoColor=white" alt="port of: bytes" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

This library holds bytes for network code and parsers. A `BytesMut` is a buffer that grows, like a `Vec<u8>`. When a
message in it is complete, `split_to` cuts it off and `freeze` makes it a `Bytes`, which any number of handles can
share. Cloning, slicing and splitting copy no bytes: the handles share the memory, and it is freed when the last one is
gone. `Buf` and `BufMut` read and write integers in either byte order.

```rust
use bytes::{Buf, BufMut, Bytes, BytesMut};

let mut message = BytesMut::with_capacity(64);
message.put_u16(0x0102);
message.put_u32_le(5);
message.put_slice(b"hello world");

let mut frozen = message.freeze();  // no copy
let copy = frozen.clone();          // no copy either
assert!(frozen.get_u16() == 0x0102);
let count = frozen.get_u32_le() as usize;
let word = frozen.slice(0..count);  // shares the memory
assert!(word == Bytes::from_static(b"hello") && copy.len() == 17);
```

| Claim | Basis |
|:--|:--|
| Each function gives the bytes that the crate's documentation says, and writing through one handle never changes another | **Proved**, for all bytes and all sequences of calls |
| No program that uses it reads or writes memory that it shouldn't, or uses memory after it was freed, or frees it twice | **Proved**, for each program that Rattle builds |
| It gives the same bytes and the same capacities as the Rust crate, in 3,000 random programs of 40 steps | **Tested** |
| In a program with one thread, clones and slices take a quarter of the Rust crate's time, and with more threads as long. Most other functions take 1.0 to 1.9 times as long. Reading integers one at a time takes 5.5 times as long from a slice, and 36 times from a `Bytes` | **Measured**, on one machine. [The benchmarks](#benchmarks) say why |
| Each piece of memory is freed in the end, and how long a function takes | **No claim** |

**Related work.** [MacHatter1/rattle-bytes](https://github.com/MacHatter1/rattle-bytes/tree/98c07161c89a4215feb3e79b1b2eec03939fade2)
is another library in Rattle with a similar name. It reads and writes integers in slices, as the Rust crate
`byteorder` does, and has no shared buffers. [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/b1218c7856fd1283310aed1ade3da6bc447647a9)
has a ring buffer of bytes. Rattle's standard library has `Vec<u8>`, `Arc` and `Rc`, which this library is built on. A
search of GitHub found no other port of `bytes` to Rattle.

## Features

- **Sharing without copies**: `clone`, `slice`, `split_off`, `split_to`, `split` and `freeze` take constant time,
  but for the first split of a `BytesMut`, which fills its spare room with zeros. So does `unsplit` of two halves that
  still lie next to each other.
- **Proved for all bytes**: each function's contract says which list of bytes it gives. The contracts speak of lists,
  and not of pointers or counts of references.
- **Separate halves**: after a split, each half is a value of its own. A write through one leaves the other as it was,
  and a proof that uses the library can rely on that.
- **No panics**: a call that panics in the Rust crate, such as `split_to` past the end, is a condition here that the
  build checks. No function panics.
- **Memory is taken back**: `reserve` and `try_reclaim` reuse a buffer's memory when its other handles are gone, by the
  same rules as the crate.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/bytes-rattle.git
cd bytes-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, which needs Rust, and replay them with the
# proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/bytes.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/bytes.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute more on 32 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "bytes_rattle")
local_path_override(module_name = "bytes_rattle", path = "../bytes-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@bytes_rattle//bytes",
    ],
)
```

Where the Rust crate panics, the build asks for a proof that the call is in bounds. A check before the call is
enough, also in a `.rs` file, which can't have contracts. This function from [`example`](example/src/main.rt) takes a
frame with a length of two bytes in front:

```rust
fn next_frame(buffer: &mut BytesMut) -> Option<Bytes> {
    if buffer.len() < 2 {
        return None;
    }
    let len = ((buffer[0] as usize) << 8) | buffer[1] as usize;
    if buffer.len() - 2 < len {
        return None;
    }
    buffer.advance(2);
    Some(buffer.split_to(len).freeze())
}
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `Bytes` as
the list of its bytes, and a `BytesMut` as a [`Buffer`](bytes/specs/Buffers.antt): the list of its bytes and its
capacity. These are two of the contracts:

```rust
/// Keeps the bytes before `at`, and gives those from `at` on, with the room after them.
pub fn split_off(&mut self, at: usize) -> BytesMut
    requires { at ≤ self.old.capacity }
    ensures { self.new ≡ specs.buffer (take at self.old.bytes) at }
    ensures { result ≡ specs.buffer (drop at self.old.bytes) (self.old.capacity - at) }

/// Reads an unsigned 32-bit integer in little-endian order.
final fn get_u32_le(&mut self) -> u32
    requires { 4 ≤ length (Self-Buf.left self.old) }
    ensures { result ≡ specs.bits.of_little_endian (take 4 (Self-Buf.left self.old)) }
    ensures { Self-Buf.left self.new ≡ drop 4 (Self-Buf.left self.old) }
```

```mermaid
flowchart LR
    src["<b>bytes/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>bytes/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>bytes/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `Bytes::new`, `from_static`, `copy_from_slice`, `from` a `Vec<u8>`, a `String` or a `&'static [u8]` | These bytes. Only `copy_from_slice` copies them |
| `Bytes::len`, `is_empty`, `Deref` | The number of bytes, and the bytes as a slice |
| `Bytes::slice` | The bytes in the range, for each kind of range: `a..b`, `a..=b`, `a..`, `..b`, `..=b`, `..` and a pair of `Bound`s |
| `Bytes::split_off`, `split_to` | The bytes from `at` on and those before it, one half kept and the other given |
| `Bytes::truncate`, `clear`, `clone` | The first `len` bytes, none, and the same bytes |
| `==`, `<`, `cmp` and `Hash` of `Bytes` | Those of the lists of bytes. Equal `Bytes` hash alike |
| `BytesMut::new`, `with_capacity` | No bytes, and at least the capacity asked for |
| `extend_from_slice`, `put_slice` | The bytes with these appended |
| `reserve` | The same bytes, with room for at least `additional` more |
| `try_reclaim` | The same bytes. `true` exactly if there is room for `additional` more, and then without allocating |
| `resize`, `truncate`, `clear` | The bytes cut, or with copies of `value` appended. `truncate` and `clear` keep the capacity |
| `BytesMut::split_off`, `split_to`, `split` | The two halves. `split_off` and `split` also say the capacity of each, as the crate's documentation does |
| `unsplit` | The bytes of both, one after the other |
| `freeze` | A `Bytes` with the same bytes |
| `DerefMut` of `BytesMut` | The bytes as a slice that can be written. What is written is the bytes afterwards |
| `Buf`: `remaining`, `chunk`, `advance`, `copy_to_slice` | For a `&[u8]`, a `Bytes` and a `BytesMut`: how many bytes are left, some of them from the first, and the rest after some were read |
| `Buf`: `get_u8` to `get_i128_le` | The integer that the next bytes make, in that order, and those bytes are read |
| `BufMut`: `remaining_mut`, `put_slice`, `put_u8` to `put_i128_le` | For a `BytesMut`: the bytes of the integer appended, in that order |

The halves of a split are separate values. A function can change only what it gets `&mut` access to, and the proof of
`block.rt` shows that the memory of the two halves doesn't overlap. So a write through one half leaves the other as it
was. [`example`](example) proves that of its own
function `apart`, which splits a buffer, writes zeros over the front, and appends a byte to the back: the back still
has the bytes that the buffer had there.

[`specs/Lemmas.antt`](bytes/specs/Lemmas.antt) has laws for proofs that use the library: the two halves of a split make
the whole again, and an integer that is put and then got is the same integer.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review, in [`bytes/src`](bytes/src), with [`specs/Buffers.antt`](bytes/specs/Buffers.antt) and the laws in
  [`specs/Lemmas.antt`](bytes/specs/Lemmas.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a function takes or how much memory it uses. They show that no memory is used
after it was freed and that none is freed twice. They don't show that all of it is freed in the end: Rattle's logic
can't state that, and a cycle of `Arc`s, for one, would keep memory forever. A program can still end because it has no
stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

**RustSec.** [RUSTSEC-2026-0007](https://rustsec.org/advisories/RUSTSEC-2026-0007.html) is an integer overflow in
`BytesMut::reserve` of the crate's versions 1.2.1 to 1.11.0, which could lead to writes out of bounds. Here every
addition is proved not to overflow, every write is proved to be in bounds, and the capacity that `reserve` gives is
proved. So the proof rules out that bug and its effect.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,220 | 507 | 2,494 |

Most of the proof is about `block.rt`, the one file with `unsafe` code: that a block owns its memory, that each piece of
it can be read and written by one handle only, and that the memory goes back to the vector or is freed when the block
is gone. A reader can skip that, since the build checks it. The contracts have to be read.

## Design

A `BytesMut` starts as a vector of its own, as in the crate. The first split hands the vector's memory to a `Block`,
and from then on the handles share the block through an `Arc`. Each handle has its own `Piece` of it.

```mermaid
flowchart TB
    arc["Arc&lt;Block&gt;<br/>one count for all handles"] --> block["Block<br/>owns the memory, frees it when dropped"]
    block --- p1["Piece of BytesMut 1<br/>bytes 0 to 511"]
    block --- p2["Piece of BytesMut 2<br/>bytes 512 to 1023"]
    block --- v["View of a Bytes<br/>bytes 0 to 99, read only"]
    classDef own fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef piece fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class arc,block own
    class p1,p2,v piece
```

- **`Block`, `Piece` and `View`** in [`block.rt`](bytes/src/block.rt) are written by hand, with the only `unsafe` code.
  A block lends all its bytes, and a piece is a loan of some of them, which only its handle can read or write. A piece
  splits in two in constant time, and two pieces that lie next to each other join. A view is a piece that nothing
  writes any more, so clones and slices of it share it.
- **A piece needs a borrow of its block** to be read or written. So the proof knows that the memory is still there as
  long as a handle uses it. The handle keeps the block alive with its `Arc`, and the block frees the memory when the
  last `Arc` is dropped.
- **`reserve` takes the memory back** if the handle has the last `Arc`. Then `Arc::try_unwrap` gives it the block, and
  the block gives back the vector. The rules for how much it reuses and how much it allocates are the crate's, line by
  line.
- **A `Bytes`** is a slice of static memory, a view with the `Arc` of its block, or empty. A `Bytes` made from a vector
  takes the vector's memory as a block, and allocates its `Arc` at once.
- **An empty buffer that is split** gives handles that share a small token, as the crate's share an empty block. Only
  whether a handle has the last one matters: then `reserve` may allocate as if it were alone.

Rattle's library was enough for all the rest: `Arc` with `try_unwrap`, `Vec` with its parts, and slices. No handle
copies bytes to share them.

## API

| Part | Functions |
|:--|:--|
| `Bytes` | `new`, `from_static`, `copy_from_slice`, `len`, `is_empty`, `slice`, `split_off`, `split_to`, `truncate`, `clear`, `Clone`, `Deref`, `From<Vec<u8>>`, `From<String>`, `From<&'static [u8]>`, `From<BytesMut>`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` |
| `BytesMut` | `new`, `with_capacity`, `len`, `is_empty`, `capacity`, `reserve`, `try_reclaim`, `extend_from_slice`, `resize`, `truncate`, `clear`, `split_off`, `split_to`, `split`, `unsplit`, `freeze`, `Deref`, `DerefMut`, `From<&[u8]>`, and `laws`, which is new |
| `Buf` | `remaining`, `chunk`, `advance`, `has_remaining`, `copy_to_slice`, and `get_u8` to `get_i128_le` in both byte orders, for `&[u8]`, `Bytes` and `BytesMut` |
| `BufMut` | `remaining_mut`, `put_slice`, `has_remaining_mut`, and `put_u8` to `put_i128_le` in both byte orders, for `BytesMut` |

`laws` does nothing at run time. A proof calls it to learn that the bytes fit in the capacity, and that the capacity is
less than half of the address space.

### What the build checks instead of a panic

The crate panics if an index is out of bounds, or if a buffer has too few bytes to read. Here such a call has a
`requires`, and the build refuses a program that can't show it:

| Call | Needs |
|:--|:--|
| `Bytes::slice(range)` | The range starts at most where it ends, and ends at most at `len` |
| `Bytes::split_off(at)`, `split_to(at)`, `BytesMut::split_to(at)` | `at ≤ len` |
| `BytesMut::split_off(at)` | `at ≤ capacity`, as in the crate |
| `advance(n)`, `copy_to_slice(dst)`, `get_u32` and the others | At least that many bytes are left |
| `put_slice`, `put_u32` and the others | `remaining_mut` is at least that large. For a `BytesMut` it is `isize::MAX - len` |

`reserve` panics in the crate if the new capacity overflows, and here it ends the program as running out of memory
does, like `Vec::reserve`. `try_reclaim` gives `false` then.

### Where it differs from the Rust crate

The tests found no difference in the bytes or the capacities. These differences are on purpose:

- **Panics are conditions that the build checks**, as above.
- **`Bytes::from(Vec<u8>)` allocates the `Arc` at once.** The crate does that too, but for a vector with no spare
  room: that one it keeps as it is until the first clone. Both give the same bytes.
- **The first split of a buffer fills its spare room with zeros**, since the block owns all its bytes. The crate leaves
  that memory as it is, and nothing can read it either way.
- **The capacity after a write through `DerefMut`** is the same as before, but the contract can't say so. A proof
  that needs it can call `capacity` again.

Two things in the crate disagree with its documentation. The documentation of `reserve` says that the bytes are moved
to the front of the memory only if they are at least as many as the places that they move by. The code asks for the
opposite: the room in front has to be at least as large as the bytes. This library does what the code does, and the
tests compare the capacities that come of it. And the panic message of `put_uint` gives its two numbers the wrong way
round. `put_uint` isn't part of this library.

### What is missing

- **`Bytes::slice_ref`.** It takes a slice of the bytes and finds where it is. Its contract would have to speak of
  addresses, which these contracts leave out.
- **`get_uint`, `get_int`, `put_uint`, `put_int`** of a chosen width, the `f32` and `f64` functions, and the `try_get_`
  functions.
- **`chunk_mut` and `advance_mut`**, which write into the spare room. `put_slice` does that here.
- **`Buf` for other types**, such as `VecDeque` or `Chain`, the adapters `chain`, `take`, `reader` and `writer`, and
  `BufMut` for `Vec<u8>` and `&mut [u8]`.
- **Small parts**: `Bytes::from_owner`, `try_into_mut`, `is_unique`, `BytesMut::zeroed`, `spare_capacity_mut`,
  `set_len`, comparisons with `[u8]`, `str` and `Vec<u8>`, `Debug`, `Default`, `Extend`, `FromIterator`, `IntoIter`,
  `Borrow`, `fmt::Write` and `serde`.

## Use it with an AI model

[`skills/bytes-rattle`](skills/bytes-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/bytes-rattle
/plugin install bytes-rattle@bytes-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/bytes-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read frames with a length prefix from a `BytesMut`, give each one as a `Bytes`, and prove that no byte is lost.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`bytes/src`](bytes/src) | The code, with its contracts: `Bytes`, `BytesMut`, `Buf` and `BufMut`, and `block.rt`, which shares the memory |
| [`bytes/specs`](bytes/specs) | What the contracts mean. `Buffers.antt` and `Lemmas.antt` are for readers, and `Block.antt` is for the proofs |
| [`bytes/proofs`](bytes/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 3,000 random programs of 40 steps each, and compares each step with the Rust crate 1.12.2.
A program works with four `BytesMut` and four `Bytes` at once, and its steps are all the functions above: writing,
reserving, reclaiming, resizing, splitting and joining, freezing, writing through `DerefMut`, slicing, reading and
writing integers, and comparing. After each step the test compares the bytes, and for a `BytesMut` also the capacity.
It also checks that equal `Bytes` hash alike, since the two hashers differ. That covers the rules by which
`reserve` and `try_reclaim` reuse memory. Steps that would panic in the crate are checked first, and left out. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Thirty-two planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time, and the
build refused each one with a goal of a contract that stayed open:

- `Bytes::slice` takes an excluded start as included, or an included end as excluded
- `Bytes::split_off` keeps the first byte that it gives
- `Bytes::split_to` leaves one byte too few
- `Bytes::truncate` of a static `Bytes` keeps the end
- a clone of a `Bytes` has half the bytes
- `Bytes::from` a vector of one byte gives no bytes
- `Bytes::copy_from_slice` copies only the first half
- `==` of `Bytes` compares only the lengths
- `hash` of a `Bytes` hashes only the length
- `BytesMut::with_capacity` says it has room for half
- `BytesMut::split_off` gives the halves the wrong way round
- `BytesMut::split_to` leaves the front all of the room
- `split` keeps the bytes and gives none
- `reserve` takes the vector's room for the handle's
- `reserve` moves the bytes to the front and keeps their old copy too
- `reserve` keeps the bytes of the room when it takes the memory back
- `reserve` leaves the bytes out of its copy
- `reserve` gives no room to an empty buffer that was split
- `try_reclaim` says yes when there is room for some of what was asked
- `extend_from_slice` skips `reserve` if the whole capacity would do
- `resize` of a shared buffer gives one byte less
- `BytesMut::truncate` cuts from the vector's start and not the handle's
- `advance` of a `BytesMut` forgets the bytes that were read before
- `freeze` of a shared buffer gives its room too
- `unsplit` joins a handle that isn't full
- `unsplit` joins pieces of two blocks
- `copy_to_slice` may take a step past the end of `dst`
- `copy_to_slice` reads one byte more than it copies
- `advance` of a slice keeps what it should leave out
- `get_u16_le` reads the big end first
- `put_i32` writes the little end first

Six more bugs went into `block.rt`: a block lends its spare room too, a piece reaches one byte past its end, a view
starts one byte late, `into_vec` frees the memory that it gives back or gives the wrong index, and a dropped block frees
nothing. The build refused them too, but it would refuse any change there: the proofs of `block.rt` are written by hand
and follow the code step by step. A harmless change, adding 0 to a view's start, was refused in the same way. So these
six don't count. The last one shows something else too: a block that frees nothing breaks no contract, since the
contracts can't say that memory is freed.

</details>

## Benchmarks

Microseconds, and the lower the better. `Rust` is `bytes` 1.12.2, compiled by rustc 1.97 with LTO, as it comes and
with `-C target-feature=+avx2`, which Rattle always assumes. Each line does the same work in each column, and gives the
same number at the end. The second column is the same program as the first, but it starts a thread first.

| | This library | The same, with a thread | Rust, as it comes | Rust, with AVX2 |
|:--|--:|--:|--:|--:|
| `put_u32_le` to 1 MiB | 879 | 777 | 610 | **605** |
| `extend_from_slice` of 16 bytes to 1 MiB, from empty | 426 | 547 | **221** | 222 |
| `get_u32_le` of 1 MiB from a `Bytes` | 716 | 975 | 29.3 | **19.8** |
| `get_u32_le` of 1 MiB from a slice | 108 | 108 | 29.3 | **19.8** |
| `split_to(64)` and `freeze` through 1 MiB | 377 | 614 | **367** | **367** |
| `reserve`, `extend_from_slice` of 1,500 bytes and `split`, 4,096 times | 342 | 421 | **185** | 186 |
| `split_off` and `unsplit`, 100,000 times | 3,692 | 4,859 | 1,980 | **1,978** |
| `clone` and drop of a `Bytes`, 1,000,000 times | **4,486** | 18,733 | 19,098 | 18,815 |
| `slice` of 100 bytes, 1,000,000 times | **4,189** | 18,727 | 19,479 | 19,178 |
| `Bytes::from` a `Vec` of 100 bytes, 100,000 times | 3,164 | 3,447 | 2,434 | **2,243** |
| `Bytes::copy_from_slice` of 100 bytes, 100,000 times | 3,374 | 3,697 | 2,376 | **2,284** |
| `==` of two equal `Bytes` of 1 MiB, 100 times | 5,458 | 6,210 | 5,745 | **5,419** |

**Clones and slices** take a quarter of the crate's time in a program that starts no thread. Rattle then turns the
atomic operations of `Arc` into plain ones, which it proves is safe in such a program. With a thread they are atomic, and
take as long as in the crate.

**Where it's slower.** Compared with the crate with AVX2:

- **Reading integers one at a time from a `Bytes`** takes 36 times as long. A `Bytes` is an enum of three kinds here,
  and Rattle's optimizer keeps it in memory through the loop, so that each read waits for the last write. The crate's
  `Bytes` is a plain struct. Reading from a slice of it, `let mut buf: &[u8] = &bytes;`, takes 5.5 times as long as in
  the crate, whose loop becomes vector instructions. Changing the representation would mean new proofs for `block.rt`,
  and wasn't done.
- **`reserve`, `extend_from_slice` and `split` in a loop** take 1.8 times as long. Each time the buffer takes its memory
  back and is split again, its spare room is filled with zeros again.
- **`split_off` and `unsplit`** take 1.9 times as long, `extend_from_slice` in small pieces 1.9 times, and `put_u32_le`
  1.5 times. Where the time goes wasn't looked into.
- **`Bytes::from` a `Vec`, and `copy_from_slice`,** take 1.4 and 1.5 times as long. The crate allocates nothing for a
  vector with no spare room until it is cloned, and this library allocates its `Arc` at once.

These are the best of five runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench`, `bazel run //bench:bench_threads` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `bytes` there.

### Is it safe to share a `Bytes` between threads?

Yes. `Bytes` and `BytesMut` are `Send` and `Sync`, and the build proves what that needs. The `Arc` counts its handles
with atomic operations. In a program that never starts a thread, Rattle makes them plain ones, which is why one column
of the benchmarks starts a thread. The tests use one thread.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //bytes:bytes.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/bytes-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

bytes-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`bytes`](https://github.com/tokio-rs/bytes) by Carl Lerche and the Tokio contributors, which is
under the [MIT license](licenses/bytes/LICENSE). They have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says
what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
