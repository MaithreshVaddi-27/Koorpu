# Koorpu Documentation

This directory is the engineering record for **Koorpu** (`KOOR-poo`, Telugu: కూర్పు — *local-first, evidence-verified career intelligence*, formerly ApplyOS): design, architecture decisions, verification, competitive research, and operational guides. Start at the top; treat the historical section as a closed archive.

## Start here (Current — December 2026)

- **[redesign/README.md](./redesign/README.md)** — active architecture, competitive research, ADR-0016 convergence status, agent ecosystem matrix, and P0/P1/P2 roadmap (`redesign/architecture-agent-ecosystem`).
- **[redesign/AUDIT-2026-12-26.md](./redesign/AUDIT-2026-12-26.md)** — verified audit, live test baselines, and independent Architecture + Security reviews.
- **[redesign/PRODUCT_ROADMAP.md](./redesign/PRODUCT_ROADMAP.md)** — completed P0/P1 foundation + remaining future backlog.
- **[redesign/NAMING-AND-RESEARCH.md](./redesign/NAMING-AND-RESEARCH.md)** — owner-approved **`Koorpu`** brand selection and live availability evidence.
- **[guides/HARNESS-SETUP.md](./guides/HARNESS-SETUP.md)** — configuring **OpenCode (default)**, **Claude Code**, **Codex CLI**, **Antigravity CLI**, and **Factory Droid** with `koorpu mcp` (`2025-11-25`, 10 annotated read-only tools).
- **[PROJECT_BLUEPRINT.md](./PROJECT_BLUEPRINT.md)** — master blueprint and twelve-phase architecture history.
- **[IMPLEMENTATION_STATUS.md](./IMPLEMENTATION_STATUS.md)** — verified status ledger across all twelve phases.
- **[FEATURE_MATRIX.md](./FEATURE_MATRIX.md)** — verified capability comparison against `career-ops`, `ai-job-search`, and peers.
- **[RELEASING.md](./RELEASING.md)** — how releases are vetted and cut (tag-gated binary builds).
- **[architecture/HYBRID_UPDATE_PROPOSAL_2026-12-08.md](./architecture/HYBRID_UPDATE_PROPOSAL_2026-12-08.md)** + **[roadmap/hybrid-build-packets/](./roadmap/hybrid-build-packets/README.md)** — hybrid convergence build packets (ADR-0011, superseded unit-by-unit by ADR-0016).

## Reference by topic

| Section | Contents |
|---|---|
| [redesign/](./redesign/README.md) | 2026-12 redesign pack: audit, competitor analysis, Rust/TS/Python decision, agent ecosystem, roadmap |
| [architecture/](./architecture/README.md) | Target state, system design, and ADRs (`0001`–`0016`) |
| [design/](./design/README.md) | Product requirements, provider SDK, plugin architecture, public API, CLI, UX, and document formats |
| [engineering/](./engineering/README.md) | Standards, testing, evaluation, and performance |
| [quality/](./quality/ACCURACY-AND-EVALUATION.md) | Accuracy, evaluation, and security architecture |
| [roadmap/](./roadmap/README.md) | Master roadmap, dependencies, and risk register |
| [security/](./security/README.md) | Threat model, privacy data flows, and security testing |
| [developer/](./developer/README.md) | Getting started, contribution, portal and command authoring, and glossary |
| [research/](./research/README.md) | Competitive analysis and technology ecosystem |
| [v2/](./v2/ARCHITECTURE.md) | Benchmarks, parity matrix, security audit, licensing, and folder structure |

## Cross-cutting records

| Document | Purpose |
|---|---|
| [DECISION_LOG.md](./DECISION_LOG.md) | Every architectural decision, with a pointer to its ADR |
| [CHANGE_IMPACT_MATRIX.md](./CHANGE_IMPACT_MATRIX.md) | "If I change X, what else must change?" |
| [OPEN_QUESTIONS.md](./OPEN_QUESTIONS.md) | Open questions, owners, and blockers |
| [COMPANY_PORTAL_SCRAPER.md](./COMPANY_PORTAL_SCRAPER.md) | `careers-search` design: verified ATS endpoints, seed registry, and declined boards |

## Generated artifacts and provenance

- [ApplyOS-setup-guide.pdf](./ApplyOS-setup-guide.pdf) — generated setup and architecture guide; regenerate with `python docs/generate_setup_guide.py`.
- [PROVENANCE.md](../koorpu/PROVENANCE.md) — clean-room origin log for every engine module.
- [examples/](./examples/) — shareable sample outputs; no personal data.

## Historical records (closed — not a live backlog)

- [phases/](./archive/v1-history/phases/README.md) — detailed plan and result for each v1 phase.
- [strategy-audit/](./archive/v1-history/strategy-audit/README.md) — dated 2026-12-10/11 product, security, performance, and release audits (`00`–`17`).
- [AUDIT_2026-10-09.md](./archive/AUDIT_2026-10-09.md) — v1 re-audit, deletion log, and fix order.
- [UPGRADES_2026-10-11.md](./archive/UPGRADES_2026-10-11.md) — completed v1 upgrades and declined items with evidence.
- [EXTERNAL_SOURCES_2026-10-10.md](./archive/EXTERNAL_SOURCES_2026-10-10.md) and [WEB_RESEARCH_2026-10-10.md](./archive/WEB_RESEARCH_2026-10-10.md) — captured source research for provenance.
