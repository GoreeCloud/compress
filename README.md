# GoreeCloud Compress

**Compress intelligently. Extract securely.**

Internal document revision: rev.3. External document version: 1.0.0. Last edited: 2026-12-14T22:29:59+00:00. Status: development candidate; not a release.

I intend Compress to be a native, local-first archive studio. This candidate recognizes archive signatures, provides checked byte accounting and offers restricted read-only POSIX USTAR and classic ZIP inventory. No extraction, compression, archive creation, encryption, network access or GUI. Use an explicitly selected local input with `cargo run --locked --offline -- probe < selected-file`, or `cargo run --locked --offline -- capabilities`. Reads at most 512 bytes (waits for EOF or 512 bytes). Exit 0 candidate, 3 unknown, 1 input failure, 2 invalid/unsupported operation. Signature matches are advisory, not evidence of validity. No account or external service needed.

Use `cargo run --locked --offline -- list-ustar < selected.tar` for regular-file and directory metadata. At most 16 MiB input and 4096 entries; complete block framing, header checksums and end markers required. Unsupported extensions and non-ASCII names are refused. No file content verification, path safety guarantee or partial inventory on structural failure. Exit 4 for refusal. EOF required; no stream timeout.

Rust 1.85.0, dependency-free original GPL-3.0-or-later source; third-party adapter rights require review. Only Linux CLI validation in this candidate. No release or deployment.

[Roadmap](docs/ROADMAP.md) · [Features](docs/FEATURES.md) · [Objectives](docs/OBJECTIVES.md) · [Security](docs/SECURITY.md) · [License](LICENSE)

Use `cargo run --locked --offline -- list-zip < selected.zip` for metadata only: classic single-volume ZIP, stored or deflated method labels, printable ASCII names, no extra fields, comments, encryption, streaming descriptors or ZIP64. Input 16 MiB, 4096 entries; no decoding or payload checks. Unsupported input is refused; EOF required.
