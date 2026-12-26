# SigmaOS-repoman

SigmaOS unified `deb822` APT/PPA & Flatpak repository source manager (`sigmaos-repoman`).

## Capabilities

- **`add-deb822`:** Generates `.sources` files enforcing `Signed-By:` keyrings, `https://`/`file:///` URIs, and pinned suites (rejecting `stable`/`testing`).
- **`add-flatpak`:** Manages `.flatpakremote` definitions with `--dry-run` default, `--apply`, and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-apt-cache](https://github.com/AaryanSinghChauhan09/SigmaOS-apt-cache) — declared dependency
- [SigmaOS-mintinstall](https://github.com/AaryanSinghChauhan09/SigmaOS-mintinstall) — declared dependency
