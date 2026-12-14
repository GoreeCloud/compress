# Security boundary

Internal document revision: rev.2. External document version: 1.0.0. Last edited: 2026-12-14T22:25:17+00:00. Status: development candidate; not a release.

Restricted USTAR structural reader only, no decoder, extraction or network access. Inventory names are display labels, never approved filesystem paths. No data integrity authentication; 16 MiB input and 4096 entry caps, strict framing and no partial inventory. EOF required; external timeout not implemented. Signature matches may be false positives; unknown does not prove invalidity. Independent accounting primitive is not an enforced sandbox or decoder quota. Extraction remains disabled until original entry identity, filesystem containment, cancellation, resource limits and recovery tests are qualified. Prior historical prototype was not recovered; this is fresh original source. No third-party codec imported.
