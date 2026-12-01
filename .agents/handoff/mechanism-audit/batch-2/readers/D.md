# Mechanism audit, batch 2, reader D: mechanisms 17, 18, 19

Tree read: `the checkout` at `32b69333` (2026-12-01). Read only; no build, test or network.
Line counts are production lines unless marked; "about" means counted from the listed functions, not measured.

---

## 17. App launcher, discovery and site grants

**Scope as judged.** Server `app.rs` lines 1-1232 (registry, discovery listener, `access` gate, `/health`,
`/connect-discovery`, launcher API, `approve`, `startup`, `upgrade`, `ensure_host`/`hello`), `app_sites.rs`
(1-258), `app_terminal.rs` (1-268), `app_console.rs` (presentation only, skimmed); page `AppLauncherPage.tsx`
(493), `AppSiteBookmarks.tsx` (154), `AppConnectionButton.tsx` (376), `native/discovery.ts` (76),
`lib/app-launch.ts` (124), `OpenInClient.tsx` (73), `lib/site-address.ts` (37), `SiteManagement.tsx` (139, not
read line by line), the discovery and handshake part of `channel/app-link.ts` (about 60 of 1,031). About 3,100
lines. The control socket body (`connection`, about 1,200 lines of `app.rs`) and the rest of `app-link.ts` relay
capture, WHIP, page media and hosting: they belong to those mechanisms, so only their handshake is judged here.

### The job
A person who runs the App opens any Piik site in a Browser (or in the App's own window) and the page finds the
App on this computer, asks the person once to trust that exact site, and from then on uses the App to host that
person's rooms, capture the screen and forward, reconnecting by itself on the next visit. A person can also keep a
short list of their friends' sites in the App, open one at App start, and revoke a site, which stops its hosts at
once.

### The simplest form that does that job
- The App listens on 127.0.0.1 on one of a small fixed range of ports, because a web page cannot be told the port
  and has to probe. (Recalled, not verified: Discord's local RPC server probes ports 6463-6472 and checks Origin
  the same way; Zoom and Spotify's web helpers used the same loopback pattern.)
- One public endpoint says "a Piik App of major version N is here"; one endpoint answers only an approved Origin.
- The App keeps a table origin -> (approved, room-data namespace) in its own SQLite file; the in-memory copy holds
  each origin's revoke signal. Approval happens only on a page of the App's own origin (the site cannot approve
  itself), opened from the site's page; the site page learns the result by asking the approved-only endpoint again.
- The page's control WebSocket is accepted only from an approved Origin; the first message names the person
  (channel, user, credential) and the App starts or reuses one Native endpoint per (site, channel, user).
- The launcher page lists approved sites, bookmarks and the startup choice, and opens a site.
- On platforms where the App has no window (Linux, macOS, Windows `--browser`), a console that shows the launcher
  address and lets the person reopen it and quit.

### Parts the built form adds

| part | files and functions | lines | class | reason |
| --- | --- | ---: | --- | --- |
| Two discovery endpoints (public presence, approved health) | `app.rs` `discovery`, `health`; `discovery.ts`; `app-link.ts` `identity`, `readLauncherAddress` | 90 | needed | The page must tell "no App" from "App present, site not approved" to offer approval; the major-version check gives a mismatched installation a specific outcome. |
| Local Network Access permission query before automatic probing, with the WebView2 "prompt" exception | `discovery.ts` `localPermission`, 41-49 | 25 | needed | An automatic probe must not raise the browser's local-network prompt unbidden ("nothing starts without the person"); the WebView2 exception names a traced platform behaviour in its comment. |
| Session token in `/health` and required again as WebSocket subprotocol | `app.rs` 186, 525, 858, 1213-1220; `app-link.ts` `healthSchema` token and its use | 15 | twice | Origin is already checked on the same upgrade (`upgrade` 1206-1212). A browser cannot forge Origin; a local non-browser process can forge Origin and then read the token from `/health` with that same forged Origin. The token adds no party it stops. Present since the first App commit, no failure named. |
| `Access-Control-Allow-Private-Network` echo | `app.rs` 774-776, 826-831 | 8 | defence | Chrome replaced Private Network Access preflights with the Local Network Access permission (the page already uses it); PNA preflight failures were never enforced for loopback. No current browser needs the header. |
| `X-Frame-Options: DENY` beside CSP `frame-ancestors 'none'` | `app.rs` 840-842 | 3 | twice | CSP frame-ancestors supersedes XFO in every supported browser. |
| In-memory approval map mirroring the `app_site` table, with a revoke signal per origin | `app.rs` `Permission`, `Registry::permission`, `approve` | 60 | needed | Revocation must close live sockets and stop hosts at once (`approve` 1148-1164); the table is the durable copy. |
| `set_startup` re-reads the table to check approval | `app_sites.rs` 207-211 | 5 | twice | The only caller, `app.rs` `startup` 1176, already refused an origin without an in-memory permission. |
| Duplicate-origin pre-query before the upsert | `app_sites.rs` 112-119 | 8 | twice | `UNIQUE(origin)` in the schema states the same fact; mapping the constraint error gives the same 409. |
| `APPROVAL_SCOPE = 2` instead of a boolean | `app_sites.rs` 28-30, 136, 249 | 4 | defence | Exists only to invalidate `allowed = 1` rows of earlier private 3.0 builds (`c26edfcb`); AGENTS.md: private 3.0 carries no migrations. |
| Revoked rows kept with their namespace | `app_sites.rs` `approve` | 10 | needed | A person who revokes and later re-approves a site finds their rooms there again. |
| Bookmarks with live-site verification, quick-tunnel refusal and the "Bookmark changed" re-lock | `app.rs` `save_bookmark`, `verify_launcher_site`, `verify_site` | 85 | (R048) | Already ledger R048; not reported again. |
| Site verification before opening when the App has a window, plus the last-click-wins counter | `app.rs` `open_window` 1063-1075 | 20 | needed | A WebView window that navigates to an unreachable or foreign address strands the person on an error page with no address bar; the counter is needed because verification waits. |
| Site verification before opening when there is no App window | `app.rs` `open_window` 1059-1061 | 4 | defence | The page then does `location.assign(url)` in an ordinary tab (`site-address.ts` 36), where the browser already reports an unreachable or foreign site and Back returns. |
| Approval popup, `postMessage` from the launcher and a focus/visibility re-check, with a three-state de-duplication (`approvalCheck` "focus"/"reported") | `AppConnectionButton.tsx` `verifyApproval`, `onMessage`, `onFocus` 161-237 | 45 | needed (about 15 lines twice) | The message carries the approval; focus is needed to notice a popup closed without approving. The de-duplication exists because both signals run the same health probe; a focus that only checks `popup.closed` and leaves approval to the message removes it. |
| Automatic reconnection for a page that was activated before (local and session storage, storage events) | `app-launch.ts`, `AppConnectionButton.tsx` 71-119 | 80 | needed | This is "later reconnect" in the job; the stored flag is intent, the health probe is the proof. |
| Android wake path (`piik://app` intent, "waking" state) | `AppConnectionButton.tsx` 268-278, 364-366 | 20 | needed | Android may have stopped the App service; nothing else starts it from a page. |
| "Open in App" from a Browser page (`windowNavigation`, `OpenInClient`) | `discovery.ts` `navigation`, `OpenInClient.tsx`, `app.rs` `WindowNavigation` | 100 | needed | A Browser visitor with the Windows App can move to the App window; visual-language records the Manage-sites and site-switch flow. |
| Launcher state polling, 750 ms while starting, 5 s while a temporary address exists, and on focus, with stale-read suppression | `AppLauncherPage.tsx` 122-201 | 80 | needed | The App has no push channel to the launcher page; another launcher can change the address. |
| Startup site (open a site, or the App's own site, at App start) | `app_sites.rs` `StartupIntent`, `app.rs` `startup`, `serve_owned` 500-541 | 60 | needed | A person who always visits one site gets there without a step. |
| Interactive terminal: O (launcher), S (site), D (report), Q (quit), 1 s redraw on change | `app_terminal.rs`, `app.rs` 581-699 | 380 | needed | On Linux, macOS and Windows `--browser` the terminal is the App's only presence; D is the only report route when no browser can open (`98ee12d8`, `a71d3db1`). |
| Terminal "R + Enter" refresh | `app_terminal.rs` 64, 73, 264; `app.rs` 645-659 | 20 | twice | The loop already redraws every second when the view changes (`app.rs` 621-623); R forces a reprint of an unchanged view. |
| Fixed numbers and one-at-a-time rules | see table | | | |

### Fixed numbers, queues, one-at-a-time rules and timers (not already in the ledger)

| constant or rule | where | what it limits for a person | what forces it |
| --- | --- | --- | --- |
| Discovery ports 39721..=39730 (ten) | `app.rs` `listen`; `discovery-ports.ts` | At most ten Apps (profiles) discoverable on one computer | A page cannot be told the port, so some fixed range is forced; ten: nothing found (Discord also uses ten, recalled) |
| `IO_TIMEOUT` 5 s: hello deadline, every control write, `verify_site` | `app.rs` 71, 1268, 1766, 1027 | A slow site fails bookmark/open as "unavailable"; a page that takes 5 s to say hello is closed | nothing found |
| `MAX_REQUEST_BYTES` 256 KiB for every launcher request and control frame | `app.rs` 73, 578, 1222 | Nothing a person sends today reaches it | nothing found (`APP_REQUEST_BYTES` repeats it in `app-link.ts` 32) |
| Origin longer than 4,096 or bookmark name longer than 40 UTF-16 units refused | `app.rs` 960 | A bookmark name of 41 characters | 40: mirrors the input's maxLength, nothing outside; 4,096: nothing found |
| Host command queue 64 | `app.rs` 323 | Senders wait; nothing refused | nothing found (harmless, a bounded mpsc that awaits) |
| Control request id 1..256 bytes | `app.rs` 1238 | Nothing for a person | protocol boundary, page-generated UUIDs |
| Terminal typed line capped at 32 characters, extra characters dropped silently | `app_terminal.rs` 130 | A mistyped long line loses characters | nothing found |
| Terminal command queue 8 with `try_send`, a ninth unread command dropped | `app_terminal.rs` 110, 136 | Rapid key presses can be lost | nothing found |
| A second launcher or site key press ignored while the OS is still opening the browser | `app.rs` 634 | The press does nothing | nothing found (R057 family) |
| One report export at a time from the terminal | `app.rs` 630 | A second D is ignored | nothing found (R068 family) |
| One App per data directory (file lock) | `app.rs` `lock_directory` | A second start on the same profile fails | SQLite and room-host single-writer: forced |
| Launcher poll 750 ms / 5 s | `AppLauncherPage.tsx` 129, 135, 150 | How soon the page shows a change | nothing found for the values; polling itself is forced |

Cited, not reported again: R048 (bookmarks need the site online, refuse tunnel addresses), R062
(`deny_unknown_fields` on `SaveBookmark`, `OpenWindow`, `Approval`, `Startup`), R085 (single slots and fixed
deadlines on the App link), R054 (full control queue closes the socket), R041 (unreadable startup or publication
record silently treated as absent).

### Removals
- **Token subprotocol (twice).** Drop `App.token`, the `token` field of `/health`, the subprotocol check in
  `upgrade` and the client's token use; keep the approved-Origin check. No outcome changes for a person. Risk:
  none found, since the token is obtainable by exactly the parties the Origin check already admits. About 15 lines
  leave across Rust and TypeScript, none added.
- **PNA header and XFO (defence, twice).** Delete the two header blocks. No outcome changes. About 11 lines leave.
- **`set_startup` re-check and bookmark duplicate pre-query (twice).** Delete the re-check; map the UNIQUE
  violation to `Ok(false)`. About 13 lines leave, 3 added.
- **`APPROVAL_SCOPE` (defence).** Store a boolean; old private-build rows read as not approved, which is what the
  scope already does. About 4 lines leave.
- **Verification in the no-window open (defence).** Return `{"opened":false}` at once. A person without an App
  window sees the browser's own error instead of the launcher's "not a Piik site". 4 lines leave.
- **Approval de-duplication (twice, partial).** On focus, only check `popup.closed`; run the health probe on the
  message. About 15 lines leave.
- **Terminal R (twice).** Remove the command, its line in the view and its branch. About 20 lines leave.

### Verdict
`as_needed`, with about 70 removable lines of about 3,100 judged (about 2 per cent). Confidence: medium-high for the
parts listed. Not checked: `SiteManagement.tsx` and `LauncherWorkspace.tsx` line by line; `app_console.rs` beyond its
role; whether WebView2's Local Network Access state is still reported as "prompt" in current runtimes.

---

## 18. Native windows, popouts and overlay

**Scope as judged.** `app_windows.rs` (about 1,250 production lines, without its tests and the page-player
routing), `app_windows/{caption 275, popup 65, window_loop 72, activity 88, console 70, tray 227, permission 423,
download 230, receipt 140, reveal 132}`, `app_macos.rs` (172), Android shell (`MainActivity` and siblings 859 Java,
`channel-android` 248 Rust, read `MainActivity` only), page `ui/native-window.ts` (115), `native-window-caption.html`
(103), `native-permission.html` (106), `window-controls.json` (100), `ui/panel-window.ts` (155),
`ChannelRoomTool.tsx` (115), `voice-overlay.ts` (17), the native branches of `lib/download.ts` and
`channel/attachments.ts` (about 120). About 5,000 lines. `page.rs`, `page_media.rs` and `watch_mount.rs` belong to
mechanism 49 and are not judged.

### The job
A person on Windows uses Piik in its own App window instead of a browser tab, and can pull the room's conversation,
people and voice controls out into a small separate window (also a translucent click-through overlay over a game)
while working elsewhere; camera and microphone are asked for with the site's name shown; closing the window to the
tray keeps their rooms hosted. On macOS and Android the App has the minimum native presence the platform needs
(Quit and Dock reopen; a foreground service and the screen-capture permission activity).

### The simplest form that does that job
- One decorated native window holding the shared page in the system WebView (WebView2), with an allow-list so only
  the launcher and the chosen site load in it and every other link opens in the default browser; the window's own
  title bar, the OS fullscreen and size rules.
- Pop-outs use the Browser's own Document Picture-in-Picture call; in WebView2 the host turns that new-window
  request into a native popup window holding the same document.
- Camera and microphone: the WebView's default prompt, or a host prompt where the default does not show.
- macOS: an NSApplication with Quit and reopen-to-launcher. Android: an activity that starts the service and the
  MediaProjection picker.

### Parts the built form adds

| part | files and functions | lines | class | reason |
| --- | --- | ---: | --- | --- |
| Frameless window with a separately trusted caption WebView, page-reported caption slot, drag/maximize/system-menu messages, drag regions disabled | `caption.rs`; `native-window-caption.html`; `window-controls.json`; `app_windows.rs` `ContentMessage`, `position_caption`, `disable_drag_regions`; `native-window.ts` | 650 | plan | visual-language.md 192-198: "The native window owns the outer application frame... separately trusted window controls"; the Manage-sites star sits in the caption. Disabling drag regions fixes a measured 200-500 ms window-thread stall (comment at `app_windows.rs` 161). |
| Workspace origin allow-list with in-place room navigation and a pending-origin commit | `app_windows.rs` `WorkspaceOrigins`, `workspace_navigation` | 110 | needed | The window gives the loaded page `window.ipc` and native capabilities; a foreign page must not get them. In-place room navigation keeps the document (and its App link) across room switches. |
| Native popup per `window.open`, own caption, theme and title sync | `app_windows.rs` `PopupWindow`, new-window handler 737-758, `PopupAppearance`, `PopupTitle` | 170 | needed | WebView2 hands Document PiP and site popups to the host; without it the pop-out does not open in the App. |
| Voice overlay: pinned (click-through, 80 per cent opacity, always on top), editing, panel geometry saved and restored | `app_windows.rs` `set_overlay_mode`; `popup.rs`; `ChannelRoomTool.tsx`; `voice-overlay.ts` | 140 | plan | visual-language.md 283-290 records the compact voice overlay, pinning, translucency and click-through. |
| Overlay authorization checked in seven places | `popup.rs` `overlay_script` 55-59; `app_windows.rs` 1306-1330 | 12 of them twice | twice (partial) | Token match, `overlay_document(source)` and `overlay_document(main url)` (same fact read twice), document generation and `child.overlay_document == document` (same fact twice), `.c3-room-tool` present (a CSS class as a security check; Rust deserialisation of `Mode` already refuses other modes). |
| Native-ready handshake for pop-outs | `panel-window.ts` `nativeReady`, `declareNative` | 30 | needed | The comment names a real race: host injection can finish after the PiP promise resolves. |
| Trusted camera/microphone prompt with deferral, batching of identical requests, document-generation check | `permission.rs` (except below); `native-permission.html`; loop 1414-1470 | 430 | needed | Traced: research `cross-platform-client-runtime.md` (`7f30b707`) records that the default microphone request stayed pending with no visible prompt in the tested runtime. |
| Re-read of the saved grant from the WebView profile before prompting a queued request | `permission.rs` `saved_state`, `profile_read`, the clearing in `reset` 70-73; loop 1445-1455 | 65 | unobserved | Guards a second window of the same origin saving a grant while this request waited. WebView2 already reported DEFAULT at request time (236) and identical requests of one window are batched (195). No record or trace of the case; its cost without the part is one more prompt. |
| Reset of a site's saved camera/microphone grants from the launcher | `permission.rs` `reset`; `app.rs` `reset_website_permissions` | 60 | needed | The App window has no browser settings page; this is the only way a person withdraws a grant. |
| Download observation: started, progress, saved, cancelled, failed reported to the requesting link | `download.rs` `install` (beyond `SetHandled(false)`), `observe`, `Observation`, `report`; `lib/download.ts` native branch | 200 | twice | The WebView2 download flyout is kept visible on purpose (`download.rs` 51) and shows the same progress and result. The Browser path works without any of it (`"dispatched"`). |
| Saved-file receipts and "Show in folder" from the conversation, through a trusted prompt | `receipt.rs`; `reveal.rs`; `download.rs` `observe_marked`, `MARKED_ATTACHMENT`; loop 996-1010; `attachments.ts` `revealSavedCopy`, saved receipts in the room store | 450 | twice | The platform's download flyout offers Show in folder for the session, and Explorer's Downloads folder always does (recalled for the flyout, not verified on this runtime). No plan records the conversation-side reveal (`07d1e62b` names no failure). |
| Window-loop lateness probe | `window_loop.rs`; `ServiceEvent::WindowLoopProbe`; `Core::start` 324-331 | 110 | unobserved | A developer probe (`PIIK_DIAGNOSTIC_PROBES=1`) for the drag-region stall, which `disable_drag_regions` has fixed; nothing reads it in normal use. |
| Tray icon, hide to tray, Explorer restart re-install | `tray.rs`; loop 1110-1146 | 270 | plan | TODO "Desktop background presentation" verifies tray use during sharing and voice. |
| Foreground activity projected into each document | `activity.rs` | 88 | needed | Research `cross-platform-client-runtime.md` 80-86: WebView document focus does not prove the window is active; attended remote input and read markers need it. |
| Manage-sites popup and appearance push to it | `app_windows.rs` `OpenBookmarks`, `follow_main_appearance`; `native-window.ts` `nativeBookmarkWindow` | 70 | plan | visual-language.md 198-203. |
| Initial fit to the monitor work area, DPI-correct minimum size, borderless fullscreen | `fit_initial_window`, `set_minimum_client_size`, `Fullscreen` | 75 | needed | A first window larger than a small monitor, or content cut by the shadow inset, is a real defect on laptops. |
| Console attach and the fallback terminal when WebView2 cannot start | `console.rs`; `run_window` 932-939 | 85 | needed | A machine without a working WebView2 still runs the App through the browser. |
| Service thread with ordered stop and session checkpoint | `Core`, `with_session` | 90 | needed | The window must close only after the service has retired its hosts. |
| macOS shell | `app_macos.rs` | 172 | needed | Without an NSApplication there is no Quit menu or Dock reopen; the direct-CLI case is left untouched. |
| Android activity | `MainActivity.java` | 224 | needed | Android allows screen capture only through MediaProjection from an activity, and the service must be foreground. |

### Fixed numbers, queues, one-at-a-time rules and timers (not already in the ledger)

| constant or rule | where | what it limits for a person | what forces it |
| --- | --- | --- | --- |
| One trusted prompt at a time; a reveal asked while any prompt is open is answered "cancelled" without asking | `app_windows.rs` 999-1001 | The person's Show in folder silently does nothing while a camera prompt is up | nothing found (media requests queue instead) |
| Pinned overlay opacity 204/255 | `app_windows.rs` 628 | Overlay translucency | design choice; nothing outside |
| Overlay size 304 x 216, panel 420 x 560, popup default 720 x 760, Manage-sites 520 x 400, main 1120 x 760, minimum 520 x 360 | `app_windows.rs` 619, 685, 874, 1270; `popup.rs` 17; `panel-window.ts` 11 | Starting sizes only; all resizable except the minimum | nothing found; presentation defaults |
| Up to 4,096 download receipts kept per device | `receipt.rs` 19 | The 4,097th oldest save loses Show in folder | nothing found |
| A receipt matches only if volume, file id, creation, modification time and size are all unchanged; reparse points refused | `receipt.rs` `stamp` | Show in folder refuses an edited or cloud-placeholder file | nothing found (the C43 ledger called it a restriction; not in the restriction ledger) |
| Window-loop probe every 16 ms, report every second | `window_loop.rs` 11-12 | Developers only | nothing found; goes with the probe |

Cited, not reported again: R087 (website windows deny popups, userinfo links and all permissions other than camera
and microphone), R055 (Windows-only overlay and build-number gates), R041 (window and tray failures written to a
console the windowed App does not have), R062 (`deny_unknown_fields` on `popup::Message` and `Overlay`).

### Removals
- **Saved-file receipts and conversation reveal (twice).** Delete `receipt.rs`, `reveal.rs`, the marked-attachment
  lookup, the `Reveal` prompt action and its loop branch, the page's `revealSavedCopy`, receipt storage and the
  reveal button. The flyout's Show in folder stays. What a person notices: after the flyout entry is gone (for
  example after an App restart), the conversation card no longer offers Show in folder; Explorer's Downloads
  folder does. Risk: none to data. About 450 lines leave, none added. This is a product feature, so the owner may
  prefer to keep it.
- **Download observation (twice).** Keep `SetHandled(false)`; drop `observe` and the page's native outcome
  branch, so the App behaves as the Browser does ("dispatched"). What a person notices: the attachment card no
  longer shows its own save progress; the WebView2 flyout shows it. About 200 lines leave. If the reveal stays, the
  saved event that carries the receipt has to stay with it, so these two go together or not at all.
- **Window-loop probe (unobserved).** Delete the module, its event and the `has_window` branch. Nothing for a
  person. About 110 lines leave.
- **Saved-grant re-read (unobserved).** Prompt for every DEFAULT request after batching. In the rare race a
  person answers one more prompt. About 65 lines leave.
- **Repeated overlay checks (twice).** Keep the token, one document-generation check, one origin check and the
  `about:blank` check; drop the second origin read, the second generation comparison and the CSS-class check. About
  12 lines leave.

### Verdict
`over_built`, about 17 per cent removable (about 840 of about 5,000 lines), of which about 650 are the download
observation and reveal pair; without that pair the share is about 4 per cent. Confidence: medium; low on whether the
WebView2 flyout offers Show in folder on the runtime the App ships with (recalled, not run). Not checked: the
Android Java files other than `MainActivity`, `NativeRuntime` and the Rust `channel-android` crate; `tray.rs` line
by line; whether the caption could be simplified inside its recorded plan.

---

## 19. Public invitations and local HTTPS

**Scope as judged.** `app_domain.rs` (about 730 production lines; its restore branch belongs to Archives and is
not judged), `app_tunnel.rs` (about 580 production lines), `web.rs` `LanHttps` and `lan_addresses` (about 60),
`mobile/cloudflared/` (210 plus README), the launcher's address controls in `AppLauncherPage.tsx` (judged under 17)
and `LauncherForm.tsx` (292, not read line by line). About 1,870 lines. `app_stun.rs` is assigned to mechanism 21.

### The job
A person hosting from home starts their site from the App and gets an address friends can open in a browser with
no setup on either side: a free public link that works through NAT, or a link on the home network that the
browser accepts as a secure page (so screen sharing and microphones work), or the person's own public address. If
the public link dies, local rooms keep running and the person can ask for a new link.

### The simplest form that does that job
- Link mode: spawn `cloudflared tunnel --url http://127.0.0.1:PORT`, read its output for the `trycloudflare.com`
  origin and the "Registered tunnel connection" line, then publish the origin as the site's invitation; when the
  child exits, the invitation becomes unavailable; a "new address" action spawns a fresh child. cloudflared owns
  reconnection (recorded, `cross-platform-client-runtime.md` 120-126).
- Local mode: bind HTTPS on the chosen LAN address with a freshly generated self-signed certificate and show its
  fingerprint, because browsers allow capture only in a secure context.
- External mode: take the person's HTTPS origin as the invitation.
- Remember the last mode so the next start is one press.

### Parts the built form adds

| part | files and functions | lines | class | reason |
| --- | --- | ---: | --- | --- |
| Publication record, one-press reopen, App-start of the own site | `app_domain.rs` `Publication`, `reopen`, `begin_published`; `app_sites.rs` `set_started` | 90 | needed | The person starts the site the same way each time; R065 already covers its fixed-once behaviour. |
| Site outlives its carrier; address states Acquiring / Published / Unavailable; Replace, Cancel, Check requests with a "taken" acknowledgement | `app_tunnel.rs` `Link`, `Carrier`, `replace`, `cancel`, `checked`; `app_domain.rs` `AddressRequest`, `ask`, `change_address`, `check_address`, run-loop arms | 230 | plan | TODO "Packaged App public invitation acceptance" verifies replacement and that the local room continues; Cancel is the only way to stop an acquisition now that no clock ends it (R080). |
| Reachability probe of the new public name before giving it out, then published as reachable or not | `app_tunnel.rs` `acquire` 262-291, `HEALTH_CHECK_WINDOW`, `PROBE_INTERVAL`; `public_probe` | 45 | plan | Research record 115-123: Cloudflare answers HTTP 1033 until a connector is healthy; the record specifies this window and that silence is a report, not a failure. |
| Hosts of a retired invitation origin stopped on address change | `app_domain.rs` `publish` 313-324 | 15 | needed | Those hosts were bound to pages of an address that no longer exists. |
| Console line only when the address state really changed | `app_domain.rs` `publish` 326-330 | 5 | needed | Avoids a terminal line per Check. |
| Allocation and registration stage classifier, exit status and a 1 s output drain after exit | `app_tunnel.rs` `Progress`, `Progress::allocation`, `Ended`, `EXIT_OUTPUT_GRACE`, `supervise` exit branch | 90 | plan | Research record 108-113: "App diagnostics record the observed allocation or edge-registration stage and a provider rejection's HTTP status", because the exit code alone does not identify the cause. |
| Explicit temporary `--config`, stripped `TUNNEL_*` environment, `--protocol auto --max-edge-addr-retries 0`, Windows job object | `app_tunnel.rs` `start`, `TemporaryConfig` | 70 | needed | A user's own cloudflared configuration or `TUNNEL_*` variables would take over the quick tunnel; the protocol arguments are traced (UDP sunk: 30 s failure before, about 11 s success after, record 93-100); the job ends the child with the App. |
| Hand-written cancel-safe line reader with a 64 KiB cap | `app_tunnel.rs` `log_line`, `MAX_LOG_LINE`, the two line buffers in `supervise` | 40 | twice | tokio's `AsyncBufReadExt::lines` / `Lines::next_line` is documented cancel safe and keeps the partial line (recalled from docs.rs). The cap guards the App's own child, and tripping it would tear down a working tunnel. Present since `63387253`, no failure named. |
| `try_wait` re-check before reporting ready | `app_tunnel.rs` 492-496 | 5 | defence | The `child.wait()` select arm already ends the task on exit, and the caller sees it through `wait()`. |
| LAN HTTPS with an ephemeral self-signed certificate and its SHA-256 fingerprint shown | `web.rs` `LanHttps`; `app_domain.rs` `Ready.local_certificate`, `local_https` | 80 | needed | Browsers allow `getDisplayMedia` and `getUserMedia` only in a secure context; the fingerprint lets a friend check the certificate they click through ("honest about what can be seen"). |
| Android resolver adapter for cloudflared | `mobile/cloudflared/android_dns.go` | 157 | needed | Go's own DNS client has no resolver configuration on Android; Android's `android_res_nsend` keeps the device's DNS, VPN and Private DNS. |
| Android-only QUIC dial-failure fallback patch and its test | `mobile/cloudflared/edge-fallback.patch`, `fallback_test.go`, the build hook | 55 | unobserved | The research record traces the UDP-sunk failure on desktop and fixes it with arguments alone; the desktop ships the official binary without this patch. No Android failure is recorded that the arguments do not cover. Low confidence: the patch may cover a dial error the arguments do not. |

### Fixed numbers, queues, one-at-a-time rules and timers (not already in the ledger)

| constant or rule | where | what it limits for a person | what forces it |
| --- | --- | --- | --- |
| `HEALTH_CHECK_WINDOW` 30 s | `app_tunnel.rs` 21 | A name that answers after 30 s is labelled unconfirmed (still given out) | The probe is recorded (HTTP 1033); the 30 s value: nothing found. Note: a new 30 s clock after R080's tunnel clock was removed, but this one fails nothing |
| `PROBE_INTERVAL` 1 s | `app_tunnel.rs` 25 | How soon a new name is seen as reachable | nothing found |
| `EXIT_OUTPUT_GRACE` 1 s | `app_tunnel.rs` 23 | Diagnostics of a crashed child may be cut | The comment's reason (a descendant may hold the pipe open) forces a bound; 1 s: nothing found |
| `MAX_LOG_LINE` 64 KiB, exceeding it ends the tunnel | `app_tunnel.rs` 26, 527 | A long cloudflared log line would drop a working link | nothing found |
| `verify_site` 5 s per probe attempt (`IO_TIMEOUT`) | `app.rs` 1027 via `public_probe` | Bounded inside the 30 s window | nothing found |
| Address request queue 4 | `app_domain.rs` 424 | Senders wait; nothing refused | nothing found (harmless) |
| `DEFAULT_SITE_PORT` 8787 | `app_domain.rs` 18 | First start's port; the person can change it | a default is forced; the value: nothing found |
| The page's address request gives up after 20 s | `AppLauncherPage.tsx` 292 | A Replace whose acknowledgement takes 20 s is shown as failed while it continues | nothing found |
| One launch at a time; a running or starting site is reused | `app_domain.rs` `begin_probing` 416-449 | A second Start joins the first | One site per App: forced by the one local namespace |

Cited, not reported again: R048 (temporary addresses refused as bookmarks), R065 (site startup and publication
fixed once or stop together), R080 (fixed deadlines; the tunnel's startup clock is gone), R062
(`deny_unknown_fields` on the launch request).

### Removals
- **Custom line reader (twice).** Replace `log_line`, the two partial-line buffers and `MAX_LOG_LINE` with
  `BufReader::lines()` and `next_line()` in the same `select!`. No outcome changes; an over-long child line no
  longer ends the tunnel. About 35 lines leave, 4 added.
- **`try_wait` re-check (defence).** Send ready on registration; the exit arm reports a later exit. About 5 lines.
- **Android edge-fallback patch (unobserved, low confidence).** Rely on the desktop's arguments on Android as well;
  remove the patch, its test and the build step that applies it. Risk: if Android shows the dial error the patch
  names, a person on a UDP-blocked network waits until they cancel. Measure first on the packaged Android build.
  About 55 lines leave.

### Verdict
`as_needed`, with about 95 removable lines of about 1,870 (about 5 per cent). Confidence: medium-high on the
desktop path, low on the Android patch. Not checked: `LauncherForm.tsx` line by line; the build script that
applies the Android overlay; whether `Lines::next_line` cancel safety holds for the tokio version pinned here.
