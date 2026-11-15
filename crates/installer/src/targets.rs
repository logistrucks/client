//! Where each build of the game looks for telemetry plugins.

use std::path::{Path, PathBuf};

/// Operating system the installer runs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Host {
    Windows,
    Linux,
    MacOs,
}

impl Host {
    /// Host the installer was compiled for.
    pub(crate) const fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Linux
        }
    }
}

/// Supported games (ADR 0001: ETS2 first, ATS ready).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Game {
    Ets2,
    #[allow(dead_code, reason = "ATS support is planned, not shipped")]
    Ats,
}

impl Game {
    /// Name of the macOS application bundle inside the game folder.
    const fn macos_bundle(self) -> &'static str {
        match self {
            Self::Ets2 => "Euro Truck Simulator 2.app",
            Self::Ats => "American Truck Simulator.app",
        }
    }
}

/// Every plugin file to drop for `host`, as full paths under `game_root`.
///
/// On Linux both files are installed: Steam may run the native build or the
/// Windows build through Proton (Steam Deck included), and each loads only the
/// library meant for it.
pub(crate) fn plugin_targets(game_root: &Path, host: Host, game: Game) -> Vec<PathBuf> {
    let windows = game_root.join("bin/win_x64/plugins/logistrucks.dll");
    match host {
        Host::Windows => vec![windows],
        Host::Linux => vec![
            windows,
            game_root.join("bin/linux_x64/plugins/liblogistrucks.so"),
        ],
        Host::MacOs => vec![
            game_root
                .join(game.macos_bundle())
                .join("Contents/MacOS/plugins/liblogistrucks.dylib"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "/games/Euro Truck Simulator 2";

    #[test]
    fn windows_gets_the_dll_only() {
        assert_eq!(
            plugin_targets(Path::new(ROOT), Host::Windows, Game::Ets2),
            [PathBuf::from(ROOT).join("bin/win_x64/plugins/logistrucks.dll")]
        );
    }

    #[test]
    fn linux_gets_both_libraries_for_native_and_proton() {
        let targets = plugin_targets(Path::new(ROOT), Host::Linux, Game::Ets2);
        assert_eq!(targets.len(), 2);
        assert!(targets[0].ends_with("bin/win_x64/plugins/logistrucks.dll"));
        assert!(targets[1].ends_with("bin/linux_x64/plugins/liblogistrucks.so"));
    }

    #[test]
    fn macos_installs_inside_the_app_bundle() {
        assert_eq!(
            plugin_targets(Path::new(ROOT), Host::MacOs, Game::Ats),
            [PathBuf::from(ROOT)
                .join("American Truck Simulator.app/Contents/MacOS/plugins/liblogistrucks.dylib")]
        );
    }
}
