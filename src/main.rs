//! SigmaOS-system — system orchestration CLI.
//!
//!   state                      show orchestrator state
//!   run                        full lifecycle: init -> health -> shutdown
//!   service start|stop|status  service lifecycle (per-process)
//!   config show|save|validate [--file PATH]
//!   entropy [N]                print N bytes of OS entropy as hex

use sigmaos_system::service::Service;
use sigmaos_system::{Component, Config, SystemComponent};
use std::path::PathBuf;
use std::process::ExitCode;

fn default_config() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config")
        })
        .join("sigmaos/system.toml")
}

fn load_config(path: &PathBuf) -> Config {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|_| Config::from_file(path.to_str().unwrap_or("")).ok())
        .unwrap_or_default()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cfg_path = default_config();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--config" | "--file" if i + 1 < args.len() => {
                cfg_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            a => {
                rest.push(a.to_string());
                i += 1;
            }
        }
    }
    if rest.is_empty() {
        eprintln!("usage: sigmaos-system state|run|service|config|entropy ...");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    match rest[0].as_str() {
        "state" => {
            let c = SystemComponent::new(load_config(&cfg_path));
            println!(
                "state={:?} pid={}",
                c.orchestrator().state(),
                c.orchestrator().pid()
            );
            ExitCode::SUCCESS
        }
        "run" => {
            let mut c = SystemComponent::new(load_config(&cfg_path));
            if let Err(e) = c.initialize() {
                return fail(format!("init: {e}"));
            }
            println!("after init: state={:?}", c.orchestrator().state());
            match c.health_check() {
                Ok(()) => println!("health: ok"),
                Err(e) => println!("health: {e}"),
            }
            if let Err(e) = c.shutdown() {
                return fail(format!("shutdown: {e}"));
            }
            println!("after shutdown: state={:?}", c.orchestrator().state());
            ExitCode::SUCCESS
        }
        "service" => {
            let mut svc = Service::new(load_config(&cfg_path));
            match rest.get(1).map(String::as_str) {
                Some("start") => match svc.start() {
                    Ok(()) => {
                        println!("running");
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e.to_string()),
                },
                Some("stop") => match svc.stop() {
                    Ok(()) => {
                        println!("stopped");
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e.to_string()),
                },
                Some("status") => {
                    println!("status={:?} running={}", svc.status(), svc.is_running());
                    ExitCode::SUCCESS
                }
                _ => ExitCode::from(2),
            }
        }
        "config" => {
            let mut cfg = load_config(&cfg_path);
            match rest.get(1).map(String::as_str) {
                Some("save") => {
                    for f in &rest[2..] {
                        match f.as_str() {
                            "--no-enabled" => cfg.enabled = false,
                            _ => {}
                        }
                    }
                    if let Some(v) = rest
                        .iter()
                        .position(|a| a == "--log-level")
                        .and_then(|p| rest.get(p + 1))
                    {
                        cfg.log_level = v.clone();
                    }
                    if let Some(v) = rest
                        .iter()
                        .position(|a| a == "--max-processes")
                        .and_then(|p| rest.get(p + 1))
                        .and_then(|s| s.parse().ok())
                    {
                        cfg.max_processes = v;
                    }
                    if let Some(p) = cfg_path.parent() {
                        let _ = std::fs::create_dir_all(p);
                    }
                    match cfg.to_file(cfg_path.to_str().unwrap_or("")) {
                        Ok(()) => {
                            println!("saved {}", cfg_path.display());
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e.to_string()),
                    }
                }
                Some("validate") => match cfg.validate() {
                    Ok(()) => {
                        println!("config valid");
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e.to_string()),
                },
                _ => {
                    println!(
                        "enabled={} log_level={} max_processes={}",
                        cfg.enabled, cfg.log_level, cfg.max_processes
                    );
                    println!("config: {}", cfg_path.display());
                    ExitCode::SUCCESS
                }
            }
        }
        "entropy" => {
            let n: usize = rest
                .get(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(32)
                .min(4096);
            let mut buf = vec![0u8; n];
            sigmaos_runtime_support::crypto::entropy::get_entropy_bytes(&mut buf);
            for chunk in buf.chunks(16) {
                for b in chunk {
                    print!("{b:02x}");
                }
                println!();
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", rest[0]);
            ExitCode::from(2)
        }
    }
}
