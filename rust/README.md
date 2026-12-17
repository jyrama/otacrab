# otacrab rust workspace

Native Rust port of the Matter SDK's `chip-ota-provider-app`
(`examples/ota-provider-app/linux` in this repo), built on
[rs-matter](https://github.com/project-chip/rs-matter) (Rust Matter stack,
including the OTA Provider cluster `rs-matter-dm/src/clusters/ota_prov.rs` and
BDX in `rs-matter-bdx`).

The C++ SDK build is untouched; this workspace is additive.

## Layout

-   `otacrab-provider/` — the provider binary, CLI-compatible with
    `chip-ota-provider-app` (same flags: `-f/-o/-q/-a/-c/-i/-p/-t/-u/-x/-y/-P`).

## Milestones

-   M0 (this scaffold): workspace, clap CLI, golden `--help` test, CI.
-   M1: OTA image header parse/validate (spec §11.21.1) + `--otaImageList` JSON.
-   M2: provider state machine on rs-matter `OtaImagesRegistry`/`OtaImages`.
-   M3: BDX serving via rs-matter `OtaBdxHandler`; integration test against
    rs-matter's `ota_requestor` example.

## Gates

```
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic -W clippy::nursery
cargo test --workspace
```
