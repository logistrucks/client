//! Logistrucks installer.
//!
//! The graphical window (egui, ADR 0001) arrives with increment 1. For now the
//! binary prints where the plugin would be installed for a given game folder,
//! which already exercises the per-platform layout.

mod targets;

use std::path::Path;
use std::process::ExitCode;

use targets::{Game, Host, plugin_targets};

fn main() -> ExitCode {
    let Some(game_root) = std::env::args_os().nth(1) else {
        println!(
            "Logistrucks installer {}\n\nUsage: logistrucks-installer <game folder>",
            env!("CARGO_PKG_VERSION")
        );
        return ExitCode::from(2);
    };

    for target in plugin_targets(Path::new(&game_root), Host::current(), Game::Ets2) {
        println!("{}", target.display());
    }
    ExitCode::SUCCESS
}
