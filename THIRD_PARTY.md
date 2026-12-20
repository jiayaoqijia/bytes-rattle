# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `bytes`

Copyright (c) 2018 Carl Lerche, under the [MIT license](licenses/bytes/LICENSE).

| Files | Follow |
|:--|:--|
| `lib.rt`, `bytes.rt`, `bytes_mut.rt` and `buf.rt` in `bytes/src` | The interface of version 1.12.2, in its `src/bytes.rs`, `src/bytes_mut.rs`, `src/buf/buf_impl.rs` and `src/buf/buf_mut.rs`: the names, the signatures and what each function does |
| `reserve_owned`, `reserve_copied` and `original_of` in `bytes_mut.rt` | The rules of `reserve_inner`, `original_capacity_to_repr` and `original_capacity_from_repr` in `src/bytes_mut.rs`: when the memory is reused, and how much is allocated |

The code inside is new. The crate shares its memory through a table of functions and a count of references that it
keeps by hand. Here `block.rt` lends a vector's memory in pieces, and Rattle's `Arc` counts the handles. No code was
taken from the crate.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
