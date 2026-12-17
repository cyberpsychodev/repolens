# RepoLens

**Which crates depend on the library you want to replace?** Explore Cargo.lock dependency graphs offline, inspect reverse dependencies and export Graphviz DOT.

[![Rust checks](https://github.com/cyberpsychodev/repolens/actions/workflows/ci.yml/badge.svg)](https://github.com/cyberpsychodev/repolens/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/cyberpsychodev/repolens)](https://github.com/cyberpsychodev/repolens/releases/latest)
[![MIT](https://img.shields.io/badge/license-MIT-88d4f2)](LICENSE)

**[Download Windows x64](https://github.com/cyberpsychodev/repolens/releases/latest/download/repolens-windows-x64.zip)** · [Releases](https://github.com/cyberpsychodev/repolens/releases) · [Türkçe](README.tr.md)

![Open a Rust dependency graph with the bundled sample](docs/preview.png)

## Compare · v0.2.2

Choose two packages in **Compare**. Click a category card to isolate it, star the rows you care about and export a filtered CSV or Markdown report. Bars show magnitude within a row. The right column shows B minus A and percentage change relative to the absolute value of A.

![Compare](docs/compare.png)

[30 measures and 20 comparison functions](docs/checks.md) · Run `cargo test --locked` to verify.

    repolens-cli --compare examples/studio.lock 1 2

Add a metric number and ceiling for CI. The command fails when B exceeds the ceiling or is undefined. All indices start at 1.


## First run

Extract the ZIP and launch **repolens.exe**. The desktop app uses Rust, egui and OpenGL. The Windows build is portable and unsigned.

Choose **math** in the sample workspace and switch to **Used by**. Five packages depend on it directly. Click any node to explore its neighborhood, or filter the package list by name or version.

Open a real `Cargo.lock` with **Open lockfile** or drop it onto the window. **Export DOT** saves the entire resolved graph. The desktop shows six neighbors per page. The reachable count always follows forward dependencies, even when viewing reverse edges.

[View sample file](examples/studio.lock) · [Report a problem](https://github.com/cyberpsychodev/repolens/issues/new)

## CLI

The ZIP contains a separate **repolens-cli.exe**. In PowerShell, prefix the program name with `.\`. From the extracted folder, use the sample in `examples`.

```sh
repolens-cli examples/studio.lock > graph.dot
# Optional, with Graphviz installed
dot -Tsvg graph.dot -o graph.svg
```

## How to interpret results

Lockfiles include platform and optional dependencies. This is a graph of locked packages, not a precise build plan. Ambiguous references are counted and skipped. No build scripts or Cargo commands run while inspecting a file.

## Build from source

Install [stable Rust](https://rustup.rs/) and your platform's C++ build tools. The CLI can be built without the desktop dependencies.

```sh
git clone https://github.com/cyberpsychodev/repolens.git
cd repolens
cargo run --locked
cargo run --locked --no-default-features --bin repolens-cli -- examples/studio.lock
cargo test --locked
```

## Container

```sh
docker run --rm ghcr.io/cyberpsychodev/repolens:v0.2.2
```

The image runs the CLI on the bundled sample. Mount files read-only and pass the in-container path to analyze your own data.

## Contributing

Include your OS, version and a small, sanitized reproduction when reporting a bug. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` before opening a pull request.

[MIT license](LICENSE) · Built by [cyberpsychodev](https://github.com/cyberpsychodev)

## v0.2.0 · Audit · Path finder

Use the desktop tabs or launch directly with [`--analysis`](docs/analysis.png) / [`--tools`](docs/tools.png).

1. Rank by reverse dependencies
2. Rank by direct imports
3. Locate leaf crates
4. Find workspace roots
5. Filter repeated crate names
6. Pin packages for the session
7. Trace transitive dependents
8. Find shortest import paths
9. Copy a dependency chain
10. Export the current audit as TSV
