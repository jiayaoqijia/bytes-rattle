# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function does what its contract says.** This holds for all bytes and all sequences of calls. The contracts are
in [`bytes/src`](bytes/src). They see a `Bytes` as a list of bytes, a `BytesMut` as a list of bytes and a capacity, and
a `Buf` as the list of bytes that are left. They don't speak of pointers or of counts of references.

- Each function gives the list of bytes that the crate's documentation says.
- `reserve` gives room for at least what was asked. `try_reclaim` says `true` exactly when there is room, and changes
  nothing if it says `false`.
- `split_off` and `split` say the capacity of both halves, as the crate's documentation does. The other functions say
  nothing of the capacity where the crate promises nothing.
- The integers that `get_u32` and the others read are those that the bytes make in that order. `specs/Lemmas.antt`
  proves that what `put_u32` writes, `get_u32` reads back as the same number.

**The halves of a split are separate.** Each half is a value of its own, and a function changes only what it is given
`&mut` to. So writing through one half leaves the other as it was. The proof of `block.rt` shows that each piece of a
block is lent to one handle only, so this holds of the memory too, and not just of the values that the contracts see.

**No function panics, and each one ends.** Where the crate panics, a `requires` asks the caller for a proof. Running out
of memory isn't a panic, and ends the program. `reserve` does that too if the new capacity would overflow, as
`Vec::reserve` does.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- The `unsafe` code is all in [`block.rt`](bytes/src/block.rt): taking a vector's memory apart and back together,
  making slices from pointers, and freeing the memory. Its proofs are written by hand, in `bytes/proofs`.
- No crate calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## Freeing memory

The proofs show that no memory is read or written after it was freed, and that nothing is freed twice. A piece can be
read only with a borrow of its block, and a block frees its memory only when it is dropped, after the last `Arc` that
holds it. `reserve` takes the memory back from a block only if its handle has the last `Arc`.

They don't show that all memory is freed in the end. Rattle's logic can't state that a value will be dropped, and a
program may keep a handle forever, or make a cycle of `Arc`s. The code frees a block when its last handle is dropped,
as the crate does, and that isn't proved.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Do clones, slices and splits take constant time? | The code does no work that grows with the bytes, but for the first split of a `BytesMut`, which fills its spare room with zeros. Nothing is proved |
| How much memory does it use? | The contracts say which capacity `with_capacity`, `reserve`, `split_off` and `split` give at least, or exactly. The memory that a block keeps for its other handles isn't in a contract |
| Is all memory freed in the end? | [Nothing](#freeing-memory) |
| Does it behave as the Rust crate does? | 3,000 random programs give the same bytes and capacities. The contracts say nothing of the crate |
| What can be learnt from its timing? | Nothing is proved. Don't keep secrets in it and expect them to be wiped: nothing writes over memory before it is freed |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, the model of ownership that `block.rt`'s proofs use, and the
  contracts of the standard library, with those of `Vec`, `Arc` and the allocator.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a copy of this repository, with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
