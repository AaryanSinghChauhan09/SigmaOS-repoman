# SigmaOS-repoman — Gaps to Become a Complete Debian Linux Distribution Component

> **Component:** `SigmaOS-repoman` · **Language:** `rust` · **Declared Status:** `Implemented`
> **Description:** SigmaOS unified deb822 APT/PPA and Flatpak repository source manager

## Current Debian-Track Readiness Snapshot

- **`.deb` Builder (`scripts/build-deb.sh` / `debian/control`):** Present
- **Registered in `SigmaOS-pkgs-deb` (`trixie-sigmaos`):** Yes
- **`debian/` Packaging Metadata:** Present
- **Tests (`tests/` or inline):** Present
- **CI Workflows (`.github/workflows/`):** Present
- **Wiki Staging (`wiki/Home.md`):** Present
- **Rust Memory Safety:** Enforced (`#![forbid(unsafe_code)]`)
- **Contract Provides:** `repoman`, `deb822-sources`, `flatpak-remotes`
- **Contract Depends On:** `SigmaOS-apt-cache`, `SigmaOS-mintinstall`
- **Next Declared Milestone:** Integrate unified GUI source editor with SigmaOS-mintsources

## Gaps to Fill for Full Debian Distribution Parity

- [ ] **Eliminate `unsafe` FFI/raw-pointer usage:** Refactor `unsafe` blocks in `src/` to safe `std`/`rustix`/`nix` abstractions and enforce `#![forbid(unsafe_code)]` at crate roots.
- [ ] **Clean-room `piuparts` & `autopkgtest` (DEP-8):** Verify install -> upgrade -> purge lifecycle in a clean `debian:trixie` chroot (`piuparts`) and add `debian/tests/control` smoke tests.
- [ ] **Reproducible build & multiarch parity:** Verify deterministic output with pinned `SOURCE_DATE_EPOCH` and cross-build parity for both `amd64` and `arm64`.

## References

- [SigmaOS Debian Edition & Packaging Guide](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Debian-Edition-And-Packaging-Guide)
- [SigmaOS Debian & Derivatives Gap Analysis](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Debian-And-Derivatives-Gap-Analysis)
- [SigmaOS-pkgs-deb Overlay](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgs-deb)
- [SigmaOS-ISO Live & Installer](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)
