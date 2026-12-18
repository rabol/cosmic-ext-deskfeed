app-title = Deskfeed
app-comment = Your work desktops on COSMIC™, working with Azure Virtual Desktop and Windows 365
app-keywords = AVD;Azure;Virtual Desktop;Windows 365;Remote Desktop;RDP;
about = About
repository = Repository
view = View
git-description = Git commit {$hash} on {$date}

# Sign-in
sign-in-window-title = Sign in to your work account
sign-in = Sign in
sign-out = Sign out
signing-in = Waiting for sign-in…
signing-in-hint = Finish signing in in the sign-in window.
restoring = Signing in…
restoring-hint = Using your saved sign-in.
try-again = Try again
error-saved-sign-in-expired = Your saved sign-in is no longer valid. Sign in again.
error-restore-network = Couldn't reach Microsoft to renew your saved sign-in. Check your network, then try again.
error-keyring-load = Your saved sign-in couldn't be read: { $detail } Sign in to continue.
notice-not-saved = Your sign-in couldn't be saved: { $detail } You'll need to sign in again the next time you start the app.
keyring-unavailable = the system keyring isn't available.
keyring-dismissed = the keyring stayed locked.
keyring-no-answer = the keyring's unlock prompt wasn't answered.
keyring-malformed = the saved data couldn't be read.
cancel = Cancel
close = Close
quit-title = Quit Deskfeed?
quit-body = { $count ->
    [one] A desktop or app is connected. Quitting disconnects it.
   *[other] { $count } desktops or apps are connected. Quitting disconnects them.
}
quit-disconnect = Disconnect and quit
sign-out-title = Sign out of { $account }?
sign-out-body = { $count ->
    [one] A desktop or app of this account is connected. Signing out disconnects it.
   *[other] { $count } desktops or apps of this account are connected. Signing out disconnects them.
}
sign-out-disconnect = Disconnect and sign out
remove-title = Remove { $account }?
remove-body = { $count ->
    [one] A desktop or app of this account is connected. Removing the account disconnects it.
   *[other] { $count } desktops or apps of this account are connected. Removing the account disconnects them.
}
remove-disconnect = Disconnect and remove
refresh = Refresh
connect = Connect
unofficial-notice = Deskfeed is an unofficial community app that works with Azure Virtual Desktop and Windows 365. It is not a Microsoft product. For compatibility it signs in with Microsoft's public Remote Desktop client identity.

# Resources
loading-desktops = Loading your desktops…
no-desktops = No desktops or apps are assigned to this account.
unnamed-workspace = Workspace
workspace-failed = This workspace couldn't be loaded: { $detail }
kind-desktop = Desktop
kind-remoteapp = App (preview)
kind-other = Unknown resource type (not supported)

# Errors
error-helper-missing = The sign-in window component (cosmic-ext-deskfeed-signin) is not installed.
error-no-data-dir = Couldn't find a folder to store sign-in data.
error-no-display = The sign-in window couldn't open.
error-sign-in-timeout = Sign-in took too long and was stopped. Try again.
error-access-denied = Your organization's policy blocked the sign-in. Contact your IT department.
error-device-not-compliant = Your organization only allows sign-in from devices it manages, and this computer isn't one of them. Contact your IT department and mention error AADSTS{ $code }.
error-access-denied-code = Your organization's policy blocked the sign-in. Contact your IT department and mention error AADSTS{ $code }.
error-consent-required = Your organization hasn't approved this app for your account yet. An administrator has to give consent.
error-provider = Microsoft refused the sign-in ({ $code }).
error-network = Couldn't reach Microsoft. Check your internet connection.
error-tls = The secure connection failed. A network device may be intercepting traffic.
error-sign-in-generic = Sign-in failed. The details are in View → Diagnostics.
error-session-expired = Your sign-in has expired. Sign in again to continue.
error-forbidden = The desktop service refused access to this account.
error-feed = Couldn't load your desktops. The details are in View → Diagnostics.
error-generic = Something went wrong. Try again.
error-sign-out-incomplete = Sign-out couldn't remove all of the account's sign-in data from this computer.
try-again = Try again
error-still-signing-out = This account is still being signed out. Try again in a moment.

# Connecting
disconnect = Disconnect
status-preparing = Preparing…
status-connecting = Connecting…
status-authenticating = Signing in to Windows…
status-awaiting-user = Waiting for your password
status-disconnecting = Disconnecting…
status-connected = Connected
# A desktop from the offline list: it can't be connected from there.
status-offline = Offline
status-connected-shortcuts = Connected · Right Ctrl gives COSMIC its shortcuts back
error-certificate-untrusted = The desktop's certificate couldn't be verified. Nothing was sent to it.
error-certificate-changed = The desktop's certificate changed since you approved it. Deskfeed didn't connect.
certificate-untrusted-title = Unverified desktop certificate
certificate-changed-title = Desktop certificate changed
certificate-untrusted-body = Azure Virtual Desktop didn't vouch for the certificate of "{ $title }", and it couldn't be verified otherwise. Only trust it if your administrator expects this; compare the fingerprint with one they give you.
certificate-changed-body = "{ $title }" now shows a different certificate than the one you approved. This can mean someone is intercepting the connection. Ask your administrator. To approve the new one anyway, first remove the approved certificate in the desktop's settings.
certificate-host = Host
certificate-name = Name
certificate-issuer = Issued by
certificate-valid = Valid
certificate-valid-range = { $from } to { $to }
certificate-unknown = Not given
certificate-fingerprint = Fingerprint (SHA-256)
certificate-approved-fingerprint = Approved fingerprint
certificate-trust = Trust and connect
settings-security = Security
setting-certificate = Approved certificate
setting-certificate-desc = You approved this desktop's certificate: { $fingerprint }
remove = Remove
show-desktop = Show
status-reconnecting = Connection lost. Reconnecting, attempt { $attempt } of { $of }…
stop = Stop
error-connection-lost = The connection was lost. Select Connect to connect again.
status-moved = Its windows are in { $app }'s connection
error-host-timed-out = The desktop didn't finish signing you in on its side in time. It may still be closing your previous session. Try again in a minute; if it keeps happening, allow more time in Settings → Time to wait for the desktop.
error-proxy-password = The proxy needs a user name and password, and the remote desktop client (FreeRDP) can't send them correctly yet: a known FreeRDP bug. Signing in still works through the proxy; connecting to desktops doesn't, until FreeRDP is fixed.
error-session-replaced = Another connection took over this session, so this one ended. Select Connect to take it back.
error-app-not-allowed = Windows wouldn't start this app: the session host doesn't allow it. Ask your administrator.
error-app-not-found = Windows couldn't find this app on the session host. Ask your administrator.
error-app-session-locked = Windows wouldn't start this app because your session there is locked. Select Connect to try again.
error-app-refused = Windows wouldn't start this app.
error-reconnect-gave-up = The connection was lost and reconnecting didn't work. Select Connect to try again.
search-desktops = Search desktops
no-search-results = No desktops match "{ $query }".
favorites = Favorites
favorite-add = Add to favorites
favorite-remove = Remove from favorites
updated-at = Updated { $when }
showing-list-from = Showing the list from { $when }
camera-not-allowed = Camera not shared: your organization doesn't allow cameras on this desktop
camera-only-some = Camera not shared: your organization allows only specific cameras, and Deskfeed can only share all of them
clipboard-not-allowed = Clipboard off: your organization doesn't allow it on this desktop
microphone-not-allowed = Microphone not shared: your organization doesn't allow it on this desktop
sound-not-allowed = No sound here: your organization doesn't play this desktop's sound on your computer
status-logon-failed = Wrong user name or password. Select Connect to try again.
status-entra-failed = Sign-in without a password didn't work. Select Connect to use your Windows password.
connect-to = Connect to { $title }
password-for = Windows password for { $account }
windows-password = Windows password
logon-setting = Logon setting
logon-automatic = Password (standard)
logon-empty-domain = Empty domain
logon-custom-domain = Custom domain…
logon-entra = Entra sign-in, no password (recommended)
domain-placeholder = Domain, for example CORP
remember-password = Remember this password in the keyring
password-not-saved = Password not remembered: { $detail }
password-rejected-removed = Windows rejected the remembered password, so it was removed. Type the password again.
setting-saved-password = Remembered password
setting-saved-password-desc = Your Windows password for this desktop is in the keyring, so you aren't asked for it.
password-explainer = The password is used only for this connection and isn't saved. Most desktops connect with Entra sign-in, without a password; organizations set this up differently.
error-entra-failed = Entra sign-in didn't work for this desktop ({ $detail }). Enter your Windows password, or choose another logon setting.
error-logon-failed = Windows rejected the user name or password (logon setting: { $setting }). If your password is correct, try another logon setting; organizations set this up differently.
error-password-empty = Enter your Windows password.
error-password-chars = The password contains a line break, which can't be sent.
error-bad-domain = Enter a domain name using letters, digits, dots and dashes.
error-no-connection-file = The service didn't provide connection details for this desktop.
error-bad-connection-file = The connection details for this desktop couldn't be read. The details are in View → Diagnostics.
error-gateway-not-allowed = This desktop's connection details name a gateway outside Azure Virtual Desktop, so Deskfeed didn't connect.
error-freerdp-missing = FreeRDP (sdl-freerdp3) is not installed. Install the freerdp package.
error-deps-missing = Something Deskfeed needs to connect is missing or too old (View → Dependencies). Fix it, then connect again.
error-proxy-unsupported = Your proxy setting uses { $scheme }://, which FreeRDP can't use, so Deskfeed didn't connect. Set an http:// or socks5:// proxy.
error-launch = The remote desktop client couldn't start. The details are in View → Diagnostics.
error-account-locked = Your account is locked. Contact your IT department.
error-password-expired = Your Windows password has expired or must be changed. Change it, then try again.
error-account-disabled = Your account is disabled. Contact your IT department.
error-auth-failed = Authentication failed. Try signing out and in again.
error-freerdp-crashed = The remote desktop client stopped unexpectedly.
error-connect-too-long = Connecting took too long, so it was stopped. Try again.
error-session-failed = The connection ended with an error (code { $code }).
# A failure without its own message: an explanation, then FreeRDP's code
# and error name for support.
error-failed-named = { $why } (FreeRDP error { $code }, { $name }.) The details are in View → Diagnostics.
error-failed-code = { $why } (FreeRDP error { $code }.) The details are in View → Diagnostics.
cause-dns = The desktop's address couldn't be found. Check your internet connection.
cause-network = The network connection to the desktop failed or was cut off. Check your internet connection and try again.
cause-security = The desktop and Deskfeed couldn't agree on how to secure the sign-in. Try another logon setting for this desktop.
cause-refused = The desktop refused the sign-in. Your account may not be allowed to use this desktop; ask your IT department.
cause-booting = The desktop is starting up, which can take up to 5 minutes. Try again in a few minutes.
cause-cancelled = The connection was stopped before it finished.
cause-client = The remote desktop client (FreeRDP) couldn't set up the session on this computer.
cause-idle = The desktop ended the session because it was idle.
cause-logon-timeout = The desktop waited too long for the sign-in to finish.
cause-ended-by-server = The desktop ended the session (signed out, or ended by an administrator).
cause-license = The desktop has a licensing problem. Ask your IT department.
stage-reaching = It stopped while connecting to the desktop, before signing in.
stage-signing-in = It stopped while signing you in to the desktop.
stage-setting-up = It stopped while the desktop was setting up your session.
stage-running = It stopped after the session had started.

# Dependencies
dependencies = Dependencies
check-again = Check again
deps-checking = Checking…
deps-check-failed = the check itself failed; select Check again
deps-missing = Some required software is missing or not usable, so connecting may not work. Close this message to see the details.
deps-required = Required
deps-optional = Optional
dep-ok = Found
dep-ok-version = Version { $version }
dep-missing = Not found
dep-too-old = Version { $version } found, { $min } or newer needed
dep-broken = Not usable ({ $reason })
dep-freerdp = FreeRDP (sdl-freerdp3)
dep-freerdp-hint = Connects to your desktops. Install FreeRDP 3.32.2 or newer with the SDL client (Arch Linux: freerdp).
dep-freerdp-entra = FreeRDP Microsoft Entra support
dep-freerdp-entra-hint = Needed for Entra sign-in to desktops. FreeRDP must be built with WITH_AAD=ON (Arch Linux's freerdp is).
dep-signin = Sign-in window
dep-signin-hint = Shows Microsoft's sign-in pages. Part of Deskfeed; needs WebKitGTK 6 (Arch Linux: webkitgtk-6.0).
dep-keyring = Keyring (Secret Service)
dep-keyring-hint = Keeps you signed in between starts. Without it you sign in each time. Install and start a Secret Service such as oo7 or GNOME Keyring.
dep-runtime = User runtime folder
dep-runtime-hint = Private folder for connection files (XDG_RUNTIME_DIR), provided by your login session.

# Accounts
account-menu = Account
add-account = Add account
unnamed-account = Account
loading-accounts = Loading saved accounts…
sign-in-needed = Sign in to see this account's desktops.
# On the page of an account that needs signing in again: removes the
# account from Deskfeed (what "Sign out" does for a signed-in one).
remove-account = Remove account

# Settings
account-settings = Account settings
settings = Settings
app-settings-hint = Settings for Deskfeed itself. The defaults for your desktops and connections are in Account → Global settings.
# Account → Global settings: the connection defaults for everything.
global-settings = Global settings
global-settings-hint = Defaults for every account, desktop and saved connection. An account can override them in its settings, and a desktop in its own.
account-settings-hint = Defaults for every desktop of this account. "Global setting" uses Account → Global settings. A desktop can override them in its own settings.
desktop-settings = Desktop settings
settings-apply-next-connect = This one is connected now. Changes apply the next time you connect it.
settings-apply-next-connect-open = Desktops and apps that are connected now keep their current settings until you connect them again.
desktop-settings-hint = Settings for this desktop only. "Account setting" uses the settings of { $account }.
app-only-settings-hint = Settings for this app only. "Account setting" uses the settings of { $account }. An app's windows open like your other windows, on every monitor, so the full-screen and keyboard settings don't apply.
desktop-gone = This desktop is no longer listed.
settings-account = Sign-in and desktop list
settings-connection = Connection
settings-diagnostics = Diagnostics
settings-appearance = Appearance
setting-theme = Theme
theme-system = Match desktop
theme-dark = Dark
theme-light = Light
settings-background = Background
setting-background = Keep running in the background
setting-background-desc = Closing the window keeps Deskfeed and your desktops running, with an icon in the panel's status area to open it again or quit.
setting-background-unavailable = No status area in the panel to show Deskfeed's icon, so closing the window quits as usual ({ $detail }).
setting-autostart = Start when you log in
setting-autostart-desc = Open the window: Deskfeed's window opens. Minimized: only its icon in the panel with "Keep running in the background" on; otherwise its window opens minimized.
login-start-off = Off
login-start-open = Open the window
login-start-minimized = Minimized
setting-start-in-tray = Start in the tray
setting-start-in-tray-desc = Every start, also from the launcher, shows only Deskfeed's icon in the panel; select it or start Deskfeed again to open the window. Needs "Keep running in the background".
tray-show = Show Deskfeed
tray-quit = Quit
quit = Quit
tray-connect = Connect { $title }
tray-connected = { $count ->
    [one] 1 connected
   *[other] { $count } connected
}
quit-to-background = Keep running in the background
setting-log-size = Log file size
setting-log-size-desc = When the log reaches this size it starts again; the previous log is kept as app.log.1. View → Open log folder shows both.
mebibytes = { $value } MB
settings-display = Display
settings-devices = Devices
setting-timeout = Time to wait for the desktop
setting-timeout-desc = How long to wait for Windows to answer when connecting. Some desktops take close to a minute.
setting-refresh = Refresh desktop lists every
setting-refresh-desc = How often the list of desktops is loaded again, so new and removed desktops show up.
setting-sign-in = Time allowed for signing in
setting-sign-in-desc = How long the sign-in window stays open, including extra verification such as an authenticator app.
follow-app-value = The global setting is { $value }.
follow-account-value = The account setting is { $value }.
seconds = { $value } s
minutes = { $value } min
days = { $value ->
    [one] { $value } day
   *[other] { $value } days
}
setting-offline = Keep the offline desktop list for
setting-offline-desc = The last loaded list is shown, marked as offline, while the live one can't be loaded. It never lets you connect by itself. Signing out deletes it.
offline-list-from = Offline list from { $when }. Connecting needs the live list.
# Under "Sign in" when the account's sign-in has ended.
offline-list-sign-in = The desktops below are from { $when }. Sign in to connect to them.
use-account-setting = Use account setting
use-app-setting = Use global setting
setting-scale = Display scaling
setting-scale-desc = How large Windows draws text and apps. Automatic matches this monitor's scale in COSMIC's display settings, so the desktop looks like the apps around it.
scale-automatic = Automatic
percent = { $value } %
follow-app-choice = Global setting ({ $value })
follow-account-choice = Account setting ({ $value })
setting-fullscreen = Full screen
setting-fullscreen-desc = Open the desktop in full screen.
setting-all-monitors = Use all monitors
setting-all-monitors-desc = In full screen, span the desktop over all monitors.
setting-new-workspace = Open on a new workspace
setting-new-workspace-desc = Open the desktop on an empty workspace and switch to it as connecting starts. If nothing opens, switch back.
setting-sound = Sound
setting-sound-desc = Play the desktop's sound on this computer.
setting-microphone = Microphone
setting-microphone-desc = Let the desktop use this computer's microphone.
setting-camera = Camera
setting-camera-desc = Let the desktop use this computer's cameras. Your organization must allow cameras for the desktop too. A camera plugged in during a session appears after you reconnect.
setting-clipboard = Clipboard
setting-clipboard-desc = Copy and paste between this computer and the desktop: both ways, or only one way.
clipboard-both = Both directions
clipboard-to-desktop = Only to the desktop
clipboard-to-computer = Only to this computer
setting-clipboard-files = Copy files through the clipboard
setting-clipboard-files-desc = Also let copied files through, in the clipboard's direction. Off, only text and pictures are shared.
setting-keep-awake = Keep the screen on in full screen
setting-keep-awake-desc = While a full-screen desktop is in front, this computer doesn't turn off the screen, lock or go to sleep. It does again as soon as you switch away or leave full screen.
settings-keyboard = Keyboard
setting-fullscreen-key = Ctrl+Alt+Enter switches full screen
setting-fullscreen-key-desc = Switch between full screen and a window from the keyboard. Off, Windows gets Ctrl+Alt+Enter. Ctrl+Alt+M (minimize) and Ctrl+Alt+D (disconnect) always work: this FreeRDP version can't turn them off.
setting-system-shortcuts = Send shortcuts like Super and Alt+Tab to the desktop
setting-system-shortcuts-desc = While the pointer is over the desktop's window, COSMIC's shortcuts go to Windows. Press and release Right Ctrl to get them back; moving the pointer out of the window does too.
setting-reconnect = Reconnect after a lost connection
setting-reconnect-desc = When the network drops or the computer wakes from sleep, connect again by itself, waiting a little longer each time. Desktops that use a Windows password aren't reconnected by themselves.
setting-reconnect-attempts = Reconnect attempts
setting-reconnect-attempts-desc = How many times to try before giving up. The waits between tries grow from 5 seconds to 1 minute.
follow-app-on = Global setting (on)
follow-app-off = Global setting (off)
follow-account-on = Account setting (on)
follow-account-off = Account setting (off)
on = On
off = Off
dep-cosmic-windows = COSMIC window management
dep-cosmic-windows-hint = Needed for "Open on a new workspace" and for Show, which brings an open desktop to the front. Provided by the COSMIC desktop (cosmic-comp 1.0 or newer).
error-sign-in-frequency = Your organization asks you to sign in again after a set time. Sign in to continue.
open-log-folder = Open log folder
diagnostics = Diagnostics
diagnostics-hint = A report for support: versions, the dependency check, settings, and the end of the log. It has no passwords, tokens or cookies, and account, workspace and desktop names are replaced. Read it below; Save writes exactly this text.
diagnostics-building = Collecting…
diagnostics-save = Save…
diagnostics-saved = Saved to { $path }
diagnostics-not-saved = Not saved: { $detail }
error-sign-in-rejected = Windows rejected the sign-in.

## Saved plain RDP connections (ADR 0029)
connections = Connections
add-connection = Add connection
edit-connection = Edit connection
connection-name = Name
connection-name-placeholder = Optional; the server otherwise
connection-server = Server
connection-server-placeholder = Host name or IP address, optionally :port
connection-username = User name
connection-password = Password
connection-password-placeholder = Optional; asked for when connecting otherwise
connection-password-keep = Leave empty to keep the remembered one
connection-domain = Domain
connection-domain-placeholder = Optional
connection-password-hint = A password given here is remembered in the keyring.
save = Save
remove-connection = Remove connection
error-connection-no-host = Enter the server's host name or IP address.
error-connection-host = The server isn't a host name or an IP address.
error-connection-port = The port must be a number from 1 to 65535.
error-connection-username = The user name can't contain line breaks or control characters.
error-connection-name = The name can be at most 80 characters, on one line.
error-connection-domain = The domain can only contain letters, digits, ".", "-" and "_".
error-connection-no-username = Enter the user name for this machine.
connection-password-explainer = The password is used only for this connection and isn't saved, unless you choose to remember it.
connection-password-not-saved = The password wasn't remembered: { $detail }
connection-settings = Connection settings
connection-settings-hint = Settings for this connection only. "Global setting" uses Account → Global settings.
remove-connection-title = Remove { $connection }?
remove-connection-body = This connection is open. Removing it disconnects it.
certificate-untrusted-body-direct = The certificate of "{ $title }" couldn't be verified. Windows PCs often make their own certificate, so this is common the first time. Only trust it if you expect this machine to answer; to be sure, compare the fingerprint with the one the machine shows.
certificate-changed-body-direct = "{ $title }" now shows a different certificate than the one you approved. This can mean someone is intercepting the connection, or that the machine was reinstalled. If you didn't expect a change, don't connect. To approve the new one, first remove the approved certificate in the connection's settings.

## Display and network settings (ADR 0029, compared with Remmina)
setting-window-size = Window size
setting-window-size-desc = How large a desktop's window opens, as a share of the monitor; the desktop follows when the window is resized. With tiling on, COSMIC sizes the window instead. Not used in full screen.
window-size-default = 1024 × 768
window-size-percent = { $value } % of the monitor
setting-color-depth = Color depth
setting-color-depth-desc = Fewer colors need less bandwidth on a slow connection. 32-bit is full color.
color-depth-bits = { $value }-bit
setting-span = Span as one screen
setting-span-desc = With "Use all monitors" in full screen: Windows sees one wide screen instead of one per monitor. For older Windows versions or apps that don't handle several monitors.
setting-network = Network type
setting-network-desc = Windows adjusts image quality and effects to the connection. Automatic measures it.
network-auto = Automatic
network-lan = LAN (10 Mbit/s or more)
network-wan = WAN (10 Mbit/s or more, high latency)
network-broadband-high = Broadband (2–10 Mbit/s)
network-broadband-low = Slow broadband (256 kbit/s–2 Mbit/s)
network-modem = Modem (56 kbit/s)

## Shared folder (ADR 0029, compared with Remmina)
settings-shared-folder = Shared folder
setting-shared-folder = Share a folder
setting-shared-folder-desc = Windows shows it as a drive. Programs there can read, change and delete what's in it: share only a folder meant for that.
setting-shared-folder-none = Not shared
shared-folder-choose = Choose…
shared-folder-choose-title = Folder to share with the desktop
shared-folder-stop = Stop sharing
shared-folder-unusable = This folder's path can't be shared: it contains a comma or is too long.
shared-folder-chooser-failed = The folder chooser didn't open: { $detail }
folder-not-allowed = Folder not shared: your organization doesn't allow drives on this desktop
folder-unusable = Folder not shared: its path contains a comma or is too long
folder-missing = Folder not shared: it isn't there (deleted, or on a disk that isn't plugged in)

## Restricted admin mode (ADR 0029, compared with Remmina)
connection-restricted-admin = Restricted admin mode
connection-restricted-admin-desc = Your password logs you on but isn't handed to the machine, so a compromised machine can't reuse it. Only for administrators of that machine, and only where Windows allows it; you then have no access to network shares from the session. Connects to the console session.
error-restricted-admin = This machine doesn't allow restricted admin mode. Turn it off in the connection, or ask its administrator to allow it.
restricted-admin-hint = Restricted admin mode is on for this connection: if the machine doesn't allow it, or you aren't an administrator there, turn it off.
