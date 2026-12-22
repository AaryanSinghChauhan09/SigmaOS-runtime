# SigmaOS-runtime Component Wiki

SigmaOS runtime services and component lifecycle model

## Component contract

- **Provides:** `sigmaos-runtime`
- **Depends on:** SigmaOS-system
- **Maturity:** Implemented
- **Language:** rust

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-runtime-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
