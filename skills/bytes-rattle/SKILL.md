---
name: bytes-rattle
description: "Use bytes-rattle, proved byte buffers in Rattle (a port of the Rust crate `bytes`): Bytes, BytesMut, Buf and BufMut, with clone, slice, split_off, split_to, split, unsplit, freeze, reserve, try_reclaim, and get_ and put_ of integers in both byte orders. Use when Rattle code (.rt files) has to build, split or share byte buffers without copying, read or write integers in network order, frame messages, when porting Rust code that uses the `bytes` crate, or when a proof has to say which bytes a buffer holds."
license: GPL-3.0-only
---

# bytes-rattle

`BytesMut` is a buffer that grows, and `Bytes` is bytes that nothing changes. Clones, slices and splits share the
memory and copy nothing. Here their contracts are proved, so your own proofs can build on them: each function gives the
list of bytes that the crate's documentation says.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `bytes-rattle`. If there is none, clone `https://github.com/jiayaoqijia/bytes-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "bytes_rattle")
   local_path_override(module_name = "bytes_rattle", path = "../bytes-rattle")
   ```

3. Add `"@bytes_rattle//bytes"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use bytes::{Buf, BufMut, Bytes, BytesMut};

let mut buf = BytesMut::with_capacity(64);   // capacity() is at least 64
buf.put_u16(0x0102);                         // big-endian; put_u16_le for little-endian
buf.put_slice(b"hello");                     // the same as extend_from_slice
buf.reserve(100);                            // room for at least 100 more
let back = buf.split_off(4);                 // buf keeps [0, 4), back has [4, capacity)
let front = buf.split_to(2);                 // front has [0, 2), buf keeps the rest
buf.unsplit(back);                           // constant time if they still lie next to each other
let frozen: Bytes = buf.freeze();            // no copy
let part = frozen.slice(1..3);               // no copy; also a..=b, a.., ..b, ..=b, .., (Bound, Bound)
let mut reader = frozen.clone();             // no copy
let n = reader.get_u16();                    // reads from the clone; frozen is unchanged
let fixed = Bytes::from_static(b"GET ");     // no allocation
let owned = Bytes::from(vec);                // takes the vector's memory
```

- **What panics in the Rust crate is a `requires` here**: `slice` within `len`, `split_to(at)` and
  `Bytes::split_off(at)` with `at ≤ len`, `BytesMut::split_off(at)` with `at ≤ capacity`, `advance`, `copy_to_slice`
  and each `get_` with enough bytes left, and each `put_` with `remaining_mut` large enough (for a `BytesMut` it is
  `isize::MAX - len`).
  In a `.rs` file, check it first: `if at > buf.len() { return; }` or `if buf.remaining() < 4 { return; }`, and use the
  same local variable in the check and the call.
- **Call `buf.laws()`** before a proof needs `len ≤ capacity` or that the capacity is less than half of the address
  space. It does nothing at run time.
- **`try_reclaim(n)`** gives `true` only if there is room for `n` more without allocating, and then the memory of
  handles that are gone may be taken back.
- **The first split of a `BytesMut`** fills its spare room with zeros once. After that, splits take constant time.

Missing are `slice_ref`, `get_uint` and `put_uint` of a chosen width, floats, `try_get_`, `chunk_mut`, `advance_mut`,
`chain`, `take`, `BufMut` for `Vec<u8>`, `zeroed`, `Debug` and comparisons with other types.

## Prove with it

A contract sees a `Bytes` as a `List ℕ`, the bytes. It sees a `BytesMut` as a `specs.Buffer`, a record with `bytes`
and `capacity` (`specs.buffer bytes capacity` makes one). For `Buf`, `left` is the bytes that are still to be read, and
for `BufMut`, `written` and `room`. The words are in `Rattle.bytes.specs`.

| Function | What a proof gets |
|:--|:--|
| `split_off(at)` of a `BytesMut` | `self.new ≡ specs.buffer (take at self.old.bytes) at`, and the result is `specs.buffer (drop at self.old.bytes) (self.old.capacity - at)` |
| `split_to(at)` | `self.new.bytes ≡ drop at self.old.bytes`, and `result.bytes ≡ take at self.old.bytes` |
| `extend_from_slice(s)`, `put_slice(s)` | `self.new.bytes ≡ self.old.bytes ++ s.now` |
| `get_u32_le()` | `result ≡ specs.bits.of_little_endian (take 4 left)`, and `drop 4` of it is left |
| `put_u32(n)` | `written` gets `specs.bits.big_endian 4 n` appended |
| `Bytes::slice(a..b)` | `take (b - a) (drop a self.now)` |

[`specs/Lemmas.antt`](../../bytes/specs/Lemmas.antt) has `halves`, that `take at bytes ++ drop at bytes ≡ bytes`, and
`big_again_4` and its kin, that an integer put and got back is the same.

So this function, which splits a buffer and writes over the front, is proved to leave the back as it was:

```rattle
#[total]
pub fn apart(mut front: BytesMut, at: usize) -> (BytesMut, BytesMut)
    requires { at ≤ length front.bytes }
    ensures { result.0.bytes ≡ replicate at 0 }
    ensures { result.1.bytes ≡ drop at front.bytes ++ [ 7 ] }
{
    front.laws();
    let mut back = front.split_off(at);
    front.fill(0);
    back.extend_from_slice(&[7]);
    (front, back)
}
```

The tactic `auto` proves it from the contracts, with no proof written by hand. `laws()` gives it `at ≤ capacity`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
