# SigmaOS-repoman — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-25 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS unified deb822 APT/PPA and Flatpak repository source manager
- **Category / Domain:** `system` (Package Management & Distro Parity)
- **Primary Language:** `Rust` · **Source Files:** 2 (301 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `repoman`, `deb822-sources`, `flatpak-remotes`
- **Depends On:** `SigmaOS-apt-cache`, `SigmaOS-mintinstall`

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-repoman-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Arch pacman/libalpm + AUR, Debian trixie dpkg/apt/deb822/sbuild/lintian/piuparts/autopkgtest, LMDE/Mint apt-mint, NixOS declarative manifests, Fedora dnf, openSUSE zypper, FreeBSD pkg.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.
