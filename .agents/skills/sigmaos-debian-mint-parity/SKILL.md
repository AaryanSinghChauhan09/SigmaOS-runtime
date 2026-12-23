---
name: sigmaos-debian-mint-parity
description: Debian trixie and Linux Mint parity rules for SigmaOS-runtime (system, Rust).
---

# SigmaOS-runtime — Debian & Linux Mint Parity Skill

Apply this skill when aligning `SigmaOS-runtime` (`Init System & Service Supervision`) with Debian `trixie` and Linux Mint (`LMDE`/`Wilma`) engineering quality while preserving strict SigmaOS identity.

## 1. Domain Parity Benchmarks (Internal Reference Only)

- **Debian Benchmark:** Debian `systemd` / `sysvinit` / Devuan `openrc`/`runit` unit separation and `policy-rc.d` discipline
- **Linux Mint Benchmark:** Linux Mint desktop session service readiness, non-blocking startup, and clear service diagnostics
- **Contract:** `provides`: `sigmaos-runtime` · `depends_on`: `SigmaOS-system`

## 2. Packaging, FHS & Identity Rules

- Keep unit mechanism separate from policy; avoid PID-1 lock-in and test cyclic dependency rejection.
- Follow Debian Policy / `usrmerge` FHS paths (`/usr/bin`, `/usr/lib`, `/etc/sigmaos`) and support `SOURCE_DATE_EPOCH` for reproducible builds.
- Use `deb822` `.sources` with `signed-by=` keyrings (never `apt-key`) and pin `trixie` (never floating `stable`).
- **SigmaOS Identity Only:** Never emit external distro or upstream project names in shipped code, CLI `--help`/`--version`, UI, `README.md`, `STATUS.md`, or `wiki/Home.md`.
- Keep `COMPONENT.toml` and `tools-sigmaos.sh` synchronized with `SigmaOS/COMPONENTS.toml`.
