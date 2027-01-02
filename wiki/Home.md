# SigmaOS-repoman

SigmaOS unified deb822 APT/PPA and Flatpak repository source manager

**Status:** Implemented · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `repoman`, `deb822-sources`, `flatpak-remotes`
- **Depends on:** `SigmaOS-apt-cache`, `SigmaOS-mintinstall`
- **Test evidence:** `cargo test --offline (2 AAA integration tests: deb822 Signed-By dry-run/apply persistence, HTTPS-only/floating-suite/traversal guards & Flatpak remote)`
- **Next milestone:** Integrate unified GUI source editor with SigmaOS-mintsources

## Overview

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

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-repoman)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
