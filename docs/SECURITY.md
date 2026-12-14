# Security boundary

Internal document revision: rev.3. External document version: 1.0.0. Last edited: 2026-12-14T22:29:59+00:00. Status: development candidate; not a release.

Restricted USTAR and classic ZIP structural readers only, no decoder, extraction or network access. Inventory names are display labels, never approved filesystem paths. No data integrity authentication; 16 MiB input and 4096 entry caps, strict framing and no partial inventory. EOF required; external timeout not implemented. Signature matches may be false positives; unknown does not prove invalidity. Independent accounting primitive is not an enforced sandbox or decoder quota. Extraction remains disabled until original entry identity, filesystem containment, cancellation, resource limits and recovery tests are qualified. Prior historical prototype was not recovered; this is fresh original source. No third-party codec imported.

ZIP local and directory metadata must agree within the supported subset. No claim of general ZIP validation, safe path handling, content integrity, permissions or extraction. No third-party ZIP library admitted.
