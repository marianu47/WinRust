# How this fork differs from WinRust

This is a fork of [HuhDept/WinRust](https://github.com/HuhDept/WinRust). Three things are different.

## Screenshots are never uploaded

The screenshot uploader is gone: the code that sent a picture or a recording to a public file host, its toolbar button, the
link lifetime menu and the "upload at once" setting. Screenshots and recordings go to the clipboard and to your folder only.

## The bar has no administrator rights

Upstream starts `topbar.exe` with administrator rights at every sign-in, without asking. Here it starts with your normal rights
(`src/install/topbar.rs`). If upstream's bar is installed already, install the bar again from this fork: that replaces its
elevated task.

What needs an administrator asks at that moment, with a UAC prompt:

| You do this | Windows asks because |
|---|---|
| Close a window, or end a program, that runs as administrator | only an administrator may end it |
| Choose "Run as administrator" in the bar | you asked for it |
| Open the disk cleaner or purge from the bar's menu | they delete system files |
| Switch on Mullvad VPN while its service is stopped, or press the cross on its tile | only an administrator may start or stop a service |

What works differently:

- Windows keeps normal programs away from the windows of administrators' programs. While such a window is in front, the bar's
  keyboard shortcuts may not work; its tray icon may not react to clicks, and the bar may be unable to move, snap or minimize it.
- Switching Mullvad off leaves its service running, so that no prompt appears. The cross on the tile stops it.
- "Clear memory cache when it runs short" works while Task Manager is open, not while the bar runs.
- Efficiency mode for background programs does not reach programs that run as administrator.

Still with administrator rights: the installer, the search service, the weekly `winget upgrade` if you switch it on, and
WinRust's own Task Manager, which its task starts without a prompt when you open it (`src/install/taskmgr.rs`).

## No updates from upstream

Upstream's updater runs every hour as SYSTEM and would put upstream's programs back. In this fork it takes neither releases nor
developer builds (`TAKES_UPSTREAM` in `common/src/install/updates.rs`), and the `WinRust-update` task stays off. To update,
merge upstream, build, and run the new `WinRust.exe`. That also means:

- Security fixes reach you only when you do this.
- The hourly task also emptied the disk cleaner's 30-day quarantine. Without it, run
  `rs-du --purge-old` from `C:\Program Files\rtaskmgr`.

The mod store and the app store still read their lists from GitHub when you open them. `CODE_SIGNING.md` lists every connection.

## Checks on GitHub

`.github/workflows/security.yml` runs on every push to `main`, on pull requests and on Mondays:

| Check | What it finds |
|---|---|
| `scripts/check-fork.py` | a merge from upstream that brings back the uploader, the elevated bar or upstream's updates |
| cargo-deny (`deny.toml`) | known holes in the crates, licences that do not fit, crates that are not from crates.io |
| CodeQL | mistakes in the Rust code and in the workflows (public repositories only) |

They find known problems and common mistakes. They do not prove that the program is safe.

After the first push, switch on in the repository on GitHub: the workflows (**Actions** tab; `security` once more there, because
GitHub stops scheduled workflows in forks), and under **Settings > Advanced Security** Dependabot alerts, Dependabot security
updates, Dependabot version updates and private vulnerability reporting. Upstream's bots for issues and comments run only in
upstream's repository.

## Licence

WinRust is © 2026 Lemxy and its contributors, under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), and so are the changes
here. This fork is not made, checked or supported by the WinRust project.
