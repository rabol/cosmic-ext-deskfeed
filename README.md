<p align="center">
  <img src="resources/icons/hicolor/256x256/apps/icon.png" width="128" height="128" alt="Deskfeed icon">
</p>

# Deskfeed

Your work desktops on the COSMIC™ desktop. A native COSMIC app that **works with Azure Virtual Desktop and Windows 365**: sign in with your work or school account, see the desktops your organization assigned to you, and connect to them.

> **Unofficial community project.** Not affiliated with or endorsed by Microsoft or System76. For compatibility it signs in with Microsoft's public Remote Desktop client identity, the same one FreeRDP uses. It is not a Microsoft product.

**Status: early development (0.1).** It works day to day on the author's setup (Arch Linux, COSMIC, one Azure Virtual Desktop tenant). Other tenants and distributions are untested. Expect rough edges and read [Known limitations](#known-limitations).

## Features

- **Several accounts side by side**, each in the sidebar, each with its own sign-in.
- **Stays signed in** between starts: the sign-in is kept in your desktop keyring (Secret Service), never in files. Your organization's sign-in rules still apply.
- **All your desktops** from every workspace your accounts can use.
- **Connect with Entra sign-in** (no Windows password) by default; host pools that need a Windows password get a native dialog that allows pasting.
- **Windows machines by host name too:** **Add connection** saves a plain RDP connection (server, user name, optional domain and remembered password) next to your accounts. It connects directly with NLA, asks before trusting the machine's certificate, and shows up in the tray like a desktop.
- **Settings for the app, overridden per account and again per desktop:** full screen, window size, monitors, display scaling, opening on a new COSMIC workspace, sound, microphone, camera, clipboard, a shared folder, keyboard shortcuts, reconnecting, and more. Every one is explained in the [user guide](./docs/user-guide.md#settings).
- **Runs in the background** with a tray icon if you like, and can start when you log in.
- **Built for COSMIC:** libcosmic UI that follows the COSMIC design, the remote desktop groups under the app in the dock, light and dark themes.
- **Checks its dependencies** at startup and tells you what to install.

## Requirements

Native packages only; there is no Flatpak ([ADR 0010](./docs/adr/0010-native-only-and-dependency-check.md)). The app checks these at startup and under **View → Dependencies**.

| Dependency | Minimum | Needed for | Arch Linux | Fedora | Debian |
|---|---|---|---|---|---|
| COSMIC desktop (cosmic-comp with window management v4) | Epoch 1 | The app itself; "Open on a new workspace" | `cosmic-session` | COSMIC | COSMIC |
| FreeRDP with the X11 client (`xfreerdp3` or `xfreerdp`), built with `WITH_AAD=ON` | 3.32.2 | Connecting to desktops, Entra sign-in to desktops (runs on COSMIC's XWayland) | `freerdp` | `freerdp` | `freerdp-x11` |
| WebKitGTK 6 and GTK 4 | WebKitGTK 2.42, GTK 4.10 | The Microsoft sign-in window. Keep WebKitGTK current: it shows Microsoft's pages | `webkitgtk-6.0`, `gtk4` | `webkitgtk6.0`, `gtk4` | `libwebkitgtk-6.0-4`, `libgtk-4-1` |
| A Secret Service (oo7, GNOME Keyring, …) | — | Staying signed in (optional) | `oo7` or `gnome-keyring` | `gnome-keyring` | `gnome-keyring` |

FreeRDP 3.32.2 or newer is in Fedora 43 and newer, Debian testing and unstable, openSUSE Tumbleweed and Arch Linux. Ubuntu (so Pop!_OS) and Debian 13 don't have it yet ([ADR 0030](./docs/adr/0030-release-packages.md)). `cosmic-ext-deskfeed --check` prints what it finds.

To build: Rust 1.93 or newer (the minimum libcosmic declares; developed and tested with Rust 1.100) and [`just`](https://github.com/casey/just). Building the sign-in helper needs the GTK 4 and WebKitGTK 6 development files (on Arch Linux they come with the packages above).

See [Dependencies](#dependencies) for every library the app is built from.

## Installation

### From a release

Each [release](https://github.com/rabol/cosmic-ext-deskfeed/releases) has packages that pull in their dependencies:

- **Fedora 43 and newer:** `sudo dnf install ./cosmic-ext-deskfeed-<version>-1.fc43.x86_64.rpm`
- **Debian testing or unstable:** `sudo apt install ./cosmic-ext-deskfeed_<version>-1_amd64.deb`
- **Arch Linux:** `sudo pacman -U cosmic-ext-deskfeed-<version>-1-x86_64.pkg.tar.zst`

`SHA256SUMS` in the release lists their checksums (`sha256sum -c SHA256SUMS --ignore-missing`). These packages don't update themselves: install the next release's package the same way.

### From source

```sh
git clone https://github.com/rabol/cosmic-ext-deskfeed.git
cd cosmic-ext-deskfeed
just build-release     # as your user
sudo just install      # copies the built files to /usr
```

This installs the app (`/usr/bin/cosmic-ext-deskfeed`), its sign-in helper (`/usr/libexec/cosmic-ext-deskfeed/`), the desktop entry, the icons and the AppStream metadata. Start **Deskfeed** from the COSMIC launcher.

`sudo just uninstall` removes them again. Your accounts and settings stay in your home folder.

## Using it

1. **Sign in.** Start the app and select **Sign in**. Microsoft's sign-in page opens in a small window; sign in as you normally do (password, Authenticator, your company's sign-in page).
2. **Connect.** Your workspaces and desktops appear. Select **Connect**. Microsoft may show *"Are you trying to sign in to Azure Virtual Desktop Client?"* or ask for your password again, depending on your organization's rules; then the desktop opens.
3. **More accounts:** **Add account** in the sidebar (or **Account → Add account**).
4. **Settings:** **View → Settings** is for Deskfeed itself (background, appearance, log). **Account → Global settings** sets the defaults for every account; the gear in the header bar overrides them for the selected account; the gear on a desktop row overrides them for that desktop.
5. **A Windows machine by host name:** **Add connection** in the sidebar. Enter the server (`pc01`, `pc01.example.lan:3390` or an IP address) and your Windows user name, optionally a domain and the password, and save. It's listed under **Connections**; its gear edits it, and its settings follow the global settings.
6. **Sign out:** **Account → Sign out**, or **Sign out** in the account settings. This removes the account's saved sign-in and cookies from this computer.

If something doesn't work, **View → Dependencies** shows what's missing, and **View → Open log folder** opens the log.

The [user guide](./docs/user-guide.md) covers every feature and setting in detail.

## Known limitations

- **One Microsoft confirmation page per connection.** FreeRDP fetches the token for the remote Windows machine itself, through a sign-in page; it offers no way for the app to supply that token ([details](./docs/compatibility.md)). The official Windows and macOS clients don't show this page.
- **Your organization's sign-in frequency applies.** If it requires a fresh sign-in after a set time (for example *"Every time"*, which allows reuse for five minutes), the app asks you to sign in again; it doesn't work around such policies.
- **Unknown certificates** are rare: Azure Virtual Desktop vouches for its session hosts. When a certificate can't be verified, Deskfeed shows it and asks whether to trust it for that desktop. If it later changes to one the system doesn't trust either, Deskfeed blocks it ([ADR 0016](./docs/adr/0016-session-host-certificates.md)).
- **RemoteApps are a preview.** They connect and open as ordinary windows, but have only been tested against a Windows host, not yet a RemoteApp from Azure Virtual Desktop. Each app gets its own connection: opening a second app from the same host pool takes over the first one's session, and that connection then shows both apps' windows ([ADR 0020](./docs/adr/0020-remoteapps.md)).
- **Proxies:** the app takes the proxy from the usual environment variables (`all_proxy`, `https_proxy`, `http_proxy`, `no_proxy`, upper or lower case) and gives FreeRDP the same one. FreeRDP supports only `http://` and `socks5://` proxies; with another kind the app says so instead of connecting without it. Desktop-environment proxy settings that aren't exported as variables are not used.
- **Azure public cloud only**; no sovereign clouds.
- **Plain RDP connections are direct only, with NLA:** no RD Gateway, no importing `.rdp` files, and no Windows machines that don't support Network Level Authentication. Windows usually makes its own certificate, so the first connection asks you to approve it ([ADR 0029](./docs/adr/0029-plain-rdp-connections.md)).
- **No Flatpak**, by design.

## Privacy and security

- Refresh tokens are stored only in your desktop keyring; access tokens stay in memory. A Windows password is stored only if you tick "Remember this password", and then only in the keyring, for that account and desktop; signing out removes it.
- Passwords and tokens reach FreeRDP through a private pipe, never through the command line or environment.
- Your account's tokens are only sent to the Microsoft addresses the app was built for (`login.microsoftonline.com`, `*.wvd.microsoft.com`), always over HTTPS.
- The Microsoft sign-in window is a separate, locked-down program: HTTPS only, no pop-ups or downloads, and it only hands back the sign-in result.
- The log (`~/.local/state/cosmic-ext-deskfeed/app.log`, readable only by you, at most about 2 MiB) contains no passwords or tokens; IDs, user names, IP addresses and your organization's host names are replaced by placeholders before anything is written, including in FreeRDP's error lines. Check it before sharing it anyway.
- No telemetry.

Design details: [specs.md](./specs.md) and the [architecture decision records](./docs/adr/README.md).

## Development

```sh
just build-debug      # build app and sign-in helper
just test             # run the tests
just check            # the strict lint check, as CI runs it
just ci               # everything CI checks, in its order
just run              # run a release build
```

| Path | Contents |
|---|---|
| `src/app/` | The COSMIC user interface and app logic (`decide.rs` holds the tested logon decisions) |
| `src/auth/` | Sign-in attempts, tokens, ID token checks |
| `src/service/` | HTTP client, allowed endpoints, feed discovery and parsing |
| `src/sessions/` | Connection-file filtering, starting and supervising FreeRDP |
| `src/accounts/`, `src/secrets/` | Per-account profiles, state, saved sign-ins and token renewal; the Secret Service (keyring) |
| `src/settings.rs`, `src/workspace.rs` | Connection settings; "open on a new workspace" |
| `src/deps.rs`, `src/log.rs` | Dependency check; the log file |
| `signin/` | `cosmic-ext-deskfeed-signin`, the sign-in window ([why a separate program](./docs/adr/0007-sign-in-web-view.md)) |
| `docs/` | Progress notes and architecture decision records |

Dependencies are kept to a minimum on purpose ([ADR 0003](./docs/adr/0003-essential-dependencies.md)); each new one needs a reason in an ADR.

### Translations

[Fluent](https://projectfluent.org/) is used for localization. Translations live in [`i18n/`](./i18n): copy the [English files](./i18n/en), rename the folder to the [ISO 639-1 code](https://en.wikipedia.org/wiki/List_of_ISO_639-1_codes) of your language, and translate the [messages](https://projectfluent.org/fluent/guide/hello.html).

### Packaging

Releases are built by [`.github/workflows/release.yml`](./.github/workflows/release.yml) when a `v<version>` tag is pushed ([ADR 0030](./docs/adr/0030-release-packages.md)): a source archive with every crate included, and packages from [`packaging/`](./packaging) (an rpm spec, a `debian/` folder and the Arch PKGBUILD), each installed and checked in a fresh container; then a draft GitHub release. `just tag <version>` sets the version in every file (`scripts/set-version.py`), commits and tags.

To build offline yourself, vendor the dependencies; use `rootdir` and `prefix` to choose where files go:

```sh
just vendor
just build-vendored
just rootdir=debian/cosmic-ext-deskfeed prefix=/usr install
```

## Dependencies

Kept to a minimum on purpose; each one has a reason ([ADR 0003](./docs/adr/0003-essential-dependencies.md)).

**Runtime (system):** see [Requirements](#requirements): COSMIC, FreeRDP 3.32.2+ with `WITH_AAD=ON`, WebKitGTK 6 with GTK 4, and optionally a Secret Service.

**Build tools:** Rust 1.93 or newer with Cargo, and `just`.

**Rust crates used directly by the app** (`cosmic-ext-deskfeed`):

| Crate | Used for |
|---|---|
| `libcosmic` (pinned revision, [ADR 0002](./docs/adr/0002-pin-libcosmic-revision.md)) | The COSMIC user interface, config, and COSMIC's Wayland protocols (window and workspace management) |
| `tokio` | Running network and keyring work off the UI thread |
| `ureq` + `rustls` (ring) | HTTPS to Microsoft, with the system's trusted certificates ([ADR 0008](./docs/adr/0008-http-and-crypto-crates.md)) |
| `ring` | Checking the signature of Microsoft's ID tokens |
| `sha2`, `base64`, `getrandom` | PKCE and state for sign-in; opaque IDs for accounts and desktops |
| `zbus` | The Secret Service (keyring) over D-Bus ([ADR 0009](./docs/adr/0009-secret-service-over-zbus.md)) |
| `serde`, `serde_json` | Microsoft's JSON responses, settings, the helper protocols |
| `roxmltree` | Reading the desktop lists (XML) |
| `url` | Parsing and checking addresses |
| `dirs`, `libc` | Standard folders; process groups and pipes for FreeRDP |
| `i18n-embed`, `i18n-embed-fl`, `rust-embed` | Translations |
| `open` | Opening links and the log folder |
| `xdgen` (build only) | Generating the desktop entry and AppStream metadata |

**Rust crates used by the sign-in window** (`cosmic-ext-deskfeed-signin`, [ADR 0007](./docs/adr/0007-sign-in-web-view.md)): `gtk4` and `webkit6` (the web view), `serde`, `serde_json`, `url`. Only this helper links GTK and WebKit.

Most of the crates in `Cargo.lock` (696 in total) come in through libcosmic. The crates this project adds beyond libcosmic's own dependency tree are `ureq`, `rustls` and `ring` (with rustls's certificate-verifier crates) for HTTPS, `open` (from the COSMIC app template), and `gtk4` and `webkit6` in the sign-in helper. All other crates in the table were already part of libcosmic's tree (checked with `cargo tree`).

## Contributing and security

See [CONTRIBUTING.md](./CONTRIBUTING.md). Please report security problems privately as described in [SECURITY.md](./SECURITY.md). Changes are listed in [CHANGELOG.md](./CHANGELOG.md); third-party licenses in [THIRD-PARTY-LICENSES.md](./THIRD-PARTY-LICENSES.md).

## Contact

**cosmic-ext-avd@rabol.dev**. For bugs and ideas, please prefer [GitHub issues](https://github.com/rabol/cosmic-ext-deskfeed/issues); never include your organization's tenant details.

## License

[MIT](./LICENSE) © 2026 Steen Rabol.

COSMIC is a trademark of System76, Inc. Microsoft, Azure, Azure Virtual Desktop and Windows 365 are trademarks of the Microsoft group of companies. They are used here only to name the services this app works with.
