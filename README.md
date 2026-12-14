# GoreeCloud Compress

**Compress intelligently. Extract securely.**

Internal document revision: rev.1. External document version: 1.0.0. Last edited: 2026-12-14T22:19:46+00:00. Status: development candidate; not a release.

I intend Compress to be a native, local-first archive studio. This candidate only recognizes selected conventional archive signatures and provides checked byte accounting; it does not validate archives, decompress, extract, create, encrypt, access networks or provide a GUI. Use an explicitly selected local input with `cargo run --locked --offline -- probe < selected-file`, or `cargo run --locked --offline -- capabilities`. Reads at most 512 bytes (waits for EOF or 512 bytes). Exit 0 candidate, 3 unknown, 1 input failure, 2 invalid/unsupported operation. Signature matches are advisory, not evidence of validity. No account or external service needed.

Rust 1.85.0, dependency-free original GPL-3.0-or-later source; third-party adapter rights require review. Only Linux CLI validation in this candidate. No release or deployment.

[Roadmap](docs/ROADMAP.md) · [Features](docs/FEATURES.md) · [Objectives](docs/OBJECTIVES.md) · [Security](docs/SECURITY.md) · [License](LICENSE)
