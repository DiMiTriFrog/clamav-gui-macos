# ClamAV GUI for macOS

## ❤️ Did this make your day a little easier? :)

If you enjoyed this fork, you can buy me (@DiMiTriFrog) dinner. It would mean a lot to me!

**[🍽️ Buy me dinner](https://donate.stripe.com/cNi5kE88O4sna6Y6GUasg00)** · [💛 Donate with crypto](https://github.com/DiMiTriFrog/clamav-gui-macos/blob/macos/.github/DONATE.md#crypto)

<br>

Schedule ClamAV scans on Apple Silicon and keep your progress when you switch tabs. This independent fork of [ArsenTech’s ClamAV GUI 1.0.7](https://github.com/ArsenTech/clamav-gui/tree/v1.0.7) uses the [ClamAV engine](https://www.clamav.net/) installed by Homebrew.

**Build 1.0.7.2** · Apple Silicon · macOS · GPL-3.0-or-later

[Install](#install-from-source) · [Schedule a scan](#schedule-a-scan) · [How it works](#what-changed-and-why) · [Verification](docs/macos-verification.md)

## What changed and why

| Problem in the original build | Change in this fork |
| --- | --- |
| Scheduling could fail with `clamav-gui not found`. The app looked for its own executable on `PATH`, then relied on a Windows-only scheduler. | The [macOS scheduler](src-tauri/src/system/mac_scheduler.rs) uses the app’s actual executable path and registers a per-user LaunchAgent. You can create, run and remove jobs from the GUI. |
| The next weekly run could show the wrong weekday. | The [calendar calculation](src/data/scheduler.ts) uses the selected weekday and local time. Monthly jobs run on day 1. |
| Leaving the Scan tab discarded progress while the engine kept running. Results could be missed if a scan finished on another tab. | The [scan controller](src/contents/scan.tsx) stays mounted [above the router](src/index.tsx). The counter, elapsed time, detections and final result survive navigation within the same session. |
| Paths with spaces could be truncated in detections. | The scan controller separates the path from the detection name at the final `: ` delimiter. |
| Apps opened from Finder may not inherit a shell’s Homebrew paths. | The [build script](scripts/install-macos.sh) sets the search path and ClamAV certificate location inside the app bundle, then signs the local build. |

## Install from source

Use a native Apple Silicon terminal with [Homebrew](https://brew.sh/) under `/opt/homebrew`. This branch assumes those paths. Intel Macs and other Homebrew layouts have not been tested.

1. Install the Xcode Command Line Tools if needed. Wait for the installer to finish.

   ```sh
   xcode-select --install
   ```

2. Install ClamAV, Node.js and Rust. If you already have Node 22 and a current stable Rust toolchain with Cargo, only install ClamAV. See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) and [ClamAV package guide](https://docs.clamav.net/manual/Installing/Packages.html).

   ```sh
   brew install clamav node@22 rust
   export PATH="$(brew --prefix node@22)/bin:$PATH"
   ```

3. Clone the **macos** branch and review the installer before running it as your normal user.

   ```sh
   git clone --branch macos --single-branch https://github.com/DiMiTriFrog/clamav-gui-macos.git
   cd clamav-gui-macos
   less scripts/install-macos.sh
   bash scripts/install-macos.sh
   ```

   Press `q` to leave the script preview. The installer uses the npm and Cargo lockfiles. It creates `freshclam.conf` from Homebrew’s sample only when missing, downloads signature databases, builds the app and installs it in Applications. It stops if the destination already exists. It does not start a system service or grant Full Disk Access.

4. Open **Applications → ClamAV GUI**. Choose **Scan → Custom Scan**, select a small folder and start a scan. Switch to **History**, then back to **Scan** to check that progress or the completed result is still there.

**Signing.** This is a local ad hoc build. It has no Developer ID signature or Apple notarization. Local signature verification checks bundle integrity, not publisher identity. Keep Gatekeeper enabled. This fork distributes source code only.

To build without installing, run `bash scripts/install-macos.sh --build-only`. The script prints the signed app’s temporary path. Copy it to a permanent location before scheduling any jobs. This mode skips database setup and updates.

## Schedule a scan

In **Scheduler**, choose **Main Scan** or **Full Scan**, set the interval and local time, then click **Schedule**. For a weekly job, select the weekday. Review the next run in the table. Use the job menu to run it now, view its log or remove it.

- **Main** scans common user folders, Applications and launch agent and daemon directories. **Full** starts at `/` and excludes `/dev`, `/Volumes` and `/System/Volumes`. Scheduled scans use [their own options](src-tauri/src/system/mac_scheduler.rs) and do not inherit custom manual scan profiles or exclusions.
- Jobs run in your signed-in session even when the window is closed. Keep the app in its installed location. Moving it invalidates existing job paths. Signing out, sleeping or turning off the Mac can affect timing.
- Each job tries `freshclam` before `clamscan`. If an update fails, the scanner still tries the local databases. Jobs log findings without deleting or quarantining files. Check the log for both exit codes and read errors. A completed scan cannot guarantee a clean system.
- Switching tabs preserves a manual scan. Quitting the app or restarting the Mac does not provide resume support. Results remain available in Scan until acknowledged.

## Logs, updates and removal

Job metadata is saved in `~/Library/Application Support/com.arsentech.clamav-gui/scheduler.json`. Logs under `logs/scheduler/` in the same directory may contain private file paths. Redact them before sharing. Jobs use `~/Library/LaunchAgents/com.arsentech.clamav-gui.scan.*.plist`.

**Before upgrading or uninstalling**, remove scheduled jobs through Scheduler and wait for active scans to finish. Quit with Command-Q. Move the old app to a backup location outside Applications. For upgrades, run `git pull --ff-only` on this branch and rerun the installer. Recreate any schedules you need. The original app and this fork share a bundle identifier and settings. Installing an upstream release can replace these changes. Updating ClamAV signatures is separate from updating the GUI.

## Credits and license

Original GUI copyright © 2026 ArsenTech and contributors. macOS adaptations by DiMiTriFrog, December 2026. Based on [commit 4210274](https://github.com/ArsenTech/clamav-gui/commit/4210274ce8f8c9caa1a7b1da1a16c477a9ef8525). This fork is independent of ArsenTech, Cisco and the ClamAV project. The GUI is licensed under the [GNU GPL version 3 or later](LICENSE.md). ClamAV is installed separately under its own license.
