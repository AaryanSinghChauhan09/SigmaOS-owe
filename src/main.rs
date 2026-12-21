#![forbid(unsafe_code)]
//! sigmaos-owe — launcher shim for the owe animated-wallpaper tool.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const CANDIDATES: &[&str] = &["owe"];

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn pick() -> Option<PathBuf> {
    CANDIDATES.iter().find_map(|c| which(c))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-owe <command> [args]");
    eprintln!("commands:");
    eprintln!("  list      candidate applications and install status");
    eprintln!("  launch    launch first available app (args after -- pass through)");
    eprintln!("  status    detection status");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    match args[0].as_str() {
        "list" => {
            for c in CANDIDATES {
                match which(c) {
                    Some(p) => println!("  = {c} ({})", p.display()),
                    None => println!("  - {c}"),
                }
            }
        }
        "status" => match pick() {
            Some(p) => println!("sigmaos-owe: ready — {}", p.display()),
            None => {
                eprintln!(
                    "sigmaos-owe: no backing application found; install one of: {}",
                    CANDIDATES.join(", ")
                );
                exit(1);
            }
        },
        "launch" => {
            let rest: Vec<String> = args
                .iter()
                .skip_while(|a| a.as_str() != "--")
                .skip(1)
                .cloned()
                .collect();
            match pick() {
                Some(p) => match Command::new(&p).args(&rest).status() {
                    Ok(s) => exit(s.code().unwrap_or(1)),
                    Err(e) => {
                        eprintln!("sigmaos-owe: failed to launch {}: {e}", p.display());
                        exit(1);
                    }
                },
                None => {
                    eprintln!("sigmaos-owe: no backing application found");
                    exit(1);
                }
            }
        }
        other => {
            eprintln!("sigmaos-owe: unknown command: {other}");
            usage();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_finds_system_binary() {
        // Arrange / Act
        let found = which("sh");
        // Assert
        assert!(found.is_some());
    }

    #[test]
    fn which_returns_none_for_missing_binary() {
        // Arrange / Act
        let found = which("definitely-not-a-real-binary-xyz");
        // Assert
        assert!(found.is_none());
    }

    #[test]
    fn candidates_list_is_nonempty() {
        // Arrange / Act / Assert
        assert!(!CANDIDATES.is_empty());
        assert!(CANDIDATES.iter().all(|c| !c.is_empty()));
    }
}
