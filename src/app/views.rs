// SPDX-License-Identifier: MIT

//! Page layouts: welcome / add account, account pages, desktop lists, dependencies.

#[allow(clippy::wildcard_imports)] // see app/mod.rs
use super::*;

impl AppModel {
    pub(super) fn page_view(&self) -> Element<'_, Message> {
        if self.loading_saved {
            return centered(widget::text::body(fl!("loading-accounts")).into());
        }
        match self.selected_page() {
            Some(Page::Account(id)) => match self.account(&id) {
                Some(account) => self.account_view(account),
                None => self.add_view(),
            },
            Some(Page::Connections) => self.connections_view(),
            Some(Page::AddConnection) => self.connection_form_view(),
            _ => self.add_view(),
        }
    }

    pub(super) fn add_view(&self) -> Element<'_, Message> {
        let space = cosmic::theme::spacing();
        if let Some(Adding::SigningIn { .. }) = &self.adding {
            return waiting_view(Message::Account(AccountMessage::CancelSignIn(None)));
        }
        let mut col = widget::column::with_capacity(5)
            .push(widget::text::title1(if self.accounts.is_empty() {
                fl!("app-title")
            } else {
                fl!("add-account")
            }))
            .push(widget::text::body(fl!("unofficial-notice")).width(Length::Fixed(420.0)))
            .push(
                widget::button::suggested(fl!("sign-in"))
                    .on_press(Message::Account(AccountMessage::AddAccount)),
            )
            .spacing(space.space_m)
            .align_x(Alignment::Center);
        if let Some(Adding::Failed(e)) = &self.adding {
            col = col.push(widget::text::body(e.clone()).width(Length::Fixed(420.0)));
        }
        centered(col.into())
    }

    pub(super) fn account_view<'a>(&'a self, account: &'a Account) -> Element<'a, Message> {
        let space = cosmic::theme::spacing();
        // Without a live list, the offline one (if any) shows under the
        // account's state, with a line (`note`, given the time the list was
        // saved) saying it can't connect.
        let with_offline = |state: widget::Column<'a, Message, cosmic::Theme, cosmic::Renderer>,
                            note: fn(String) -> String| {
            match &account.cached {
                Some((saved, list)) => {
                    let state = state.push(
                        widget::text::body(note(clock_label(*saved))).width(Length::Fixed(420.0)),
                    );
                    self.resources_view(
                        account,
                        false,
                        list,
                        None,
                        Some(*saved),
                        Some(state.into()),
                    )
                }
                None => centered(state.into()),
            }
        };
        match &account.state {
            AccountState::Restoring => with_offline(
                widget::column::with_capacity(2)
                    .push(widget::text::title3(fl!("restoring")))
                    .push(widget::text::body(fl!("restoring-hint")))
                    .spacing(space.space_s)
                    .align_x(Alignment::Center),
                |when| fl!("offline-list-from", when = when),
            ),
            AccountState::NeedsSignIn { error } => {
                let mut col = widget::column::with_capacity(5)
                    .push(widget::text::title3(account.label()))
                    .push(
                        widget::text::body(error.clone().unwrap_or_else(|| fl!("sign-in-needed")))
                            .width(Length::Fixed(420.0)),
                    )
                    .push(
                        widget::button::suggested(fl!("sign-in")).on_press(Message::Account(
                            AccountMessage::SignInAccount(account.id.clone()),
                        )),
                    )
                    .spacing(space.space_m)
                    .align_x(Alignment::Center);
                if account.can_retry {
                    col = col.push(widget::button::standard(fl!("try-again")).on_press(
                        Message::Account(AccountMessage::RetryRestore(account.id.clone())),
                    ));
                }
                // Already signed out: this takes the account off the list
                // (Sign out, elsewhere, keeps it listed like this).
                col = col.push(
                    widget::button::text(fl!("remove-account"))
                        .on_press(Message::Account(AccountMessage::Remove(account.id.clone()))),
                );
                with_offline(col, |when| fl!("offline-list-sign-in", when = when))
            }
            AccountState::SigningIn { .. } => waiting_view(Message::Account(
                AccountMessage::CancelSignIn(Some(account.id.clone())),
            )),
            AccountState::Ready {
                loading,
                workspaces,
                error,
                ..
            } => match &account.cached {
                // No live list yet in this run: the offline one meanwhile.
                Some((saved, list)) if account.last_refreshed.is_none() => self.resources_view(
                    account,
                    *loading,
                    list,
                    error.as_deref(),
                    Some(*saved),
                    None,
                ),
                _ => {
                    self.resources_view(account, *loading, workspaces, error.as_deref(), None, None)
                }
            },
        }
    }
}

/// "Waiting for sign-in" with a Cancel button.
pub(super) fn waiting_view(cancel: Message) -> Element<'static, Message> {
    centered(
        widget::column::with_capacity(3)
            .push(widget::text::title3(fl!("signing-in")))
            .push(widget::text::body(fl!("signing-in-hint")))
            .push(widget::button::standard(fl!("cancel")).on_press(cancel))
            .spacing(cosmic::theme::spacing().space_s)
            .align_x(Alignment::Center)
            .into(),
    )
}

pub(super) fn centered(content: Element<'_, Message>) -> Element<'_, Message> {
    widget::container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center)
        .into()
}

/// The dependency list, as COSMIC Settings-style sections.
pub(super) fn dependencies_view(checks: Option<&[Check]>) -> Element<'_, Message> {
    let Some(checks) = checks else {
        return widget::text::body(fl!("deps-checking")).into();
    };
    let section = |required: bool| {
        let mut sec = widget::settings::section().title(if required {
            fl!("deps-required")
        } else {
            fl!("deps-optional")
        });
        for c in checks
            .iter()
            .filter(|c| c.dependency.required() == required)
        {
            let (name, hint) = dependency_text(c.dependency);
            let state = match &c.status {
                Status::Ok(v) if v.is_empty() => fl!("dep-ok"),
                Status::Ok(v) => fl!("dep-ok-version", version = v.clone()),
                Status::Missing => fl!("dep-missing"),
                Status::TooOld(v) => fl!(
                    "dep-too-old",
                    version = v.clone(),
                    min = format!(
                        "{}.{}.{}",
                        deps::MIN_FREERDP.0,
                        deps::MIN_FREERDP.1,
                        deps::MIN_FREERDP.2
                    )
                ),
                Status::Broken(why) => fl!("dep-broken", reason = why.clone()),
            };
            let description = if c.status.is_ok() {
                hint
            } else {
                format!("{state}. {hint}")
            };
            let icon = if c.status.is_ok() {
                "emblem-ok-symbolic"
            } else if required {
                "dialog-error-symbolic"
            } else {
                "dialog-warning-symbolic"
            };
            sec = sec.add(
                widget::settings::item::builder(name)
                    .description(description)
                    .control(
                        widget::row::with_capacity(2)
                            .push(widget::icon::from_name(icon).size(16))
                            .push(widget::text::body(if c.status.is_ok() {
                                state
                            } else {
                                String::new()
                            }))
                            .spacing(cosmic::theme::spacing().space_xxs)
                            .align_y(Alignment::Center),
                    ),
            );
        }
        sec
    };
    widget::settings::view_column(vec![section(true).into(), section(false).into()]).into()
}

/// Name and what to install, per dependency.
pub(super) fn dependency_text(d: Dependency) -> (String, String) {
    match d {
        Dependency::FreeRdp => (fl!("dep-freerdp"), fl!("dep-freerdp-hint")),
        Dependency::FreeRdpEntra => (fl!("dep-freerdp-entra"), fl!("dep-freerdp-entra-hint")),
        Dependency::SignInHelper => (fl!("dep-signin"), fl!("dep-signin-hint")),
        Dependency::SecretService => (fl!("dep-keyring"), fl!("dep-keyring-hint")),
        Dependency::RuntimeDir => (fl!("dep-runtime"), fl!("dep-runtime-hint")),
        Dependency::CosmicWindows => (fl!("dep-cosmic-windows"), fl!("dep-cosmic-windows-hint")),
    }
}

impl AppModel {
    /// One desktop: icon, title, kind and status, then favorite, settings
    /// and connect buttons.
    // One flat layout, top to bottom; reads best in one place.
    #[allow(clippy::too_many_lines)]
    pub(super) fn resource_row<'a>(
        &'a self,
        account: &str,
        r: &'a ResourceView,
        live: bool,
    ) -> Element<'a, Message> {
        let conn = self.desks.conn(&r.key);
        let kind = match r.kind {
            ResourceKind::Desktop => fl!("kind-desktop"),
            ResourceKind::RemoteApp => fl!("kind-remoteapp"),
            ResourceKind::Other => fl!("kind-other"),
        };
        let progress = conn.and_then(Connection::progress_label);
        let (status, control): (Option<String>, Element<'a, Message>) = match conn {
            // An offline entry never connects (spec §7, §137): no button,
            // so it doesn't look like a desktop that could.
            None if !live => (Some(fl!("status-offline")), widget::Space::new().into()),
            None => {
                let mut b = widget::button::suggested(fl!("connect"));
                if r.kind != ResourceKind::Other {
                    b = b.on_press(Message::Connection(ConnectionMessage::Connect(
                        r.key.clone(),
                    )));
                }
                (None, b.into())
            }
            // Not started yet: Cancel stops it.
            Some(Connection::Preparing | Connection::AwaitingUser) => (
                progress.clone(),
                widget::button::standard(fl!("cancel"))
                    .on_press(Message::Connection(ConnectionMessage::Disconnect(
                        r.key.clone(),
                    )))
                    .into(),
            ),
            Some(Connection::Connecting | Connection::Authenticating) => (
                progress.clone(),
                widget::button::standard(fl!("disconnect"))
                    .on_press(Message::Connection(ConnectionMessage::Disconnect(
                        r.key.clone(),
                    )))
                    .into(),
            ),
            Some(Connection::Disconnecting) => (
                progress.clone(),
                widget::button::standard(fl!("disconnect")).into(),
            ),
            Some(Connection::Connected) => (
                Some(
                    if self
                        .desks
                        .running(&r.key)
                        .is_some_and(|s| s.start.grabs_shortcuts)
                    {
                        fl!("status-connected-shortcuts")
                    } else {
                        fl!("status-connected")
                    },
                ),
                widget::row::with_capacity(2)
                    // Show finds the desktop's window by its title; an
                    // app's windows have the titles Windows gives them
                    // (ADR 0020).
                    .push_maybe((r.kind == ResourceKind::Desktop).then(|| {
                        widget::button::suggested(fl!("show-desktop")).on_press(
                            Message::Connection(ConnectionMessage::ShowSession(r.key.clone())),
                        )
                    }))
                    .push(widget::button::destructive(fl!("disconnect")).on_press(
                        Message::Connection(ConnectionMessage::Disconnect(r.key.clone())),
                    ))
                    .spacing(cosmic::theme::spacing().space_xs)
                    .into(),
            ),
            Some(Connection::Reconnecting { .. }) => (
                progress.clone(),
                widget::button::standard(fl!("stop"))
                    .on_press(Message::Connection(ConnectionMessage::Disconnect(
                        r.key.clone(),
                    )))
                    .into(),
            ),
            Some(Connection::Failed(e)) => (
                Some(e.clone()),
                widget::button::suggested(fl!("connect"))
                    .on_press(Message::Connection(ConnectionMessage::Connect(
                        r.key.clone(),
                    )))
                    .into(),
            ),
        };
        // The note only belongs to a session that is starting or running.
        let note = self
            .desks
            .get(&r.key)
            .and_then(|d| d.note.as_ref())
            .filter(|_| {
                matches!(
                    conn,
                    Some(
                        Connection::Connecting | Connection::Authenticating | Connection::Connected
                    )
                )
            });
        // A RemoteApp whose windows another app's connection now shows
        // (ADR 0020), while that connection lasts.
        let status = status.or_else(|| {
            let to = self.desks.get(&r.key)?.moved_to.as_deref()?;
            if self.desks.running(to).is_none() && self.desks.launching(to).is_none() {
                return None;
            }
            let title = self.account_of_resource(to)?.resource(to)?.title.clone();
            Some(fl!("status-moved", app = title))
        });
        let description = match (status, note) {
            (Some(s), Some(n)) => format!("{kind} · {s} · {n}"),
            (Some(s), None) => format!("{kind} · {s}"),
            _ => kind,
        };
        let favorite = self.config.favorites.contains(&r.key);
        // A filled star for a favorite, an outline one otherwise; one icon
        // for both states was unclear. Both come from COSMIC's icon theme
        // through its Pop fallback.
        let star = if favorite {
            "starred-symbolic"
        } else {
            "non-starred-symbolic"
        };
        let favorite = widget::button::icon(widget::icon::from_name(star))
            .selected(favorite)
            .tooltip(if favorite {
                fl!("favorite-remove")
            } else {
                fl!("favorite-add")
            })
            .on_press(Message::App(AppMessage::ToggleFavorite(r.key.clone())));
        let settings = widget::button::icon(widget::icon::from_name("preferences-system-symbolic"))
            .tooltip(fl!("desktop-settings"))
            .on_press(Message::Settings(SettingsMessage::OpenDesktopSettings(
                r.key.clone(),
            )));
        // The feed's icon, or a stock one until it has loaded (or without one).
        let icon = match r
            .icon
            .as_ref()
            .and_then(|u| self.icons.get(&(account.to_owned(), u.clone())))
        {
            Some(h) => widget::icon(h.clone()),
            None => widget::icon::from_name(match r.kind {
                ResourceKind::Desktop => "computer-symbolic",
                _ => "application-x-executable-symbolic",
            })
            .icon(),
        }
        .size(32);
        let mut controls = widget::row::with_capacity(3)
            .push(favorite)
            .spacing(cosmic::theme::spacing().space_xs)
            .align_y(Alignment::Center);
        // Desktop settings need the live desktop (`desktop_settings_view`).
        if live {
            controls = controls.push(settings);
        }
        widget::settings::item::builder(r.title.clone())
            .icon(icon)
            .description(description)
            .control(controls.push(control))
            .into()
    }

    /// An account's desktops: `header`, search, last update, favorites,
    /// then each workspace. `offline`: an offline list saved then, shown
    /// read-only.
    // One flat layout, top to bottom; reads best in one place.
    #[allow(clippy::too_many_lines)]
    fn resources_view<'a>(
        &'a self,
        account: &'a Account,
        loading: bool,
        workspaces: &'a [WorkspaceView],
        error: Option<&'a str>,
        offline: Option<SystemTime>,
        header: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let space = cosmic::theme::spacing();
        let live = offline.is_none();
        let has_header = header.is_some();
        let mut col = widget::column::with_capacity(workspaces.len() + 8).spacing(space.space_m);
        if let Some(header) = header {
            col = col.push(
                widget::container(header)
                    .width(Length::Fill)
                    .center_x(Length::Fill),
            );
        }
        let any = workspaces.iter().any(|w| !w.resources.is_empty());
        if any {
            col = col.push(
                widget::search_input(fl!("search-desktops"), &self.search)
                    .on_input(|text| Message::App(AppMessage::SearchInput(text)))
                    .on_clear(Message::App(AppMessage::SearchInput(String::new()))),
            );
        }
        if let Some(notice) = &account.notice {
            col =
                col.push(
                    widget::row::with_capacity(2)
                        .push(widget::text::body(notice.clone()).width(Length::Fill))
                        .push(widget::button::standard(fl!("try-again")).on_press(
                            Message::Account(AccountMessage::RetrySave(account.id.clone())),
                        ))
                        .spacing(cosmic::theme::spacing().space_xs)
                        .align_y(Alignment::Center),
                );
        }
        if loading {
            col = col.push(widget::text::body(fl!("loading-desktops")));
        }
        if let Some(error) = error {
            col = col.push(widget::text::body(error.to_owned()));
        }
        // With a header, the header says it (`account_view`).
        if let Some(saved) = offline.filter(|_| !has_header) {
            col = col.push(widget::text::body(fl!(
                "offline-list-from",
                when = clock_label(saved)
            )));
        } else if let Some(t) = account.last_refreshed.filter(|_| live) {
            let when = clock_label(t);
            col = col.push(widget::text::caption(if error.is_some() {
                fl!("showing-list-from", when = when)
            } else {
                fl!("updated-at", when = when)
            }));
        }
        if live
            && !loading
            && error.is_none()
            && workspaces
                .iter()
                .all(|w| w.resources.is_empty() && w.error.is_none())
        {
            col = col.push(widget::text::body(fl!("no-desktops")));
        }
        let query = self.search.trim().to_lowercase();
        let matches = |ws: &WorkspaceView, r: &ResourceView| search_matches(&query, ws, r);
        let favorites: Vec<&ResourceView> = workspaces
            .iter()
            .flat_map(|ws| ws.resources.iter().map(move |r| (ws, r)))
            .filter(|(ws, r)| self.config.favorites.contains(&r.key) && matches(ws, r))
            .map(|(_, r)| r)
            .collect();
        if !favorites.is_empty() {
            let mut section = widget::settings::section().title(fl!("favorites"));
            for r in favorites {
                section = section.add(self.resource_row(&account.id, r, live));
            }
            col = col.push(section);
        }
        let mut shown = 0;
        for ws in workspaces {
            let listed: Vec<&ResourceView> =
                ws.resources.iter().filter(|r| matches(ws, r)).collect();
            if listed.is_empty() && (ws.error.is_none() || !query.is_empty()) {
                continue;
            }
            shown += listed.len();
            let mut section = widget::settings::section().title(ws.name.clone());
            if let Some(e) = &ws.error {
                section = section.add(widget::text::body(fl!(
                    "workspace-failed",
                    detail = e.clone()
                )));
            }
            for r in listed {
                section = section.add(self.resource_row(&account.id, r, live));
            }
            col = col.push(section);
        }
        if any && !query.is_empty() && shown == 0 {
            col = col.push(widget::text::body(fl!(
                "no-search-results",
                query = self.search.trim()
            )));
        }
        widget::scrollable(
            widget::container(col.max_width(800))
                .width(Length::Fill)
                .align_x(Horizontal::Center)
                .padding(space.space_m),
        )
        .into()
    }
}

/// Whether a desktop matches the (lower-case, trimmed) search text: by its
/// title or its workspace's name, ignoring case. Empty matches all.
pub(super) fn search_matches(query: &str, ws: &WorkspaceView, r: &ResourceView) -> bool {
    query.is_empty()
        || r.title.to_lowercase().contains(query)
        || ws.name.to_lowercase().contains(query)
}

/// `t` in this computer's time zone (`TZ`, else `/etc/localtime`).
fn local(t: SystemTime) -> Option<jiff::ZonedDateTime> {
    let t = jiff::Timestamp::try_from(t).ok()?;
    Some(t.to_zoned_datetime(jiff::tz::TimeZone::system()))
}

/// "2026-10-18 14:05", local time.
pub(super) fn date_time_label(t: SystemTime) -> String {
    local(t).map_or_else(String::new, |t| t.strftime("%Y-%m-%d %H:%M").to_string())
}

/// "14:05" for today, "2026-10-17 14:05" for an earlier day, in local
/// time.
pub(super) fn clock_label(t: SystemTime) -> String {
    let Some(local_t) = local(t) else {
        return String::new();
    };
    let today = local(SystemTime::now()).is_some_and(|now| now.date() == local_t.date());
    if today {
        local_t.strftime("%H:%M").to_string()
    } else {
        date_time_label(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desktop(title: &str) -> ResourceView {
        ResourceView {
            key: title.into(),
            title: title.into(),
            kind: ResourceKind::Desktop,
            connection_file: None,
            icon: None,
        }
    }

    #[test]
    fn search_matches_title_or_workspace() {
        let ws = WorkspaceView {
            name: "Finance Pool".into(),
            error: None,
            resources: Vec::new(),
        };
        let r = desktop("Windows 11 Dev");
        assert!(search_matches("", &ws, &r));
        assert!(search_matches("dev", &ws, &r));
        assert!(search_matches("finance", &ws, &r));
        assert!(!search_matches("linux", &ws, &r));
        // Non-ASCII titles compare case-insensitively too.
        assert!(search_matches("æble", &ws, &desktop("ÆBLE desktop")));
    }

    #[test]
    fn offline_list_keeps_no_urls() {
        let mut r = desktop("Win 11");
        r.connection_file = Some(Url::parse("https://rdweb.wvd.microsoft.com/x.rdp").unwrap());
        r.icon = Some(Url::parse("https://rdweb.wvd.microsoft.com/x.png").unwrap());
        let list = vec![WorkspaceView {
            name: "Work".into(),
            error: None,
            resources: vec![r],
        }];
        let saved = to_cached(&list);
        let text = serde_json::to_string(&saved).unwrap();
        assert!(!text.contains("https"), "{text}");
        let (_, back) = from_cached(crate::cache::Cached {
            saved: SystemTime::now(),
            workspaces: saved,
        });
        let r = &back[0].resources[0];
        assert_eq!(
            (r.title.as_str(), r.kind),
            ("Win 11", ResourceKind::Desktop)
        );
        assert!(r.connection_file.is_none() && r.icon.is_none());
    }

    #[test]
    fn clock_label_shows_time_today_and_date_before() {
        let now = clock_label(SystemTime::now());
        assert_eq!(now.len(), 5, "{now}");
        assert_eq!(now.as_bytes()[2], b':');
        let old = clock_label(SystemTime::UNIX_EPOCH + Duration::from_hours(400 * 24));
        // "1971-02-05 hh:mm" in any time zone.
        assert_eq!(old.len(), 16, "{old}");
        assert!(old.starts_with("1971-02-0"), "{old}");
    }

    /// The local time agrees with coreutils' `date`, which reads the same
    /// time zone (`TZ`, else `/etc/localtime`). Try other zones with, for
    /// example, `TZ=Australia/Lord_Howe cargo test local_time`.
    #[test]
    fn local_time_agrees_with_date() {
        let Ok(probe) = std::process::Command::new("date")
            .arg("-d")
            .arg("@0")
            .output()
        else {
            eprintln!("no `date` command; skipped");
            return;
        };
        assert!(probe.status.success());
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        // The epoch, a leap day, both 2026 daylight-saving changes in
        // Europe and the US, the last second of a year, and now.
        let times = [
            0,
            951_825_599,
            1_774_745_999,
            1_774_746_000,
            1_792_889_999,
            1_792_890_000,
            1_772_953_200,
            1_793_512_800,
            1_798_761_599,
            now,
        ];
        for secs in times {
            let out = std::process::Command::new("date")
                .arg("-d")
                .arg(format!("@{secs}"))
                .arg("+%Y-%m-%d %H:%M")
                .output()
                .unwrap();
            let expected = String::from_utf8(out.stdout).unwrap();
            let t = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
            assert_eq!(date_time_label(t), expected.trim_end(), "at {secs}");
        }
    }
}
