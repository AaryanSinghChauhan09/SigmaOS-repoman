# SigmaOS-repoman Wiki

`SigmaOS-repoman` is the SigmaOS unified `deb822` APT & Flatpak repository source manager (`sigmaos-repoman`).

## Implemented Features

- `add-deb822`: Renders and writes `deb822` `.sources` files enforcing `Signed-By:` and pinned suites.
- `add-flatpak`: Writes `.flatpakremote` definitions (`--dry-run` default, `--apply`, `--json`).

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`2/2` AAA integration tests passing)
