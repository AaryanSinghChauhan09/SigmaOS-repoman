#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS unified `deb822` APT/PPA & Flatpak repository manager CLI (`sigmaos-repoman`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_repoman_lib::{
    apply_deb822_source, apply_flatpak_remote, Deb822Source, FlatpakRemote, RepomanError,
};

fn print_usage() {
    println!(
        "sigmaos-repoman — SigmaOS deb822 APT & Flatpak repository manager\n\
         \n\
         USAGE:\n\
         \tsigmaos-repoman [--json] [--dry-run|--apply] <COMMAND> [OPTIONS]\n\
         \n\
         COMMANDS:\n\
         \tadd-deb822 --id <name> --uri <https://...> --suite <trixie> --signed-by <gpg> [--dir <path>]\n\
         \tadd-flatpak --name <flathub> --url <https://...> [--dir <path>]\n\
         \t--help"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn run(args: &[String]) -> Result<String, RepomanError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut pos: Vec<String> = Vec::new();

    for a in args {
        match a.as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            _ => pos.push(a.clone()),
        }
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "add-deb822" => {
            let id = flag_value(rest, "--id")
                .ok_or_else(|| RepomanError::Validation("missing --id".into()))?;
            let uri = flag_value(rest, "--uri")
                .ok_or_else(|| RepomanError::Validation("missing --uri".into()))?;
            let suite = flag_value(rest, "--suite").unwrap_or_else(|| "trixie".into());
            let signed_by = flag_value(rest, "--signed-by")
                .unwrap_or_else(|| "/usr/share/keyrings/debian-archive-keyring.gpg".into());
            let dir = PathBuf::from(
                flag_value(rest, "--dir").unwrap_or_else(|| "/etc/apt/sources.list.d".into()),
            );
            let src = Deb822Source {
                id,
                uri,
                suites: vec![suite],
                components: vec!["main".into(), "non-free-firmware".into()],
                signed_by,
                enabled: true,
            };
            let (path, content) = apply_deb822_source(&dir, &src, dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"path\":\"{}\",\"dry_run\":{},\"content\":\"{}\"}}",
                    json_escape(&path),
                    dry_run,
                    json_escape(&content)
                ))
            } else {
                Ok(format!("{path} (dry_run={dry_run}):\n{content}"))
            }
        }
        "add-flatpak" => {
            let name = flag_value(rest, "--name")
                .ok_or_else(|| RepomanError::Validation("missing --name".into()))?;
            let url = flag_value(rest, "--url")
                .ok_or_else(|| RepomanError::Validation("missing --url".into()))?;
            let dir = PathBuf::from(
                flag_value(rest, "--dir").unwrap_or_else(|| "/etc/flatpak/remotes.d".into()),
            );
            let remote = FlatpakRemote {
                name,
                url,
                enabled: true,
            };
            let (path, content) = apply_flatpak_remote(&dir, &remote, dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"path\":\"{}\",\"dry_run\":{},\"content\":\"{}\"}}",
                    json_escape(&path),
                    dry_run,
                    json_escape(&content)
                ))
            } else {
                Ok(format!("{path} (dry_run={dry_run}):\n{content}"))
            }
        }
        other => Err(RepomanError::Validation(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
