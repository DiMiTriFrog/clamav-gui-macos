# Verifying the macOS changes

These checks distinguish a functioning interface from a completed engine scan. Use a disposable folder containing harmless files. Keep the computer signed in throughout the scheduler test.

## Checks performed during development

- The GUI created a temporary weekly job and displayed the next selected Sunday at the requested time. The LaunchAgent contained the corresponding hour, minute and weekday. Removing the task cleared it from the GUI and from launchd.
- An isolated test harness checked daily, weekly and first-of-month calendar entries, rejection of duplicate jobs and invalid hours, listing, removal and immediate execution. The initial test timeouts were too short. With a longer wait, the isolated job updated the databases and scanned one harmless file. Both processes exited with code 0. This test triggered the job manually through launchd. It did not wait for a future calendar date.
- A manual scan of 320 generated files continued through switches to Scheduler and History. The same start time remained visible, the counter reached 196 of 320 on return, and all 320 files appeared in the engine log. The finished result was available after navigating back. Acknowledging it restored the scan selector.
- The development machine used Apple Silicon, ClamAV 1.5.5, Node.js 22 and stable Rust. These checks cover the macOS changes, not all upstream features or operating systems.

## Repeat the checks

After a normal installation, verify the signature and the engine separately.

```sh
codesign --verify --deep --strict --verbose=2 "/Applications/ClamAV GUI.app"
/opt/homebrew/bin/clamscan --version
/opt/homebrew/bin/clamscan LICENSE.md
```

From **Scheduler**, create one temporary weekly job. Pick a time well in the future so the test cannot start a full scan accidentally. Confirm the day and time in the table. The following read-only commands show registered jobs and their calendar entries.

```sh
launchctl list | grep 'com.arsentech.clamav-gui.scan.'
find "$HOME/Library/LaunchAgents" -name 'com.arsentech.clamav-gui.scan.*.plist' -exec plutil -p {} \;
```

Remove just the temporary job with its menu. Repeat the commands and verify that the corresponding label is gone. Other jobs should remain unchanged.

For a real timed run, select **Main Scan** at a convenient time. Allow enough time for signature checks and file scanning. Open the job log to review the update and scan results. A last-run timestamp alone does not establish success.

| Log entry | Meaning |
| --- | --- |
| `freshclam=Ok(0)` | The updater exited successfully. |
| `clamscan=Ok(0)` | The scanner reported no detections. Check the log for inaccessible paths. |
| `clamscan=Ok(1)` | The scanner reported a detection. Review it before taking action. |
| `clamscan=Ok(2)` or `Err(...)` | The scan encountered an error or the process could not start. |

If a scheduled job fails, check the installed app path, the Homebrew executables and macOS background item permissions. Keep logs private. Do not post unredacted scan output in a public issue.
