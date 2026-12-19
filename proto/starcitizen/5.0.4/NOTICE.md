# Vendored Star Citizen telemetry schema (`sc-5.0.4`)

This directory contains unmodified copies of the official telemetry protobuf
schemas used by Star Citizen Alpha 5.0.

## Source

| Item | Value |
|---|---|
| Repository | [cig-oss/starcitizen-sdk](https://github.com/cig-oss/starcitizen-sdk) |
| Tag | `sc-5.0.4` |
| Commit | `6142464dc436238ea2b69ba714de5605272742ea` |
| Original paths | `crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/api.proto`, `crates/sc-telemetry-proto/proto/sc/game/telemetry/v1/types.proto` |
| Vendored paths | `proto/starcitizen/5.0.4/sc/game/telemetry/v1/api.proto`, `proto/starcitizen/5.0.4/sc/game/telemetry/v1/types.proto` |
| Protobuf package | `sc.game.telemetry.v1` |

SHA-256 of the vendored files:

- `api.proto`: `85c348cc15324809d43e403554faf7ef18e73f792a7d3105b565582a6a8b1544`
- `types.proto`: `52d0aa4ed484207633dca653a7a72a3fbc09ceac88e0cec52b2a4676f3c22eca`

The original directory layout is preserved so `api.proto` can keep its
`import "sc/game/telemetry/v1/types.proto";` line.

Also copied from the same tag, unmodified:

- `LICENSE` — Star Citizen Developer Terms and Licence
- `NOTICE` — Cloud Imperium Games copyright notice
- `SCHEMAS.md` — schema versioning and Terms of Service note

## Changes

None. These files are verbatim copies of the tagged SDK release.

## Licence and notices

Copyright Cloud Imperium Games.

The Star Citizen Developer Terms and Licence in `LICENSE` covers these
materials. Include that licence and the required notices with every copy.
Use is limited to free, non-commercial Star Citizen projects as stated in
the licence.

`SCHEMAS.md` states that this tooling is intended for viewing your own
telemetry data. Collecting or aggregating other players' data is governed
by the Star Citizen Terms of Service, not by the SDK repository licence.
Phase 0 of this project treats that review as a prerequisite.

This project is unofficial and independent. It is neither endorsed nor
supported by Roberts Space Industries or Cloud Imperium Games.
