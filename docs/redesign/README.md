# Redesign — architecture, agent ecosystem & hardening (2026-12-26 → 2026-12-28)

Branch `redesign/architecture-agent-ecosystem` (created from `v2` @ `311dfee`; `v2` unchanged). All approved **P0/P1 hardening, manual E2E resume/JD QA fixes, `rust-anything` analysis, and documentation refreshes** are implemented, verified, and pushed.

| Deliverable | Canonical doc |
|---|---|
| Current-state audit & verification baseline | [AUDIT-2026-12-26.md](AUDIT-2026-12-26.md) |
| Competitor comparison & differentiation | [COMPETITOR_ANALYSIS.md](COMPETITOR_ANALYSIS.md) · [PRODUCT_RESEARCH.md](PRODUCT_RESEARCH.md) |
| Brand decision (**`Koorpu`** selected; `Vettora` rejected) | [NAMING-AND-RESEARCH.md](NAMING-AND-RESEARCH.md) |
| Target architecture, ADR-0016 & folder tree | [ARCHITECTURE_PROPOSAL.md](ARCHITECTURE_PROPOSAL.md) · [RUST-TS-PYTHON-DECISION.md](RUST-TS-PYTHON-DECISION.md) |
| Agent ecosystem, MCP & multi-harness matrix | [AGENT_ECOSYSTEM.md](AGENT_ECOSYSTEM.md) |
| Completed ledger & P1/P2 roadmap | [PRODUCT_ROADMAP.md](PRODUCT_ROADMAP.md) |
| Staged migration plan & rollback points | [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) |
| Historical pre-commit snapshots (preserved) | [ARCHITECTURE-AND-MIGRATION.md](ARCHITECTURE-AND-MIGRATION.md) · [P0-2-FINDINGS.md](P0-2-FINDINGS.md) |

## Shipped on `redesign/architecture-agent-ecosystem`

| Commit | Summary |
|---|---|
| `7cecd21` | Fixed broken `applyos/` → `koorpu/` paths in CI, bootstrap, `boards.rs`, `enterprise.rs`, `main.rs`, `skills.rs`; fixed `lifecycle.test.ts` (929/929 TS pass); hardened `robots.rs`, `integrity.rs`, `mcp.rs`; fixed `export_seen_json` (`rank_verdict`); wired `working_languages`. |
| `3260e83` | Added CLI commands `analytics`, `eligibility`, `export-seen`, `import-seen`; deduplicated `doctor` targets; locked **`Koorpu`** (`KOOR-poo`, కూర్పు) brand; refreshed README & docs. |
| `23a3ba5` | Hardened `integrity.rs` (`<|endoftext|>`, `user:`, `developer:`, unclosed `<!--`), capped MCP input byte lengths, added Rust `eval_corpus` runner. |
| `23694b5` | Scoped `opencode.json`, `.claude/settings.json`, and `security_guards.py` allowlists to read-only `koorpu` subcommands symmetrically. |
| `8486491` | Added live `koorpu eligibility --fetch` official-URL verification (robots + SSRF IP-pinned) promoting evaluated gates to `EvidenceStatus::Verified`. |
| `ea0a23f` | Added weekly `.github/workflows/security-audit.yml` (`security_guards`, `cargo audit`, `bun audit`); expanded Rust `eval_corpus` to all 4 suites (`dedupe`, `gates`, `ranking`, `documents`). |
| `b807f8e` | Fixed **7 real bugs** caught by manual E2E resume/JD testing: US citizenship/clearance hard-stop, `CandidateProfile` `snake_case` aliases (`ctc_floor`, `grad_year`, etc.), `import-seen` preserving `deadline`, `upskill` rejecting `"go-to-market"`, `rank` sorting `(eligible DESC, score DESC)`, `.txt`/`.md` `--from-resume`, and `init` brand string. |
| `7da096b` | Fixed **12 CRITICAL/HIGH bugs** from deep audit: Workday date overflow DoS, UTF-8 panics in `eligibility_gate` & `provenance.rs`, `is_date_only` off-by-two, FTS5 dangling `AND`/`OR`, IPv6/IPv4 SSRF bypasses, tracker preservation on conflict, `ops.rs` canonical `seen` deadlines, streaming `read_body_limited`, `strip_ats_html` `<` & `<scripting>`, Unicode word boundaries, `pdftotext --`. |
| `3a3d16c` | Fixed **Wave 2** bugs: `apply`/`interview --fetch` on empty cached description, removed `"(no description returned)"` sentinel, standalone CV Experience section, real LaTeX compile error reporting, `integrityFindings` in `apply` JSON, `location_gate` `"non-remote"`/country boundaries, `bond_gate`/`integrity.rs` clause-scoped negation, `time_words` `"years"`, inline bullet `source:` provenance, `pii` map `0o600`, MCP `2 MiB` stdin line cap. |
| `174f37b` | Added text-mode `integrityFindings` warning in `koorpu apply`, preserved user-authored tracker notes across re-apply, added `--deadline`/`--channel`/`--cv-file` + `--format json` to `tracker set`, and failed loudly on missing `--template`. |

## Verified Reality

- **Single release binary:** `koorpu-rs/target/release/koorpu` (**`6.1 MB`**, `koorpu 1.0.0`, zero API keys, MCP `2025-11-25` with 10 annotated read-only tools).
- **`rust-anything` analysis (2026-12-28):** `koorpu/` TS has **10 packages · 94 source files · 84 units (`75 ready`, `9 caution`, `0 blocked`, 0 external deps)** and **717 obligations**; `tools/` Python has **16 units (`12 ready`, `4 caution`, `openpyxl`/`pypdf` `unknown`)**. TypeScript units stay intact until formal `rust-anything` parity gates pass; Python `verify_pdf.py` and CI guards stay Python.
- **Remaining larger initiatives:** `framework/scoring.json` v2 (domain-neutral competencies + multi-market gates), structured CV AST claim-ID verifier, opportunistic monolith splits (`scoring.rs`, `main.rs`), formal IP India/WIPO/USPTO Nice 9/35/42 search for **`Koorpu`**.
