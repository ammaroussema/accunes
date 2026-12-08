# Privacy Policy

AccuNES is a free, open-source NES/Famicom/Famiclone emulator licensed under the GNU General Public License v3.0.

## 1. Data Collected by AccuNES Developers

* **Telemetry & Analytics:** AccuNES does **not** collect telemetry, usage analytics, or crash reports.
* **Developer-Operated Servers:** AccuNES operates **no** developer-owned backend servers or data warehouses.
* **Data Retention:** Because no user data is collected or transmitted to developer-operated servers, **data retention by the AccuNES developers is 0 days (none)**.

## 2. Local Data Stored on Your Device

AccuNES stores configuration and gameplay files locally on your device alongside the executable or in your configured directories:

* `accunes.cfg` — Emulator settings and, if you choose to log in to RetroAchievements, your RetroAchievements username and session API token (your password is never stored).
* `ra_offline_queue.json` — Pending RetroAchievements unlock requests queued while offline, automatically deleted once synced.
* `.recent_roms` — Recently opened ROM file paths.
* Save files (`.sav`), save states, and optional movie/cheat files.

You can delete any of this data at any time by logging out of RetroAchievements in the emulator or deleting the files above.

## 3. Third-Party Network Services

AccuNES only makes network requests in the following user-facing cases:

1. **RetroAchievements (`retroachievements.org`)**
   * **Server Location:** United States (via Cloudflare).
   * **Data Sent:** When you log in and play supported ROMs, AccuNES communicates with RetroAchievements using the `rcheevos` library to authenticate your account, identify games by ROM hash, evaluate and submit achievement unlocks, update Rich Presence, and submit leaderboard scores.
   * **Retention & Policy:** Data sent to RetroAchievements is stored and governed by the [RetroAchievements Privacy Policy](https://docs.retroachievements.org/guidelines/users/privacy-policy.html).
2. **GitHub Releases API (`api.github.com`)**
   * **Server Location:** United States (GitHub, Inc.).
   * **Data Sent:** When update checking is enabled (on startup or manually via the menu), AccuNES performs a read-only `GET` request to `https://api.github.com/repos/ammaroussema/accunes/releases/latest` with `User-Agent: AccuNES` to check if a newer version is available. No personal data or identifiers are transmitted.
   * **Retention & Policy:** Governed by the [GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

## 4. GDPR Compliance

AccuNES does not collect, process, or retain personal data on any developer-controlled servers. RetroAchievements credentials are stored strictly locally on your device using a revocable API token and are only transmitted directly to RetroAchievements when you choose to sign in. You may exercise your rights of access, revocation, or erasure at any time by logging out in AccuNES, deleting `accunes.cfg` / `ra_offline_queue.json`, or managing your account directly on RetroAchievements.
