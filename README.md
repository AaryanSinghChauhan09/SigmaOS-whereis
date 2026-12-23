# SigmaOS-whereis

Category: system
Kind: library
Language: Rust

`whereis(1)`-compatible locator for binary, source, and manual-page
files:

- **bin**: fixed system dirs (`/bin`, `/usr/bin`, `/usr/lib`, `/etc`,
  `/usr/share`, …) + `$PATH` entries; exact name match
- **man**: `/usr/share/man` tree incl. locale subdirs +
  `/usr/share/info`; matches `name.<digit>...` files
- **src**: immediate subdirs of `/usr/src` + `/opt/src`

Options: `-b`/`-m`/`-s` filters, `-B`/`-M`/`-S` path overrides with
`-f` terminator, `-l` effective paths, `-g` glob (`*`/`?`), `-u`
case-insensitive.

## Usage

```sh
whereis [-bms] [-BMS dirs -f] [-lu] [-g] name...
```

## Library

`SearchPaths`, `Categories`, `Opts`, `locate`, `parse_args`,
`search_dir`, `search_man`, `glob_match`, `expand_src_roots`.

## What's next

- Declared next milestone: -u unusual-entry semantics refinement; info-page (.info) matching; hardlinks dedup
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- SigmaOS-which — PATH-only command locator
- SigmaOS-install-info — Info dir management
