//! SigmaOS-runtime — runtime service supervisor.
//!
//! Commands:
//!   add <name>          — register a service (state: idle)
//!   remove <name>       — unregister a service
//!   start <name>        — start a service
//!   stop <name>         — stop a running service
//!   restart <name>      — restart a service
//!   status [name]       — show one or all service states
//!   stats               — count services by state
//!
//! State: `--file PATH`, `$SIGMAOS_RUNTIME_FILE`, else
//! `$XDG_STATE_HOME/sigmaos/runtime.json`.

use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_runtime::{Agent, AgentError, ServiceState};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-runtime: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-runtime [--file PATH] <command>\n\
         \n\
         commands:\n\
         \x20 add <name>\n\
         \x20 remove <name>\n\
         \x20 start <name>\n\
         \x20 stop <name>\n\
         \x20 restart <name>\n\
         \x20 status [name]\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn state_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_RUNTIME_FILE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/runtime.json"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/runtime.json"))
        })
        .unwrap_or_else(|| PathBuf::from("runtime.json"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--file" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--file requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match state_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let Some((cmd, cmd_args)) = rest.split_first() else {
        usage();
    };
    let mut agent = match Agent::load_from(&path) {
        Ok(a) => a,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let mut dirty = false;

    let code = match cmd.as_str() {
        "add" => {
            let Some(name) = cmd_args.first() else {
                return fail("add requires a service name");
            };
            match agent.add(name) {
                Ok(()) => {
                    dirty = true;
                    println!("{name}: added (idle)");
                    ExitCode::SUCCESS
                }
                Err(AgentError::Duplicate(_)) => fail(format!("service already exists: {name}")),
                Err(e) => fail(e),
            }
        }
        "remove" => {
            let Some(name) = cmd_args.first() else {
                return fail("remove requires a service name");
            };
            match agent.remove(name) {
                Ok(()) => {
                    dirty = true;
                    println!("{name}: removed");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "start" | "stop" | "restart" => {
            let Some(name) = cmd_args.first() else {
                return fail(format!("{cmd} requires a service name"));
            };
            let r = match cmd.as_str() {
                "start" => agent.start(name),
                "stop" => agent.stop(name),
                _ => agent.restart(name),
            };
            match r {
                Ok(()) => {
                    dirty = true;
                    println!(
                        "{name}: {}",
                        agent.status(name).map_or("?", ServiceState::name)
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "status" => {
            if let Some(name) = cmd_args.first() {
                match agent.status(name) {
                    Some(s) => {
                        println!("{name}: {}", s.name());
                        ExitCode::SUCCESS
                    }
                    None => fail(format!("no such service: {name}")),
                }
            } else {
                for (n, s) in agent.services() {
                    println!("{n}\t{}", s.name());
                }
                ExitCode::SUCCESS
            }
        }
        "stats" => {
            let mut running = 0;
            let mut stopped = 0;
            let mut idle = 0;
            for (_, s) in agent.services() {
                match s {
                    ServiceState::Running => running += 1,
                    ServiceState::Stopped => stopped += 1,
                    ServiceState::Idle => idle += 1,
                }
            }
            println!("services: {}", agent.len());
            println!("running:  {running}");
            println!("stopped:  {stopped}");
            println!("idle:     {idle}");
            ExitCode::SUCCESS
        }
        _ => usage(),
    };

    if dirty {
        if let Err(e) = agent.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    code
}
