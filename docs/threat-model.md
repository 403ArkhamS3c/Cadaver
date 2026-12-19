# Threat Model

## Scope

Cadaver processes **hostile input**: Windows PE files that may be
malformed, adversarially crafted, or actual malware samples. The tool's job
is to describe them, not to run them.

## Assets we protect

| Asset | Why it matters |
|---|---|
| **The analyst's machine** | A parser bug must not become code execution on the machine reading the sample |
| **Parser availability** | A crash = DoS; security tools must not fall over on hostile input |
| **Report integrity** | A forged/garbled report misleads triage decisions |
| **The sample itself** | Must remain byte-identical (we only read) |

## Adversary capabilities

The attacker controls **every byte** of the input file, including:

- DOS header and `e_lfanew` (can point anywhere, including beyond EOF)
- COFF fields (`NumberOfSections`, `SizeOfOptionalHeader`)
- Optional header magic, alignment values, `NumberOfRvaAndSizes`
- Section table (names, virtual/raw ranges, pointers)
- All data directories (import/export/resource RVAs)
- Import descriptors, thunk arrays, name strings
- File length itself (truncation at any byte)

The attacker does **not** control: the analyst's OS, the Cadaver binary,
or files other than the one being analyzed.

## Trust boundaries

```
[ hostile PE file ] ──bytes──▶ ┌─────────────────────────────┐
                               │ Cadaver (trusted)       │
                               │  read_untrusted (512MiB cap)│
                               │  pe::PeFile::parse          │
                               │  analysis::*                │
                               └──────────────┬──────────────┘
                                              │ report (data only)
                                              ▼
                                    [ analyst reads report ]
```

**In scope (defended):**
- Out-of-bounds reads/writes in the parser
- Integer overflow in offset/size arithmetic
- Unbounded loops over hostile structures (import walkers have hard caps)
- Parser panics on malformed input
- Unbounded memory use from hostile sizes (512 MiB input cap; allocations
  bounded by declared counts, which are themselves validated)
- HTML report injection (all interpolated values are escaped)
- **Execution of the sample — structurally impossible**: input is read as
  `Vec<u8>`; there is no code path that maps, loads or spawns it.

**Out of scope (assumed / not defended):**
- The analyst opening the sample in other tools (Windows Explorer preview,
  antivirus sandboxing, etc.)
- Malware that attacks the OS or other processes after *the analyst* runs it
  elsewhere
- Side-channel leakage of report contents
- Supply chain of Cadaver's own dependencies (cargo audit recommended)
- Correctness of the underlying OS filesystem (a replaced sample between
  read and hash is undetectable without an external reference)

## Mitigations mapped to threats (plan §10)

| Threat | Mitigation |
|---|---|
| Truncated PE files | every read goes through `checked_range`; `rejects_all_truncations_without_panic` test |
| Invalid PE headers | magic/signature/size validation → clean `ParseError` |
| Integer overflow | `checked_add/checked_sub/checked_rem` + `deny(clippy::arithmetic_side_effects)` |
| Out-of-bounds access | bounds check *before* every slice; property tests (§9) |
| Invalid RVA | `rva_to_offset` returns `Option`; unmapped ⇒ warning, not a read |
| Overlapping sections | detected as anomaly (non-fatal — real files sometimes overlap) |
| Extremely large files | 512 MiB cap in `read_untrusted` |
| Malformed data directories | count capped at 16 regardless of declared value |
| Parser crashes | fuzz campaign: 300k+ mutations, zero panics |
| Forged parser output | reports carry evidence; `verify` self-check detects component drift |

## Residual risk

- Cadaver is **not audited** and is a research tool (see limitations).
- Property tests and fuzzing raise confidence; they are not a proof.
  See [formal-verification.md](formal-verification.md) for what would be
  needed to close that gap.
- Import-based indicators are heuristic; packed binaries will present few.
