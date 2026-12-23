# SigmaOS-system — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-system` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Base system orchestration, process supervision, and resource management
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-system` · Version `0.1.0` · Kind `system_core` · Category `System Services`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** Yes
- **Test Evidence:** cargo test --release green in CI
- **Next Milestone:** Continue monolith module extraction into dedicated component repos
- **Primary Language & Build:** `Rust` (`Cargo.toml`, `Makefile`)
- **Codebase Footprint:** 7 source file(s), 535 non-empty LOC, 2 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Missing `#![forbid(unsafe_code)]`
- **Cargo Crates:** `anyhow`, `env_logger`, `log`, `serde`, `sigmaos-component-core`, `sigmaos-runtime-support`, `thiserror`, `toml`
- **CI Workflows:** `ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-system.git` · Last Commit: `17463c1 (2026-12-08) docs: add See Also links from declared contract deps` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** sigmaos-system
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present (WARNING: contains unreplaced `$comp` placeholder)
- **Reverse Dependents (323):** `SigmaOS-3d-modeling`, `SigmaOS-3d-renderer`, `SigmaOS-GTK`, `SigmaOS-ISO`, `SigmaOS-JS-interpreter`, `SigmaOS-LAN-fileshare`, `SigmaOS-Node.js-Binary`, `SigmaOS-abs`, `SigmaOS-ac`, `SigmaOS-accelerate`, `SigmaOS-access-control`, `SigmaOS-accessibility`, `SigmaOS-accessory`, `SigmaOS-acct`, `SigmaOS-acpi` *(+308 more)*
- **Declared Dependencies (3, 0 unresolved):**
- `SigmaOS-kernel` -> Resolved to sibling `SigmaOS-kernel` (Maturity: `Implemented`, LOC: 1135026)
- `SigmaOS-filesystem` -> Resolved to sibling `SigmaOS-filesystem` (Maturity: `Implemented`, LOC: 1116)
- `SigmaOS-security` -> Resolved to sibling `SigmaOS-security` (Maturity: `Implemented`, LOC: 610)

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Init System, Service Supervision & Daemons)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** systemd (unit dependency graph, socket activation, sd_notify); s6 & runit (minimal, race-free process supervision); OpenRC (declarative service dependencies & runlevels).

- Model service startup as a DAG with cycle detection, explicit readiness signaling, and bounded restart backoff.
- Separate mechanism (process spawning, cgroups, signal handling) from policy (unit definitions, runlevel profiles).
- Handle `SIGTERM`/`SIGHUP` cleanly with deterministic shutdown timeouts and no zombie child processes.
- Test dependency ordering, crash-restart throttling, and timeout escalation in isolated unit tests.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Add `#![forbid(unsafe_code)]` to the crate root and verify `cargo clippy -- -D warnings` passes.
- [ ] Replace `$comp` template placeholders in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: Continue monolith module extraction into dedicated component repos.

### 4.2 Architecture & Feature Roadmap (Init System, Service Supervision & Daemons)

1. Implement DAG-based service dependency resolution, socket activation, and readiness notification (`sd_notify`/s6 pattern).
2. Enforce per-service cgroups v2 resource limits, capability bounding sets, and structured journal logging.
3. Add deterministic chaos/restart-backoff integration tests for crash loops and graceful shutdown timeouts.

### 4.3 Debian-Track Readiness (Debian/Mint-style stability)

This component provides base system orchestration on both tracks:

1. **Service supervision parity** — on the Debian trixie edition the live image and installed systems run `systemd`; keep service-lifecycle semantics (`sd_notify`, cgroup v2 limits, socket activation) aligned with Debian `systemd` unit behavior so units written for one track work on the other.
2. **Signed publish** — when packaged as a `.deb` via `SigmaOS-pkgs-deb`, ingestion into `trixie-sigmaos` requires the maintainer signing key (`SIGMAOS_DEB_SIGN_KEY` from CI secrets, never committed).
3. **Installed-system verification** — exercise supervision paths inside the Debian live image (`debian-live-build.yml` QEMU boot) and the installer e2e (`debian-installer-e2e.yml`) before claiming Debian-track support.
4. **Parity upkeep** — track Debian `systemd` stable releases; bump `COMPONENT.toml` `next_milestone` when a supervision gate flips.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Continue monolith module extraction into dedicated component repos
- **Test evidence:** cargo test --release green in CI
- Declared next milestone: Continue monolith module extraction into dedicated component repos
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
