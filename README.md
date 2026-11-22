# Rust for Data Engineering

[![CI](https://github.com/paiml/rust-de-specialization/actions/workflows/ci.yml/badge.svg)](https://github.com/paiml/rust-de-specialization/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Coursera](https://img.shields.io/badge/Coursera-Specialization-2A73CC?logo=coursera&logoColor=white)](https://www.coursera.org/specializations/rust)
[![Rust](https://img.shields.io/badge/Rust-1.95-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

<p align="center">
  <img src="assets/hero.svg" alt="Rust for Data Engineering: Coursera Specialization" width="100%"/>
</p>

**Fast, Reliable & Correct Data Pipelines in Rust.** A [31-Course Coursera Specialization](https://www.coursera.org/specializations/rust) that takes you from Rust fundamentals through embedded databases, async ETL, analytics, GUI work, parallelism, and compile-time correctness — all the way to formal-contract-gated production pipelines.

> 🎓 **Enroll on Coursera** → <https://www.coursera.org/specializations/rust>

## Table of Contents

- [What You'll Learn](#what-youll-learn)
- [Courses](#courses)
  - [Dashboard Order](#dashboard-order) — publication order
  - [Recommended Learning Sequence](#recommended-learning-sequence) — order to take them in
- [Run the Demos](#run-the-demos)
- [Capstone Projects](#capstone-projects)
- [Instructors](#instructors)
- [License](#license)

## What You'll Learn

The curriculum is organized into five tracks that mirror the modern data engineering stack:

- **Foundations & Systems** — Rust fundamentals, Linux desktop, terminal workflows, CLI tools, and shipping production binaries.
- **Data, Databases & Algorithms** — SQLite, MySQL, Postgres, DuckDB, Polars, graph algorithms, and RAG pipelines.
- **Cloud & DataOps** — Serverless on AWS, GCP, monitoring & automation, CI/CD, and containers for data pipelines.
- **AI & Adjacent Languages** — Claude-driven workflows, Zig for systems work, and WebAssembly.
- **Methodology & Ethics** — Data ethics, Agile with AI, design by provable contracts, and Big-O thinking from Python to Rust.

## Courses

Two views of the same 31 courses: **dashboard order** (publication order, below) and **recommended learning sequence** (re-ordered for dependency, [further down](#recommended-learning-sequence)). All 31 are 🟢 **Launched** (live on Coursera).

### Dashboard Order

| # | Course | Status | Instructor | Companion Repo |
|---|---|---|---|---|
| 1 | [Rust from Zero](https://www.coursera.org/learn/rust) | 🟢 Launched | Liam Parker | — |
| 2 | [SQLite for Rust](https://www.coursera.org/learn/sqlite) | 🟢 Launched | Alfredo Deza | [paiml/rust-for-sqlite](https://github.com/paiml/rust-for-sqlite) |
| 3 | [ETL Pipelines with Rust](https://www.coursera.org/learn/etl) | 🟢 Launched | Noah Gift | [this repo](https://github.com/paiml/rust-de-specialization) |
| 4 | [Linux Desktop from Zero](https://www.coursera.org/learn/linux) | 🟢 Launched | Noah Gift | — |
| 5 | [Polars from Zero](https://www.coursera.org/learn/polars) | 🟢 Launched | Alfredo Deza | [paiml/polars-fundamentals](https://github.com/paiml/polars-fundamentals) |
| 6 | [Rust Serverless](https://www.coursera.org/learn/lambda) | 🟢 Launched | Noah Gift | [paiml/rust-serverless-data-engineering](https://github.com/paiml/rust-serverless-data-engineering) |
| 7 | [Data Ethics](https://www.coursera.org/learn/ethical) | 🟢 Launched | Noah Gift | — |
| 8 | [Agile With AI](https://www.coursera.org/learn/agile-with-ai) | 🟢 Launched | Noah Gift | — |
| 9 | [Zig from Zero](https://www.coursera.org/learn/zig) | 🟢 Launched | Noah Gift | [paiml/zig-from-zero](https://github.com/paiml/zig-from-zero) |
| 10 | [Rust GUI from Zero](https://www.coursera.org/learn/gui) | 🟢 Launched | Noah Gift | [paiml/rust-gui-from-zero](https://github.com/paiml/rust-gui-from-zero) |
| 11 | [Terminal from Zero](https://www.coursera.org/learn/terminal) | 🟢 Launched | Noah Gift | — |
| 12 | [Rust on GCP](https://www.coursera.org/learn/rust-gcp) | 🟢 Launched | Noah Gift | — |
| 13 | [Shipping Rust](https://www.coursera.org/learn/ship) | 🟢 Launched | Noah Gift | [paiml/shipping-rust](https://github.com/paiml/shipping-rust) |
| 14 | [Claude from Zero](https://www.coursera.org/learn/claude) | 🟢 Launched | Noah Gift | [paiml/claude-from-zero](https://github.com/paiml/claude-from-zero) |
| 15 | [Rust CLI from Zero](https://www.coursera.org/learn/cli) | 🟢 Launched | Alfredo Deza | [paiml/rust-cli](https://github.com/paiml/rust-cli) |
| 16 | [Graph Algorithms with Rust](https://www.coursera.org/learn/graph) | 🟢 Launched | Noah Gift | [paiml/rust-graph-algorithms](https://github.com/paiml/rust-graph-algorithms) |
| 17 | [MySQL from Zero](https://www.coursera.org/learn/queries) | 🟢 Launched | Alfredo Deza | [paiml/mysql-from-zero](https://github.com/paiml/mysql-from-zero) |
| 18 | [Postgres from Zero](https://www.coursera.org/learn/postgres) | 🟢 Launched | Alfredo Deza | [paiml/postgres-from-zero](https://github.com/paiml/postgres-from-zero) |
| 19 | [RAG from Zero](https://www.coursera.org/learn/rag) | 🟢 Launched | Noah Gift | [paiml/rag-from-zero](https://github.com/paiml/rag-from-zero) |
| 20 | [DuckDB from Zero](https://www.coursera.org/learn/duckdb) | 🟢 Launched | Alfredo Deza | [paiml/duckdb-from-zero](https://github.com/paiml/duckdb-from-zero) |
| 21 | [Valkey from Zero](https://www.coursera.org/learn/valkey) | 🟢 Launched | Noah Gift | [paiml/valkey-from-zero](https://github.com/paiml/valkey-from-zero) |
| 22 | [Rust for Data Source Monitoring and Automation](https://www.coursera.org/learn/monitoring) | 🟢 Launched | Alfredo Deza | [this repo](https://github.com/paiml/rust-de-specialization) |
| 23 | [Rust DataOps: CI/CD and Containers for Data Pipelines](https://www.coursera.org/learn/pipeline) | 🟢 Launched | Alfredo Deza | [this repo](https://github.com/paiml/rust-de-specialization) |
| 24 | [HelixDB from Zero](https://www.coursera.org/learn/helixdb) | 🟢 Launched | Noah Gift | [paiml/helixdb-from-zero](https://github.com/paiml/helixdb-from-zero) |
| 25 | [Design by Provable Contracts](https://www.coursera.org/learn/dbc) | 🟢 Launched | Noah Gift | [paiml/design-by-provable-contracts](https://github.com/paiml/design-by-provable-contracts) |
| 26 | [IaC from Zero](https://www.coursera.org/learn/iac) | 🟢 Launched | Noah Gift | [paiml/iac-from-zero](https://github.com/paiml/iac-from-zero) |
| 27 | [TUI from Zero](https://www.coursera.org/learn/tui) | 🟢 Launched | Noah Gift | [paiml/tui-from-zero](https://github.com/paiml/tui-from-zero) |
| 28 | [WASM from Zero](https://www.coursera.org/learn/wasm) | 🟢 Launched | Noah Gift | [paiml/wasm-from-zero](https://github.com/paiml/wasm-from-zero) |
| 29 | [Bash to Rust: From Zero](https://www.coursera.org/learn/bashrs) | 🟢 Launched | Noah Gift | [paiml/bashrs-from-zero](https://github.com/paiml/bashrs-from-zero) |
| 30 | [Big O Notation: Python to Rust](https://www.coursera.org/learn/bigo) | 🟢 Launched | Noah Gift | [paiml/big-o-python-to-rust](https://github.com/paiml/big-o-python-to-rust) |
| 31 | [OO: Python to Rust](https://www.coursera.org/learn/oo) | 🟢 Launched | Noah Gift | [paiml/oo-python-to-rust](https://github.com/paiml/oo-python-to-rust) |


### Recommended Learning Sequence

The same 31 courses, re-ordered for learning. Canonical source: [SEQUENCE.md](./SEQUENCE.md).

| Order | # | Course | Status |
|---|---|---|---|
| 1 | 1 | [Rust from Zero](https://www.coursera.org/learn/rust) | 🟢 |
| 2 | 11 | [Terminal from Zero](https://www.coursera.org/learn/terminal) | 🟢 |
| 3 | 15 | [Rust CLI from Zero](https://www.coursera.org/learn/cli) | 🟢 |
| 4 | 13 | [Shipping Rust](https://www.coursera.org/learn/ship) | 🟢 |
| 5 | 30 | [Big O Notation: Python to Rust](https://www.coursera.org/learn/bigo) | 🟢 |
| 6 | 31 | [OO: Python to Rust](https://www.coursera.org/learn/oo) | 🟢 |
| 7 | 29 | [Bash to Rust: From Zero](https://www.coursera.org/learn/bashrs) | 🟢 |
| 8 | 2 | [SQLite for Rust](https://www.coursera.org/learn/sqlite) | 🟢 |
| 9 | 20 | [DuckDB from Zero](https://www.coursera.org/learn/duckdb) | 🟢 |
| 10 | 5 | [Polars from Zero](https://www.coursera.org/learn/polars) | 🟢 |
| 11 | 18 | [Postgres from Zero](https://www.coursera.org/learn/postgres) | 🟢 |
| 12 | 17 | [MySQL from Zero](https://www.coursera.org/learn/queries) | 🟢 |
| 13 | 21 | [Valkey from Zero](https://www.coursera.org/learn/valkey) | 🟢 |
| 14 | 24 | [HelixDB from Zero](https://www.coursera.org/learn/helixdb) | 🟢 |
| 15 | 3 | [ETL Pipelines with Rust](https://www.coursera.org/learn/etl) | 🟢 |
| 16 | 22 | [Rust for Data Source Monitoring and Automation](https://www.coursera.org/learn/monitoring) | 🟢 |
| 17 | 16 | [Graph Algorithms with Rust](https://www.coursera.org/learn/graph) | 🟢 |
| 18 | 6 | [Rust Serverless](https://www.coursera.org/learn/lambda) | 🟢 |
| 19 | 12 | [Rust on GCP](https://www.coursera.org/learn/rust-gcp) | 🟢 |
| 20 | 26 | [IaC from Zero](https://www.coursera.org/learn/iac) | 🟢 |
| 21 | 23 | [Rust DataOps: CI/CD and Containers for Data Pipelines](https://www.coursera.org/learn/pipeline) | 🟢 |
| 22 | 8 | [Agile With AI](https://www.coursera.org/learn/agile-with-ai) | 🟢 |
| 23 | 14 | [Claude from Zero](https://www.coursera.org/learn/claude) | 🟢 |
| 24 | 19 | [RAG from Zero](https://www.coursera.org/learn/rag) | 🟢 |
| 25 | 25 | [Design by Provable Contracts](https://www.coursera.org/learn/dbc) | 🟢 |
| 26 | 9 | [Zig from Zero](https://www.coursera.org/learn/zig) | 🟢 |
| 27 | 4 | [Linux Desktop from Zero](https://www.coursera.org/learn/linux) | 🟢 |
| 28 | 27 | [TUI from Zero](https://www.coursera.org/learn/tui) | 🟢 |
| 29 | 10 | [Rust GUI from Zero](https://www.coursera.org/learn/gui) | 🟢 |
| 30 | 28 | [WASM from Zero](https://www.coursera.org/learn/wasm) | 🟢 |
| 31 | 7 | [Data Ethics](https://www.coursera.org/learn/ethical) | 🟢 |

## Run the Demos

The seven demo crates build with the Rust toolchain pinned in `rust-toolchain.toml` (1.95.0, with `rustfmt`, `clippy` and `llvm-tools-preview`). Ubuntu also needs a C linker (`build-essential`); macOS needs the Xcode Command Line Tools. The same steps run in CI.

### Linux (Ubuntu 24.04)

```bash
sudo apt-get update && sudo apt-get install -y build-essential curl
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain 1.95.0 --component clippy --component rustfmt
. "$HOME/.cargo/env"
cargo test --workspace
```

### macOS

The weekly canary runs the same build on macOS.

```bash
xcode-select --install   # skip if already installed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain 1.95.0 --component clippy --component rustfmt
. "$HOME/.cargo/env"
cargo test --workspace
```

## Capstone Projects

<p align="center">
  <img src="capstones/banner.svg" alt="Capstone Projects" width="100%"/>
</p>

Every course includes a hands-on capstone that integrates all modules into a realistic scenario. Completed capstones make great portfolio artifacts to share on LinkedIn or GitHub. Browse the [`capstones/`](capstones/) directory for full project briefs.

Two courses ship **Playground Readings** — zero-install companion walkthroughs that run entirely on the [Rust Playground](https://play.rust-lang.org/), so you can master the core concepts in the browser before tackling the full capstone:

- [Course 1 — Rust from Zero](capstones/c01-capstone-reading.md): six lesson-aligned exercises covering Rust fundamentals.
- [Course 3 — ETL Pipelines with Rust](capstones/c03-capstone-reading.md): eight lesson-aligned sections on async pools, typed row deserialization, idempotent migrations, RAII-rollback transactions, and row-aligned validation.

## Instructors

- **[Noah Gift](https://github.com/noahgift)** — Founder, Pragmatic AI Labs · Duke University faculty
- **[Alfredo Deza](https://github.com/alfredodeza)** — Author and content creator · Python, Rust, DevOps, ML
- **Liam Parker** — Rust educator

## License

Course content © Pragmatic AI Labs. Code examples are released under the [MIT License](LICENSE).

<!-- FUNNEL-001 footer: replace rust-de-specialization with the repo name -->
---
📚 **Learn this hands-on:** [Pragmatic AI Labs courses on Coursera](https://www.coursera.org/partners/pragmatic-ai-labs?utm_source=github&utm_medium=readme&utm_campaign=funnel_2026q4&utm_content=rust-de-specialization) · ✉ [Free newsletter](https://ds500.paiml.com/mailing?utm_source=github&utm_medium=readme&utm_campaign=funnel_2026q4&utm_content=rust-de-specialization)
