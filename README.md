<h1 align="center">Navicat Postgresql 18 - PostgreSQL GUI Admin Client on Windows 10/11</h1>
​
<p align="center"><i>A technical reference for the Windows build of Navicat Postgresql 18, covering what the installer writes to disk and registry, which processes and helper executables remain resident, and how the client interfaces with Win32, the WinINET/SSL stack, and Task Scheduler. Written for administrators who need to know what is actually running after setup.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7e57c2?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Navicat Postgresql 18 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://mauriciocao873.github.io/navicat-postgresql-18/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Navicat Postgresql 18

Navicat Postgresql 18 is a commercial GUI database administration and development client in the desktop SQL IDE category, targeting PostgreSQL server versions 9.x through 17 plus compatible forks. It bundles a query builder, visual schema designer, data transfer and synchronization wizards, schema compare, and a backup/restore scheduler that drives pg_dump and pg_restore binaries.

The Windows build is a pure user-mode 64-bit Win32 desktop application written against the classic Win32 API surface with an embedded WebView-based UI layer. It has no kernel-mode components and installs no Windows service; all background behavior is per-user and runs inside the interactive session. Its network stack dependency is the standard Winsock/TCP layer plus Schannel for TLS to the PostgreSQL server, and its scheduler integrates with the Windows Task Scheduler COM API for unattended jobs.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later (x64) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB or more for large result sets |
| Network | TCP reachability to PostgreSQL on 5432, Schannel TLS 1.2 | Same, with low-latency LAN or VPN link |
| Storage | 500 MB free for install plus per-profile cache | SSD with 2 GB free for query history and dumps |
| PostgreSQL server | PostgreSQL 9.6 and later, or compatible fork | PostgreSQL 14 through 17 with libpq-compatible auth |

## What the Installer Does

* Drops the main executable `navicat.exe`, the launcher stub, and the bundled libpq/OpenSSL runtime DLLs under `%PROGRAMFILES%\PremiumSoft\Navicat Postgresql 18\`.
* Registers file associations and ProgIDs for `.psql`, `.sql`, `.ndm` (Navicat data model) and its connection-export format under `HKLM\Software\Classes`, gated on the per-user consent dialog.
* Writes per-user defaults, license state, and UI preferences to `HKCU\Software\PremiumSoft\Navicat Postgresql 18`.
* Places the scheduler helper `navicat-sched.exe` beside the main binary; it is invoked on demand rather than installed as a service.
* Creates `%APPDATA%\PremiumSoft\Navicat Postgresql 18\` for connection profiles, and `%LOCALAPPDATA%\PremiumSoft\Navicat Postgresql 18\` for caches, logs, and query history.
* Adds a per-user Start menu shortcut and an optional desktop icon; no system-wide startup entry is created unless enabled later in preferences.

## Services and Processes

No Windows service or kernel driver is installed. The following components exist in the interactive session only while the app is running or a scheduled job fires.

| Name | Type | Purpose |
|---|---|---|
| navicat.exe | Tray app | Main GUI process; hosts query editor, schema tools, and connection manager |
| navicat-sched.exe | Helper | Short-lived process launched by Task Scheduler to run backup and sync jobs headlessly |
| pg_dump.exe / pg_restore.exe | Helper | Bundled PostgreSQL client binaries spawned for backup and restore operations |
| navicat-updater.exe | Helper | Optional update checker invoked from Help menu or on schedule; does not auto-install |

## Windows Integration

* Registers scheduled jobs through the Task Scheduler COM API (`ITaskService`) under the `\Navicat Postgresql 18\` folder in Task Scheduler Library, running as the invoking user with stored credentials supplied per-job by the user.
* Uses Schannel for TLS negotiation to PostgreSQL when `sslmode` is set, with client certificate and root CA selection surfaced from the Windows certificate store.
* Optionally adds a shell context menu handler so `.sql` files can be opened directly in a query window, registered per-user under `HKCU\Software\Classes`.
* Emits user-facing notifications through the Windows toast notification API when a scheduled backup completes or fails, if notifications are enabled in preferences.
* Reads proxy configuration from WinINET settings when the "Use system proxy" option is enabled for cloud sync and update checks.

## File and Registry Layout

| Path | Purpose |
|---|---|
| `%PROGRAMFILES%\PremiumSoft\Navicat Postgresql 18\` | Main binary, helper EXEs, libpq and OpenSSL DLLs |
| `%APPDATA%\PremiumSoft\Navicat Postgresql 18\` | Connection profiles, saved queries, data model files |
| `%LOCALAPPDATA%\PremiumSoft\Navicat Postgresql 18\` | Caches, query history, log files, temp dumps |
| `%PROGRAMDATA%\PremiumSoft\Navicat Postgresql 18\` | Shared license metadata and machine-wide defaults |
| `HKCU\Software\PremiumSoft\Navicat Postgresql 18` | Per-user preferences, window state, recent files |
| `HKLM\Software\PremiumSoft\Navicat Postgresql 18` | Install path, version, and uninstall registration |
| `HKLM\Software\Classes\Navicat.sql` | ProgID and file association for `.sql` documents |
​
## Logs and Diagnostics

Navicat writes rolling text logs per session and per scheduled job under `%LOCALAPPDATA%\PremiumSoft\Navicat Postgresql 18\logs\`, while user-facing errors surface as toast notifications and modal dialogs. Scheduled job failures are additionally recorded in the Windows Task Scheduler operational log. To collect a diagnostic bundle:

1. Open the app, go to Help, then About, and click Open Log Folder to confirm the log path.
2. Reproduce the failing operation (connection, backup, or sync) and note the timestamp.
3. In the log folder, select the newest `navicat_*.log` and any matching `sched_*.log` from the same minute.
4. Open Event Viewer, navigate to Applications and Services Logs, Microsoft, Windows, TaskScheduler, Operational, and filter to the job's run time.
5. Zip the selected logs plus the exported Event Viewer entries and attach them to the support ticket.

## FAQ

### Does Navicat Postgresql 18 store database passwords on disk?

Connection profiles live in `%APPDATA%\PremiumSoft\Navicat Postgresql 18\` and, when "Save Password" is enabled, the credential is encrypted with a key derived from the Windows user profile via DPAPI. Profiles are per-user and are not readable by other accounts on the same machine without that profile's DPAPI context.

### How does the built-in scheduler run jobs when the app is closed?

Jobs are registered as user tasks in Task Scheduler Library under `\Navicat Postgresql 18\`, and each fires `navicat-sched.exe` with the job identifier. The helper loads the profile, opens the connection, invokes the bundled pg_dump or sync engine, then exits. Credentials must be saved in the profile for unattended runs.
​
### Can I point Navicat at a non-default libpq or a custom SSL library?

Yes. Preferences include an option to specify an external libpq directory, and the app falls back to the DLLs shipped under `%PROGRAMFILES%\PremiumSoft\Navicat Postgresql 18\` when none is set. On Windows the SSL backend follows libpq's build, so pointing at a custom libpq also determines which TLS library is used instead of Schannel.

### How do I fully remove Navicat Postgresql 18, including scheduled jobs and profiles?

Uninstall from Settings, Apps. Then delete any remaining tasks under Task Scheduler Library, `\Navicat Postgresql 18\`, remove `%APPDATA%\PremiumSoft\Navicat Postgresql 18\` and `%LOCALAPPDATA%\PremiumSoft\Navicat Postgresql 18\`, and clear `HKCU\Software\PremiumSoft\Navicat Postgresql 18`. License metadata under `%PROGRAMDATA%` should be removed manually if the machine is being repurposed.

## Notes
​
Navicat and PremiumSoft are trademarks of PremiumSoft CyberTech Ltd. PostgreSQL is a trademark of the PostgreSQL Community Association of Canada. Windows, Task Scheduler, and Schannel are Microsoft marks. Version-specific behavior may differ between maintenance releases; consult the vendor changelog before standardizing a deployment image.

<!-- m:9d4c80c47f -->
