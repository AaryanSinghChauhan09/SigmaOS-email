# SigmaOS-email — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** Offline-First Web Suite (Office, BI, Craft, Data, Apps) · **Maturity:** `Implemented`

## 1. Current State & Contract

- **Description:** Local mail reader for SigmaOS — maildir + mbox list/read/count with MIME text/plain extraction (QP + base64)
- **Language / Scope:** `Rust` (1 source files, 468 non-empty LOC, 0 test files)
- **Provides:** `sigmaos-email`
- **Depends On:** None declared
- **Test Evidence:** 8 AAA unit tests (header unfold, mbox split, maildir scan, QP/base64 decode, multipart extraction); clippy/fmt clean; smoke-tested on maildir + mbox fixtures

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-email` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** Offline-first PWAs (LibreOffice/OnlyOffice/Diagrams/Grafana/DuckDB/Blender/Wine/Bottles parity).
- **Debian / Stable Baseline:** Debian DFSG-free offline packaging (`reproducible-builds`) and strict local MIME/CSP handling
- **Cross-Distro Inspiration:** Linux Mint `webapp-manager` isolated web-app sandboxing and consistent desktop launcher integration
- **Domain Engineering Rule:** Ship 100% offline-first HTML/CSS/JS/WASM with `manifest.webmanifest`, `sw.js`, and zero external CDN fetches.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- MH folder support, threading, compose/reply via SMTP submission, notmuch-style query syntax

### Phase 2 — Open-Source OS Parity & Hardening
- Verify offline asset bundling and zero external URL references in shipped UI.
- Add automated tests for state persistence, export/import, and server/API validation.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
