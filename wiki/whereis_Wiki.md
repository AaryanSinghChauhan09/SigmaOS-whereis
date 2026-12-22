# SigmaOS-whereis Component Wiki

whereis(1)-compatible binary/source/man locator: fixed+PATH bin dirs, man-section matching, /usr/src expansion, -b/-m/-s/-B/-M/-S/-f/-l/-g/-u

## Overview

SigmaOS-whereis is a SigmaOS component. **Kind:** library · **Category:** system

**Provides:** `whereis`, `sigmaos-whereis`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 8 unit tests green; behavior verified vs debianutils whereis; clippy -D warnings clean; fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** -u unusual-entry semantics refinement; info-page (.info) matching; hardlinks dedup

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
