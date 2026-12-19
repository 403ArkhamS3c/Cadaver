# Limitations

Cadaver is **not an antivirus** and does not claim to detect all malware.

## Analytical limitations

1. **Static only.** Runtime behavior (network callbacks, process hollowing
   in action, file drops) is invisible unless statically encoded.
2. **Packed/encrypted executables** show near-random section entropy and
   few imports — the real payload is only visible after unpacking, which
   this tool deliberately does not perform (it never executes input).
3. **Imports are not intent.** `CreateProcessA` appears in thousands of
   benign installers. Indicators are evidence with severity, not a verdict.
4. **High entropy is not malice.** Compressed resources, encrypted assets
   and legitimate crypto all score high.
5. **Heuristic API lists** (`SUSPICIOUS_APIS`) are a starting point, not a
   curated threat-intel feed. They will produce both false positives and
   false negatives.
6. **No YARA, no signatures, no cloud lookups.** There is no malware
   database behind this tool.

## Verification limitations

7. **The assurance stack is testing, not proof.** Property tests and
   fuzzing raise confidence; they cannot enumerate all inputs. See
   [formal-verification.md](formal-verification.md).
8. **Only the parser core carries guarantees.** Reporting, CLI and analysis
   code are ordinary Rust with ordinary tests.
9. **Dependencies are trusted.** `clap`, `serde`, `sha2`, etc. are part of
   the trusted computing base; run `cargo audit` before relying on this.

## Scope limitations

10. **x86-64 Linux host only** (the tool runs there; it parses Windows
    files of any machine type the COFF header declares).
11. **PE32 / PE32+ only.** No PE+, no NE/LE, no .NET CLR-specific analysis
    (CLR directory is parsed as a data directory, not interpreted).
12. **512 MiB input cap.** Larger files are rejected by design.
13. **No execution, no unpacking, no emulation** — by design (safety
    first), but it means obfuscated samples yield thin reports.
14. **Not security-audited.** Treat as a research/learning project.

## Operational notes

- Reports can be shared; they contain file paths, hashes, import names and
  string excerpts — review before sending anywhere sensitive.
- The HTML renderer escapes all interpolated values, but open reports in a
  browser as you would any untrusted document.
- Do not analyze samples on a machine without additional isolation
  (VM/container). Cadaver does not execute samples, but *you* might
  open them elsewhere.
