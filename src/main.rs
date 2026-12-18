// SPDX-License-Identifier: MIT

mod accounts;
mod app;
mod auth;
mod autostart;
mod awake;
mod cache;
mod config;
mod connections;
mod deps;
mod display;
mod files;
mod i18n;
#[cfg(test)]
mod lock_pin;
mod log;
mod secrets;
mod service;
mod sessions;
mod settings;
mod shared_folder;
mod single;
#[cfg(test)]
mod test_util;
mod tray;
mod workspace;

fn main() -> cosmic::iced::Result {
    // `--check`: the startup dependency check, printed, for packages'
    // smoke tests and for reports; no window.
    if std::env::args().skip(1).any(|a| a == deps::CHECK_ARG) {
        let checks = deps::check_all();
        print!("{}", deps::report(&checks));
        std::process::exit(i32::from(!deps::required_ok(&checks)));
    }

    // Get the system's preferred languages.
    let requested_languages = i18n_embed::DesktopLanguageRequester::requested_languages();

    // Enable localizations to be applied.
    i18n::init(&requested_languages);

    // The two settings that decide whether the window opens; the app reads
    // the rest itself (`app/mod.rs` `init`).
    let saved = {
        use cosmic::cosmic_config::CosmicConfigEntry as _;
        cosmic::cosmic_config::Config::new(app::APP_ID, config::Config::VERSION)
            .ok()
            .map(|handler| match config::Config::get_entry(&handler) {
                Ok(c) | Err((_, c)) => c,
            })
            .unwrap_or_default()
    };

    // Settings for configuring the application window and iced runtime.
    // Closing the window doesn't end the app by itself: with desktops open
    // it asks first, then ends their FreeRDP processes (app/quit.rs).
    let settings = cosmic::app::Settings::default()
        .size_limits(
            cosmic::iced::Limits::NONE
                .min_width(360.0)
                .min_height(180.0),
        )
        .exit_on_close(false)
        // Started at login, or "Start in the tray" (`autostart.rs`): no
        // window until the app knows there is a tray to come back from
        // (`app/background.rs`).
        .no_main_window(autostart::starts_hidden(
            std::env::args()
                .skip(1)
                .any(|a| a == autostart::BACKGROUND_ARG),
            saved.background,
            saved.start_in_tray,
        ));

    // One Deskfeed per user: a second start asks the running one to show
    // its window (also when it runs in the background, ADR 0017) and ends.
    if let single::Start::HandedOver = single::start(app::APP_ID) {
        return Ok(());
    }
    cosmic::app::run::<app::AppModel>(settings, ())
}
