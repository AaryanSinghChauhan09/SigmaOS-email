# SigmaOS-email — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `Scaffold`

## 1. Current Working Status

- **Description:** Local mail reader for SigmaOS — maildir + mbox list/read/count with MIME text/plain extraction (QP + base64)
- **Category / Domain:** `system` (Offline-First Web Suite (Office, BI, Craft, Data, Apps))
- **Primary Language:** `Rust` · **Source Files:** 1 (55 non-empty LOC) · **Dedicated Test Files:** 0
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** sigmaos-email
- **Depends On:** None declared

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-email-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Offline-first PWAs (LibreOffice/OnlyOffice/Diagrams/Grafana/DuckDB/Blender/Wine/Bottles parity).
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** MH folder support, threading, compose/reply via SMTP submission, notmuch-style query syntax
- **Test evidence:** 8 AAA unit tests (header unfold, mbox split, maildir scan, QP/base64 decode, multipart extraction); clippy/fmt clean; smoke-tested on maildir + mbox fixtures
- Declared next milestone: MH folder support, threading, compose/reply via SMTP submission, notmuch-style query syntax
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
