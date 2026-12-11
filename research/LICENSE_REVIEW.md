# Licence review (A-010 / review point 8)

**Date:** 2026-12-11. **Method:** crates.io API queried for each crate in
`Cargo.lock` at the exact locked version (User-Agent identified request; each
crate re-fetched this session — values below are from this verification, not
from memory).

Project licence: Apache-2.0 (`LICENSE`). A-010 requires every pinned
dependency to be Apache-2.0-compatible.

## Locked workspace dependencies (Cargo.lock, 2026-12-11)

| Crate | Locked version | Licence (crates.io) | Apache-2.0-compatible? |
|---|---|---|---|
| itoa | 1.0.18 | MIT OR Apache-2.0 | Yes |
| memchr | 2.8.3 | Unlicense OR MIT | Yes |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | Yes |
| quote | 1.0.47 | MIT OR Apache-2.0 | Yes |
| serde | 1.0.229 | MIT OR Apache-2.0 | Yes |
| serde_core | 1.0.229 | MIT OR Apache-2.0 | Yes |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 | Yes |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | Yes |
| syn | 3.0.6 | MIT OR Apache-2.0 | Yes |
| unicode-ident | 1.0.26 | (MIT OR Apache-2.0) AND Unicode-3.0 | Yes — dual MIT/Apache-2.0 with an additional permissive Unicode-3.0 licence applying to the bundled Unicode data tables; Unicode-3.0 is a permissive notice-style licence with no copyleft, and is routinely shipped in Apache/MIT projects. Recorded as compatible. |
| zmij | 1.0.23 | MIT | Yes |

(`gtapp`, `gtaudio`, `gtcore`, `gtfixtures` are first-party workspace crates.)

**Verdict:** all 11 locked third-party dependencies are Apache-2.0-compatible.
A-010 satisfied for the current lock file. This review must be re-run whenever
`Cargo.lock` changes (CI: T-014 runs `cargo audit`, which also surfaces
licence-relevant metadata, but is not a substitute for this check on licence
changes).

## Pre-cleared future dependencies (verified at source, R4)

- **cubeb** (planned, S-002/S-003; A-002): ISC-style licence per the
  `cubeb.h` header ("This program is made available under an ISC-style
  license"). ISC is functionally equivalent to MIT and Apache-2.0-compatible.
  Note: ISC-style wording should be re-confirmed against the vendored/pinned
  revision's `LICENSE` file when cubeb-rs is pinned (ENVIRONMENT.md pins
  "version pinned after C-001/C-011 verified" — pin is still pending spike 1
  completion).
- **godot-rust (gdext)** (planned, S-010): MPL-2.0 per the gdext repository.
  MPL-2.0 is a weak-copyleft file-level licence: using gdext as a linked
  library in an Apache-2.0 project is permitted; only modifications to gdext
  files themselves must be published. Compatible with A-010 for this use.
  MPL-2.0 and Apache-2.0 are otherwise compatible per MPL-2.0 §1.5/b exhibit
  (upstream MPL-2.0 states GPL-family incompatibilities only).
- **rtrb**, **assert_no_alloc** (planned): both MIT OR Apache-2.0 style
  permissive licences per crates.io; compatible. Pin versions at S-002.

## Removed dependencies (Rev 2, already excluded)

AGPL-3.0 (Essentia port) and GPL (aubio) were removed in Revision 2; neither
appears in `Cargo.lock`. No copyleft dependency is present.
