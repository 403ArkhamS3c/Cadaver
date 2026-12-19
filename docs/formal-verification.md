# Formal Verification — what changed and what it means

## The original plan

The project plan (Project-rattle.md) targeted a **hybrid Rust + Rattle**
design: the binary reader and PE parser would be written in Rattle with
`requires`/`ensures` contracts proven in AnTT, achieving end-to-end formal
verification of the parsing core (§4.2, §4.3, §9).

## The decision

The project moved to **pure Rust**. Rattle was dropped entirely (no clone,
no Bazel, no 4–6 h bootstrap requiring 32 GiB RAM). The verification
ambition did not disappear — it was reinterpreted with the strongest
practical guarantees Rust tooling can give without a proof assistant.

## What replaced the AnTT proofs

The five properties of plan §9 (Experiment 001) are now established by
three independent mechanisms:

| Plan §9 property | How it is established now |
|---|---|
| 1. `offset <= buffer_len` | enforced structurally: `checked_range` subtracts only after `checked_sub` succeeds |
| 2. `size <= buffer_len - offset` | explicit `if size > remaining { return None }` |
| 3. `end = offset + size` | `checked_add`; asserted by `proptest` case |
| 4. `end <= buffer_len` | consequence of 2+3, asserted by `proptest` |
| 5. no integer overflow | `checked_*` everywhere + `deny(clippy::arithmetic_side_effects)` + extreme-value proptest (inputs up to `usize::MAX`) |

### The assurance stack

1. **Type-level structure** — `Reader` only exposes validated slices; you
   cannot obtain a byte from the buffer without a successful bounds check.
2. **`proptest` (5 properties × 2048 cases)** — `tests/properties.rs`
   covers offsets/sizes up to 100k *and* the top of the address space.
3. **Deterministic mutation fuzzing** — `tests/fuzz_parser.rs`, 300k+
   iterations: byte flips, truncations, hostile `u32` fields, splices,
   boundary sizes. Contract: `Ok` or `ParseError`, never panic.
4. **Exhaustive truncation test** — every prefix of a valid PE must be
   handled without panic (`rejects_all_truncations_without_panic`).
5. **`clippy` deny-lints** — arithmetic on untrusted-derived values cannot
   silently revert to unchecked operators.

## Honest comparison

| | Rattle + AnTT (original) | Rust stack (actual) |
|---|---|---|
| Guarantee | mathematical proof over formal semantics | testing over a bounded input sample |
| Scope | proof covers compiled binary down to x86 bytes | covers parser logic as compiled |
| Trusted base | AnTT, bootstrap, Bazel (all with known holes) | rustc, std, crates.io deps |
| Cost | 4–6 h bootstrap, 32 GiB RAM, proof maintenance | minutes; normal Rust workflow |
| Falsifiability | a proof is not falsified by testing | a bug can still be found tomorrow |

**Bottom line:** the plan's *spirit* — mechanically checked bounds safety
for the component that processes hostile bytes — is preserved. The
*strength* of the guarantee is lower than a machine-checked proof. That
trade-off is deliberate and recorded here so no reader mistakes this for
verified code.

## If formal verification is wanted later

Path back to the original ambition, without the hybrid architecture:

- **Kani** (model checker) for `checked_range` and the RVA mapper —
  bounded proofs over the function's full input domain.
- **Creusot/Prusti** (contracts à la `requires`/`ensures`) for the reader.
- Keep the pure-Rust architecture; these tools integrate with `cargo`.
