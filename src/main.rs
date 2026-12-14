// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use gc_compress::{identify_prefix, FORMATS, PREFIX_LIMIT};
use std::io::{self, Read};
use std::process::ExitCode;
fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let command = args.next();
    if args.next().is_some() {
        eprintln!("Unexpected arguments. Use --help.");
        return ExitCode::from(2);
    }
    match command.as_deref().and_then(|s| s.to_str()) {
        Some("probe") => {
            let mut prefix = Vec::with_capacity(PREFIX_LIMIT);
            if io::stdin()
                .lock()
                .take(PREFIX_LIMIT as u64)
                .read_to_end(&mut prefix)
                .is_err()
            {
                eprintln!("Could not read input");
                return ExitCode::from(1);
            }
            if let Some(name) = identify_prefix(&prefix) {
                println!("candidate={name} validated=false");
                ExitCode::SUCCESS
            } else {
                println!("candidate=unknown validated=false");
                ExitCode::from(3)
            }
        }
        Some("list-ustar") => match gc_compress::ustar::inventory(io::stdin().lock()) {
            Ok(entries) => {
                println!(
                    "entries={} scope=ustar-inventory content_verified=false",
                    entries.len()
                );
                for e in entries {
                    let kind = if e.directory { "directory" } else { "file" };
                    println!("{kind} size={} name={:?}", e.size, e.name);
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("USTAR inventory refused: {e:?}");
                ExitCode::from(4)
            }
        },
        Some("list-zip") => match gc_compress::zip_inventory::inventory(io::stdin().lock()) {
            Ok(entries) => {
                println!(
                    "entries={} scope=zip-inventory content_verified=false",
                    entries.len()
                );
                for e in entries {
                    let kind = if e.directory { "directory" } else { "file" };
                    println!(
                        "{kind} size={} packed={} method={} name={:?}",
                        e.size, e.packed_size, e.method, e.name
                    );
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ZIP inventory refused: {e:?}");
                ExitCode::from(4)
            }
        },
        Some("capabilities") => {
            for name in FORMATS {
                let list = if *name == "tar-ustar" {
                    "restricted-ustar"
                } else if *name == "zip" {
                    "restricted-zip"
                } else {
                    "false"
                };
                println!("{name} list={list} probe=signature-only extract=false create=false");
            }
            ExitCode::SUCCESS
        }
        Some("--version") => {
            println!("gc-compress {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--help") => {
            println!("gc-compress probe < selected-file\ngc-compress list-ustar < selected-file\ngc-compress list-zip < selected-file\ngc-compress capabilities\ngc-compress --version\nAdvisory only; no extraction or creation.");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Unsupported operation. Use --help.");
            ExitCode::from(2)
        }
    }
}
