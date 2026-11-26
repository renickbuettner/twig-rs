# Open decisions

Items here are **proposals**: nothing in the repository depends on them being accepted, and none of
them has been applied to published metadata. Confirm or change them, then delete the entry or
move it to the relevant doc.

## 1. Licence of twig-rs (proposal, not decided)

**State.** The repository has no licence declaration. `Cargo.toml` has no `license` field and
`publish = false` stays in place; nothing is published to crates.io or npm.

**Proposal.** Dual-license `MIT OR Apache-2.0`, the usual choice for Rust crates and compatible
with all direct dependencies (see `THIRD_PARTY_NOTICES.md`). The two files `LICENSE-MIT` and
`LICENSE-APACHE` were added at the repository root so the proposal can be reviewed as text. The MIT
file names "the twig-rs authors" as copyright holder, which is a placeholder: **name the actual
holder** (person or company) and year before this means anything.

**To accept:** set `license = "MIT OR Apache-2.0"` in `[workspace.package]` and inherit it in
`crates/*/Cargo.toml`; replace the copyright line; mention the licence in `README.md`. **To reject:**
delete both files and pick another licence (a single permissive one such as BSD-3-Clause would
match Twig's own; a copyleft licence would be a different project decision).

**Constraints regardless of the choice.**

- Twig itself (`vendor/twig`) is BSD-3-Clause, copyright "the Twig Team". twig-rs reproduces
  behaviour, messages, tables and test cases from it, so the BSD-3-Clause notice and disclaimer must
  accompany redistributions of twig-rs; `THIRD_PARTY_NOTICES.md` carries them and credits Twig.
  The "Twig" name must not be used to endorse twig-rs.
- BSD-3-Clause is compatible with both MIT and Apache-2.0 as the outbound licence for this code.
- `encoding_rs` is `(Apache-2.0 OR MIT) AND BSD-3-Clause`; the `date`/`encoding` features pull it
  and `jiff` in. Anything distributed with them needs their notices as well.
- `xxhash-rust` is BSL-1.0 (Boost); permissive, notice not required in binaries.
