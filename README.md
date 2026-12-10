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

## See Also

- SigmaOS-which — PATH-only command locator
- SigmaOS-install-info — Info dir management
