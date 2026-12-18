// SPDX-License-Identifier: MIT

//! "Start when you log in" (App settings → Background, ADR 0017): an XDG
//! autostart entry, `~/.config/autostart/<app ID>.desktop`. Its `Exec`
//! line says how Deskfeed starts at login: with `--open-window` the window
//! opens; with `--background` ("Minimized") only the tray icon shows when
//! background operation is on, and otherwise the window opens minimized.
//! Entries written before the choice existed have `--background`, so they
//! read as "Minimized", which is what they did.
//!
//! The file itself is the setting, so removing it by hand turns it off.

use std::io::Write;
use std::path::PathBuf;

/// The argument of a "Minimized" login start (the entry's only argument
/// before 2026-12-18).
pub const BACKGROUND_ARG: &str = "--background";
/// The argument of an "Open the window" login start.
pub const OPEN_WINDOW_ARG: &str = "--open-window";

/// "Start when you log in", as chosen in App settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoginStart {
    #[default]
    Off,
    /// The window opens.
    OpenWindow,
    /// Only the tray icon with background operation on; otherwise the
    /// window opens minimized.
    Minimized,
}

impl LoginStart {
    /// In the order the settings page lists them.
    pub const ALL: [Self; 3] = [Self::Off, Self::OpenWindow, Self::Minimized];
}

/// What this start was asked for, from its arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartArg {
    /// Started by hand (launcher, terminal, D-Bus activation).
    Plain,
    /// `--background`: a "Minimized" login start.
    Minimized,
    /// `--open-window`: an "Open the window" login start.
    OpenWindow,
}

impl StartArg {
    /// The last of the two arguments given wins; others are ignored.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Self {
        args.into_iter()
            .fold(Self::Plain, |found, a| match a.as_str() {
                BACKGROUND_ARG => Self::Minimized,
                OPEN_WINDOW_ARG => Self::OpenWindow,
                _ => found,
            })
    }
}

/// Whether this start opens no window at first: a "Minimized" login start,
/// or "Start in the tray" with background operation on for a start by hand.
/// "Open the window" at login always opens it. The app still opens the
/// window when background operation is off, no tray answers, or a
/// dependency is missing (`app/mod.rs` `init`, `app/background.rs`
/// `tray_event`), minimized after a "Minimized" login start.
pub fn starts_hidden(arg: StartArg, background: bool, start_in_tray: bool) -> bool {
    match arg {
        StartArg::Minimized => true,
        StartArg::OpenWindow => false,
        StartArg::Plain => background && start_in_tray,
    }
}

fn path() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(
        config
            .join("autostart")
            .join(format!("{}.desktop", crate::app::APP_ID)),
    )
}

fn entry(arg: &str) -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Deskfeed\n\
         Comment=Start Deskfeed when you log in\n\
         Exec=cosmic-ext-deskfeed {arg}\n\
         Icon={}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n",
        crate::app::APP_ID
    )
}

/// The choice an entry's text stands for: "Open the window" only with
/// `--open-window` on its `Exec` line, otherwise "Minimized" (also a
/// hand-edited entry; it is written again when the choice changes).
fn choice_of(text: &str) -> LoginStart {
    let open = text
        .lines()
        .filter_map(|l| l.strip_prefix("Exec="))
        .any(|exec| exec.split_whitespace().any(|w| w == OPEN_WINDOW_ARG));
    if open {
        LoginStart::OpenWindow
    } else {
        LoginStart::Minimized
    }
}

/// How Deskfeed starts at login now (its entry, if any).
pub fn login_start() -> LoginStart {
    match path().map(std::fs::read_to_string) {
        Some(Ok(text)) => choice_of(&text),
        _ => LoginStart::Off,
    }
}

/// Writes or removes the entry.
pub fn set(choice: LoginStart) -> std::io::Result<()> {
    let path = path().ok_or_else(|| std::io::Error::other("no home folder"))?;
    let arg = match choice {
        LoginStart::Off => {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            };
        }
        LoginStart::OpenWindow => OPEN_WINDOW_ARG,
        LoginStart::Minimized => BACKGROUND_ARG,
    };
    let dir = path.parent().expect("has a parent");
    std::fs::create_dir_all(dir)?;
    // Written whole, then renamed into place.
    let tmp = dir.join(format!(".{}.desktop.tmp", crate::app::APP_ID));
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(entry(arg).as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&tmp, &path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> StartArg {
        StartArg::from_args(a.iter().map(|s| (*s).to_owned()))
    }

    #[test]
    fn reads_the_start_arguments() {
        assert_eq!(args(&[]), StartArg::Plain);
        assert_eq!(args(&["--background"]), StartArg::Minimized);
        assert_eq!(args(&["--open-window"]), StartArg::OpenWindow);
        assert_eq!(args(&["--other"]), StartArg::Plain);
        assert_eq!(
            args(&["--background", "--open-window"]),
            StartArg::OpenWindow
        );
    }

    #[test]
    fn hidden_as_chosen() {
        // By hand: the window, unless "Start in the tray" with background
        // operation.
        assert!(!starts_hidden(StartArg::Plain, false, false));
        assert!(!starts_hidden(StartArg::Plain, true, false));
        assert!(starts_hidden(StartArg::Plain, true, true));
        assert!(!starts_hidden(StartArg::Plain, false, true));
        // At login, "Minimized": hidden; the app opens the window itself,
        // minimized, without background operation or a tray.
        assert!(starts_hidden(StartArg::Minimized, false, false));
        assert!(starts_hidden(StartArg::Minimized, true, true));
        // At login, "Open the window": also with "Start in the tray".
        assert!(!starts_hidden(StartArg::OpenWindow, true, true));
        assert!(!starts_hidden(StartArg::OpenWindow, false, false));
    }

    #[test]
    fn each_choice_reads_back_from_its_entry() {
        for (choice, arg) in [
            (LoginStart::OpenWindow, OPEN_WINDOW_ARG),
            (LoginStart::Minimized, BACKGROUND_ARG),
        ] {
            let e = entry(arg);
            assert!(e.starts_with("[Desktop Entry]\n"));
            assert!(e.contains(&format!("\nExec=cosmic-ext-deskfeed {arg}\n")));
            assert!(e.contains("\nType=Application\n"));
            assert_eq!(choice_of(&e), choice);
        }
    }

    #[test]
    fn older_and_hand_edited_entries() {
        // Written before the choice existed: what it did is "Minimized".
        let old = "[Desktop Entry]\nType=Application\nExec=cosmic-ext-deskfeed --background\n";
        assert_eq!(choice_of(old), LoginStart::Minimized);
        // Without an argument, or the word elsewhere than in Exec.
        assert_eq!(
            choice_of("[Desktop Entry]\nExec=cosmic-ext-deskfeed\n"),
            LoginStart::Minimized
        );
        assert_eq!(
            choice_of("[Desktop Entry]\nComment=--open-window\nExec=cosmic-ext-deskfeed\n"),
            LoginStart::Minimized
        );
    }
}
