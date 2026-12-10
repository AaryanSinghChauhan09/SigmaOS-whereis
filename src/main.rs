// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! whereis — locate binary, source, and manual files for a command.

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use sigmaos_whereis::{locate, parse_args};

const USAGE: &str = "Usage:\n whereis [options] [-BMS <dir>... -f] <name>\n\n\
Locate the binary, source, and manual-page files for a command.\n\n\
Options:\n -b         search only for binaries\n\
 -B <dirs>  define binaries lookup path\n\
 -m         search only for manuals and infos\n\
 -M <dirs>  define man and info lookup path\n\
 -s         search only for sources\n\
 -S <dirs>  define sources lookup path\n\
 -f         terminate <dirs> argument list\n\
 -u         search for unusual entries\n\
 -g         interpret name as glob (pathnames pattern)\n\
 -l         output effective lookup paths\n";

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let path_env = env::var("PATH").unwrap_or_default();
    let opts = match parse_args(&args, &path_env) {
        Ok(o) => o,
        Err(e) if e == "help" => {
            eprint!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(e) if e == "version" => {
            println!("whereis (SigmaOS) 4.10.0");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("whereis: {e}");
            eprint!("{USAGE}");
            return ExitCode::from(1);
        }
    };
    if opts.list {
        for l in opts.paths.list() {
            println!("{l}");
        }
        return ExitCode::SUCCESS;
    }
    if opts.names.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(1);
    }
    for line in locate(
        &opts.names,
        &opts.cats,
        &opts.paths,
        opts.glob,
        opts.unusual,
    ) {
        println!("{line}");
    }
    ExitCode::SUCCESS
}
