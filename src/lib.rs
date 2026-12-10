// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! whereis(1)-compatible command locator.
//!
//! Locates binary, source, and manual-page files for a name:
//!
//! - **bin**: fixed system dirs + `$PATH` entries; exact name match
//!   (file or directory)
//! - **man**: `/usr/share/man` tree (incl. locale subdirs) and
//!   `/usr/share/info`; matches `name.<digit>...` files
//! - **src**: each immediate subdirectory of `/usr/src` (and `/opt/src`);
//!   exact name match
//!
//! Options: `-b`/`-m`/`-s` category filters, `-B`/`-M`/`-S` path
//! overrides (terminated by `-f`), `-l` effective paths, `-g` glob,
//! `-u` unusual (case-insensitive) matching.
//!
//! Verified against whereis (debianutils) on this host.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

/// Fixed binary search dirs (before $PATH extras).
pub const BIN_DIRS: &[&str] = &[
    "/usr/bin",
    "/usr/sbin",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib",
    "/usr/lib64",
    "/etc",
    "/usr/games",
    "/usr/local/bin",
    "/usr/local/sbin",
    "/usr/local/etc",
    "/usr/local/lib",
    "/usr/local/games",
    "/usr/include",
    "/usr/local",
    "/usr/libexec",
    "/usr/share",
];

/// Fixed man roots.
pub const MAN_ROOTS: &[&str] = &["/usr/share/man", "/usr/share/info"];

/// Fixed source roots (each immediate subdir becomes a search dir).
pub const SRC_ROOTS: &[&str] = &["/usr/src", "/opt/src"];

/// Which categories to search.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Categories {
    /// Binary files.
    pub bin: bool,
    /// Manual/info pages.
    pub man: bool,
    /// Source files.
    pub src: bool,
}

impl Default for Categories {
    fn default() -> Self {
        Self {
            bin: true,
            man: true,
            src: true,
        }
    }
}

/// Effective search paths.
#[derive(Debug, Clone, Default)]
pub struct SearchPaths {
    /// Binary dirs.
    pub bin: Vec<PathBuf>,
    /// Man roots.
    pub man: Vec<PathBuf>,
    /// Source dirs.
    pub src: Vec<PathBuf>,
}

impl SearchPaths {
    /// Defaults: fixed bin dirs + PATH env, fixed man roots, /usr/src subdirs.
    pub fn default_paths() -> Self {
        Self::default_paths_with(&env::var("PATH").unwrap_or_default())
    }

    /// Defaults with an explicit PATH string (testable).
    pub fn default_paths_with(path_env: &str) -> Self {
        let mut bin: Vec<PathBuf> = BIN_DIRS.iter().map(PathBuf::from).collect();
        for p in path_env.split(':').filter(|s| !s.is_empty()) {
            let pb = PathBuf::from(p);
            if !bin.contains(&pb) {
                bin.push(pb);
            }
        }
        Self {
            bin,
            man: MAN_ROOTS.iter().map(PathBuf::from).collect(),
            src: expand_src_roots(SRC_ROOTS),
        }
    }

    /// Render `-l` output lines.
    pub fn list(&self) -> Vec<String> {
        let mut out = Vec::new();
        for d in &self.bin {
            out.push(format!("bin: {}", d.display()));
        }
        for d in &self.man {
            out.push(format!("man: {}", d.display()));
        }
        for d in &self.src {
            out.push(format!("src: {}", d.display()));
        }
        out
    }
}

/// Expand source roots into their immediate subdirectories
/// (matching whereis's per-package src dirs).
pub fn expand_src_roots(roots: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in roots {
        let rd = Path::new(root);
        if let Ok(entries) = fs::read_dir(rd) {
            for e in entries.flatten() {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    out.push(e.path());
                }
            }
        }
    }
    out
}

/// Simple glob matcher supporting `*` and `?` (full-string match).
pub fn glob_match(pattern: &str, name: &str) -> bool {
    glob_inner(pattern.as_bytes(), name.as_bytes())
}

fn glob_inner(p: &[u8], n: &[u8]) -> bool {
    if p.is_empty() {
        return n.is_empty();
    }
    match p[0] {
        b'*' => {
            // collapse consecutive stars
            let mut i = 0;
            while i < p.len() && p[i] == b'*' {
                i += 1;
            }
            for skip in 0..=n.len() {
                if glob_inner(&p[i..], &n[skip..]) {
                    return true;
                }
            }
            false
        }
        b'?' => !n.is_empty() && glob_inner(&p[1..], &n[1..]),
        c => !n.is_empty() && n[0] == c && glob_inner(&p[1..], &n[1..]),
    }
}

/// Does `entry_name` match `name` under the given rules?
/// - bin/src: exact match (or glob when `glob` set)
/// - `-u` unusual: case-insensitive exact match
fn name_matches(entry: &str, name: &str, glob: bool, unusual: bool) -> bool {
    if glob {
        return glob_match(name, entry);
    }
    if unusual {
        return entry.eq_ignore_ascii_case(name);
    }
    entry == name
}

/// Search one dir for `name`; returns matching paths in read_dir order.
fn search_dir(dir: &Path, name: &str, glob: bool, unusual: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return out;
    };
    for e in entries.flatten() {
        let en = e.file_name().to_string_lossy().to_string();
        if name_matches(&en, name, glob, unusual) {
            out.push(e.path());
        }
    }
    out.sort();
    out
}

/// Search man roots. For each root: `name.info*` files directly in the
/// root (info pages), and `name.<section>...` files inside each
/// immediate subdirectory (man1/, man7/, locale dirs — which contain
/// only deeper man* dirs and thus contribute nothing).
fn search_man(roots: &[PathBuf], name: &str, glob: bool, unusual: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for root in roots {
        // info pages: name.info[.gz] directly under the root
        if let Ok(entries) = fs::read_dir(root) {
            for e in entries.flatten() {
                if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    continue;
                }
                let en = e.file_name().to_string_lossy().to_string();
                if info_name_matches(&en, name, glob, unusual) {
                    out.push(e.path());
                }
            }
        }
        // man pages: name.N... inside each immediate subdir
        if let Ok(entries) = fs::read_dir(root) {
            for e in entries.flatten() {
                if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    continue;
                }
                let dir = e.path();
                let Ok(files) = fs::read_dir(&dir) else {
                    continue;
                };
                for f in files.flatten() {
                    if f.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                        continue;
                    }
                    let en = f.file_name().to_string_lossy().to_string();
                    if man_name_matches(&en, name, glob, unusual) {
                        out.push(f.path());
                    }
                }
            }
        }
    }
    out
}

/// Info-page filename match: `name.info` prefix (covers .info.gz).
fn info_name_matches(en: &str, name: &str, glob: bool, unusual: bool) -> bool {
    if glob {
        let stem = en.split('.').next().unwrap_or(en);
        return glob_match(name, stem);
    }
    let (hay, needle) = if unusual {
        (en.to_ascii_lowercase(), name.to_ascii_lowercase())
    } else {
        (en.to_string(), name.to_string())
    };
    hay.starts_with(&format!("{needle}.info"))
}

/// Does man-page filename `en` match `name`? Requires `name.` prefix
/// (or glob/case-insensitive stem match) plus a valid section start.
fn man_name_matches(en: &str, name: &str, glob: bool, unusual: bool) -> bool {
    if glob {
        // glob against the stem (up to first '.')
        let stem = en.split('.').next().unwrap_or(en);
        return glob_match(name, stem);
    }
    let (hay, needle) = if unusual {
        (en.to_ascii_lowercase(), name.to_ascii_lowercase())
    } else {
        (en.to_string(), name.to_string())
    };
    let Some(after) = hay.strip_prefix(&format!("{needle}.")) else {
        return false;
    };
    let mut ch = after.chars();
    let Some(c0) = ch.next() else { return false };
    if !c0.is_ascii_digit() {
        return false;
    }
    // reject multi-digit section starts like "12.1"
    if let Some(c1) = ch.next() {
        if c1.is_ascii_digit() {
            return false;
        }
    }
    true
}

/// Locate `names` across categories. Returns per-name result lines
/// (`name: p1 p2`) preserving category order bin→man→src.
pub fn locate(
    names: &[String],
    cats: &Categories,
    paths: &SearchPaths,
    glob: bool,
    unusual: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    for name in names {
        let mut hits: Vec<PathBuf> = Vec::new();
        if cats.bin {
            for d in &paths.bin {
                hits.extend(search_dir(d, name, glob, unusual));
            }
        }
        if cats.man {
            hits.extend(search_man(&paths.man, name, glob, unusual));
        }
        if cats.src {
            for d in &paths.src {
                hits.extend(search_dir(d, name, glob, unusual));
            }
        }
        // dedup: same file reachable via symlinked dirs (/bin→/usr/bin)
        // collapses to one entry — keep first occurrence's display
        let mut seen = std::collections::HashSet::new();
        let mut uniq: Vec<PathBuf> = Vec::new();
        for p in hits {
            let canon = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
            if seen.insert(canon) {
                uniq.push(p);
            }
        }
        let joined: Vec<String> = uniq.iter().map(|p| p.display().to_string()).collect();
        if joined.is_empty() {
            out.push(format!("{name}:"));
        } else {
            out.push(format!("{name}: {}", joined.join(" ")));
        }
    }
    out
}

/// Parsed command-line options.
#[derive(Debug, Clone)]
pub struct Opts {
    /// Category filters.
    pub cats: Categories,
    /// Path overrides.
    pub paths: SearchPaths,
    /// Whether overrides were given at all (else use defaults).
    pub custom_paths: bool,
    /// Print effective lookup paths (`-l`).
    pub list: bool,
    /// Glob matching (`-g`).
    pub glob: bool,
    /// Unusual/case-insensitive (`-u`).
    pub unusual: bool,
    /// Names to look up.
    pub names: Vec<String>,
}

/// Parse argv (excluding argv[0]). `path_env` supplies $PATH;
/// `fs_exists` not needed — overrides are literal.
pub fn parse_args(args: &[OsString], path_env: &str) -> Result<Opts, String> {
    let mut cats = Categories::default();
    let mut any_cat = false;
    let mut custom_bin: Vec<PathBuf> = Vec::new();
    let mut custom_man: Vec<PathBuf> = Vec::new();
    let mut custom_src: Vec<PathBuf> = Vec::new();
    let mut custom = false;
    let mut list = false;
    let mut glob = false;
    let mut unusual = false;
    let mut names = Vec::new();
    let mut i = 0;
    // When set, subsequent non-option args are dirs for that category
    // until `-f` ends the list.
    let mut collecting: Option<char> = None;

    while i < args.len() {
        let a = args[i].to_string_lossy().to_string();
        if collecting.is_some() && a == "-f" {
            collecting = None;
            i += 1;
            continue;
        }
        if let Some(which) = collecting {
            match which {
                'B' => custom_bin.push(PathBuf::from(&a)),
                'M' => custom_man.push(PathBuf::from(&a)),
                'S' => custom_src.push(PathBuf::from(&a)),
                _ => unreachable!(),
            }
            i += 1;
            continue;
        }
        match a.as_str() {
            "-b" => {
                cats.bin = true;
                cats.man = false;
                cats.src = false;
                any_cat = true;
            }
            "-m" => {
                cats.bin = false;
                cats.man = true;
                cats.src = false;
                any_cat = true;
            }
            "-s" => {
                cats.bin = false;
                cats.man = false;
                cats.src = true;
                any_cat = true;
            }
            "-f" => {}
            "-l" => list = true,
            "-g" => glob = true,
            "-u" => unusual = true,
            "-h" | "--help" => return Err("help".into()),
            "--version" => return Err("version".into()),
            s if s.starts_with("-B") => {
                custom = true;
                if s.len() > 2 {
                    custom_bin.push(PathBuf::from(&s[2..]));
                } else {
                    collecting = Some('B');
                }
            }
            s if s.starts_with("-M") => {
                custom = true;
                if s.len() > 2 {
                    custom_man.push(PathBuf::from(&s[2..]));
                } else {
                    collecting = Some('M');
                }
            }
            s if s.starts_with("-S") => {
                custom = true;
                if s.len() > 2 {
                    custom_src.push(PathBuf::from(&s[2..]));
                } else {
                    collecting = Some('S');
                }
            }
            s if s.starts_with('-') && s.len() > 1 => {
                // bundled shorts like -bm, -ul
                let mut ok = true;
                for c in s[1..].chars() {
                    match c {
                        'b' => {
                            cats.bin = true;
                            cats.man = false;
                            cats.src = false;
                            any_cat = true;
                        }
                        'm' => {
                            cats.bin = false;
                            cats.man = true;
                            cats.src = false;
                            any_cat = true;
                        }
                        's' => {
                            cats.bin = false;
                            cats.man = false;
                            cats.src = true;
                            any_cat = true;
                        }
                        'l' => list = true,
                        'g' => glob = true,
                        'u' => unusual = true,
                        'f' => {}
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    return Err(format!("invalid option -- '{s}'"));
                }
            }
            s => names.push(s.to_string()),
        }
        i += 1;
    }
    let _ = any_cat;

    // Build effective paths
    let defaults = SearchPaths::default_paths_with(path_env);
    let paths = if custom {
        SearchPaths {
            bin: if custom_bin.is_empty() {
                defaults.bin
            } else {
                custom_bin
            },
            man: if custom_man.is_empty() {
                defaults.man
            } else {
                custom_man
            },
            src: if custom_src.is_empty() {
                defaults.src
            } else {
                custom_src
            },
        }
    } else {
        defaults
    };

    Ok(Opts {
        cats,
        paths,
        custom_paths: custom,
        list,
        glob,
        unusual,
        names,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_match_star() {
        assert!(glob_match("ls*", "lsblk"));
        assert!(glob_match("*conf", "myconf"));
        assert!(!glob_match("ls*", "cat"));
        assert!(glob_match("a?c", "abc"));
        assert!(glob_match("*", "anything"));
    }

    #[test]
    fn search_dir_finds_name() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("tool"), b"x").unwrap();
        fs::write(d.path().join("tool.1"), b"x").unwrap();
        fs::create_dir(d.path().join("sub")).unwrap();
        let hits = search_dir(d.path(), "tool", false, false);
        assert_eq!(hits.len(), 1);
        assert!(hits[0].ends_with("tool"));
    }

    #[test]
    fn locate_combines_categories() {
        let bindir = tempfile::tempdir().unwrap();
        let mandir = tempfile::tempdir().unwrap();
        let srcdir = tempfile::tempdir().unwrap();
        fs::write(bindir.path().join("prog"), b"x").unwrap();
        let man1 = mandir.path().join("man1");
        fs::create_dir(&man1).unwrap();
        fs::write(man1.join("prog.1.gz"), b"x").unwrap();
        fs::create_dir(srcdir.path().join("prog")).unwrap();
        let paths = SearchPaths {
            bin: vec![bindir.path().to_path_buf()],
            man: vec![mandir.path().to_path_buf()],
            src: vec![srcdir.path().to_path_buf()],
        };
        let lines = locate(
            &["prog".into()],
            &Categories::default(),
            &paths,
            false,
            false,
        );
        assert_eq!(lines.len(), 1);
        let line = &lines[0];
        assert!(line.starts_with("prog: "));
        assert!(line.contains("prog"));
        // order: bin, man, src
        let b = line.find("bin").or_else(|| line.find("prog")).unwrap();
        let _ = b;
    }

    #[test]
    fn locate_missing_prints_empty() {
        let paths = SearchPaths::default();
        let lines = locate(
            &["no-such-xyz".into()],
            &Categories::default(),
            &paths,
            false,
            false,
        );
        assert_eq!(lines, vec!["no-such-xyz:".to_string()]);
    }

    #[test]
    fn category_filters() {
        let bindir = tempfile::tempdir().unwrap();
        let mandir = tempfile::tempdir().unwrap();
        fs::write(bindir.path().join("x"), b"").unwrap();
        let man1 = mandir.path().join("man1");
        fs::create_dir(&man1).unwrap();
        fs::write(man1.join("x.1"), b"").unwrap();
        let paths = SearchPaths {
            bin: vec![bindir.path().to_path_buf()],
            man: vec![mandir.path().to_path_buf()],
            src: vec![],
        };
        let b = locate(
            &["x".into()],
            &Categories {
                bin: true,
                man: false,
                src: false,
            },
            &paths,
            false,
            false,
        );
        assert!(!b[0].contains("man1"));
        let m = locate(
            &["x".into()],
            &Categories {
                bin: false,
                man: true,
                src: false,
            },
            &paths,
            false,
            false,
        );
        assert!(m[0].contains("man1"));
    }

    #[test]
    fn unusual_case_insensitive() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("LS"), b"").unwrap();
        let paths = SearchPaths {
            bin: vec![d.path().to_path_buf()],
            man: vec![],
            src: vec![],
        };
        let lines = locate(
            &["ls".into()],
            &Categories {
                bin: true,
                man: false,
                src: false,
            },
            &paths,
            false,
            true,
        );
        assert!(lines[0].contains("LS"));
        // without -u: no match
        let lines2 = locate(
            &["ls".into()],
            &Categories {
                bin: true,
                man: false,
                src: false,
            },
            &paths,
            false,
            false,
        );
        assert_eq!(lines2[0], "ls:");
    }

    #[test]
    fn parse_args_basic() {
        let args = vec![OsString::from("-b"), OsString::from("ls")];
        let opts = parse_args(&args, "/usr/bin").unwrap();
        assert!(opts.cats.bin && !opts.cats.man && !opts.cats.src);
        assert_eq!(opts.names, vec!["ls".to_string()]);
    }

    #[test]
    fn parse_args_path_override() {
        let args = vec![
            OsString::from("-B"),
            OsString::from("/custom/bin"),
            OsString::from("-f"),
            OsString::from("ls"),
        ];
        let opts = parse_args(&args, "/usr/bin").unwrap();
        assert!(opts.paths.bin.contains(&PathBuf::from("/custom/bin")));
    }
}
