# Third-party notices and acknowledgments
This development branch contains attributed MIT-licensed SCID format adaptations and benchmark tooling.

## Brett — selected reuse
https://github.com/Lakis01/Brett at 61cf21fa7f9a05f7031df5287e20b04741d9a7be.
Upstream LICENSE identifies Copyright (c) 2026 Markus Hinterreiter; source MIT, subject to per-file provenance. Selected paths: src/scid.rs and src/scid/writer.rs. Other Brett components are comparison references, not runtime dependencies. Retain full original license and contributor notices before copying; record source paths, authors, exact revision and modifications. Credit Brett prominently in README, package documentation and release notes. No upstream ICCF data, artwork or unrelated assets imported.

## Other implementations
https://github.com/intermezzo-chess/scidtopgn currently declares GPL-3.0-or-later: external oracle only unless a specific compatible historical revision is independently proven. SCID and SCID vs. PC are independent reference tools; no GPL code linked or copied.

## PlyByte development tooling

The paired benchmark runner, its tests, and reference workload definitions
are imported verbatim from ForcePly PlyByte under MIT. See
docs/benchmarks/upstream/plybyte/README.md and the retained license.

## Brett SCID physical codec adaptation

Copyright (c) 2026 Markus Hinterreiter. Adapted from Brett's MIT-licensed
src/scid.rs at 61cf21fa7f9a05f7031df5287e20b04741d9a7be.
See docs/provenance/brett-scid.md and docs/provenance/BRETT-LICENSE.
