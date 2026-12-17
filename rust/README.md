# otacrab rust workspace

Native Rust port of the Matter SDK's `chip-ota-provider-app`
(`examples/ota-provider-app/linux` in this repo), built on
[rs-matter](https://github.com/project-chip/rs-matter) (Rust Matter stack,
including the OTA Provider cluster `rs-matter-dm/src/clusters/ota_prov.rs` and
BDX in `rs-matter-bdx`).

The C++ SDK build is untouched; this workspace is additive.

## Layout

-   `otacrab-provider/` — the provider binary, CLI-compatible with the
    `chip-ota-provider-app` subprocess interface used by python-matter-server
    (`--passcode/--discriminator/--secured-device-port/--KVS/--filepath`) plus
    the OTA test flags `-q/-a/-c/-i/-p/-t/-u/-x/-y/-P`. The `-o` image-list mode
    of the C++ tool is intentionally not implemented: the matter server only
    ever passes `--filepath`.

## Milestones

-   M0 (this scaffold): workspace, clap CLI, golden `--help` test, CI.
-   M1: OTA image header handling (rs-matter `OtaImageHeader`) + single-file
    serving.
-   M2: provider state machine on rs-matter `OtaImagesRegistry`/`OtaImages`.
-   M3: BDX serving via rs-matter `OtaBdxHandler`; integration test against
    rs-matter's `ota_requestor` example.

## Gates

```
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings -W clippy::pedantic -W clippy::nursery
cargo test --workspace
```
