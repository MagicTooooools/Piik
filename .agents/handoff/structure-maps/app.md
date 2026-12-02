## 1. Size

prototype/channel-server/src/app.rs has **5,492 physical lines**. The two largest functions are `connection`, which owns one control WebSocket, and `serve_owned`, which owns the App service. Together they occupy 1,426 lines.

| Physical extent | Lines | Location |
|---|---:|---|
| Main source region, including declarations, comments and separators | 3,115 | app.rs:1–3115 |
| Test-only field and catalog-reader instrumentation inside that region | 9 | app.rs:179–180,209–210,212–216 |
| **Production portion of main region** | **3,106** | app.rs:1–3115 |
| Inline `lifecycle_tests`, including its attribute | 1,920 | app.rs:3116–5035 |
| Inline capture-feature `tests`, including its attribute | 335 | app.rs:5037–5371 |
| Inline `page_contract_tests`, including its attribute | 36 | app.rs:5372–5407 |
| Standalone test, including attributes | 84 | app.rs:5409–5492 |
| **Test-only lines**, including the nine embedded lines | **2,384** | app.rs:179,209,212,3116,5037,5372,5409 |
| Blank lines between test items | 2 | app.rs:5036,5408 |

**Job sizes.** These are inclusive physical-line assignments. Each production line appears once. Common imports and service assembly count toward service. Shared wire declarations and the outer socket loop count toward control. Branches inside `connection` count toward the job they perform. Subsequent ranges in a cell use the same filename.

| Job | Lines | Assigned source |
|---|---:|---|
| App service and terminal | 420 | app.rs:1–87,102–113,183–197,384–410,428–706 |
| Launcher and window | 264 | app.rs:88–101,143–155,874–1110 |
| Site access and startup permission | 316 | app.rs:114–125,156–170,707–873,1111–1232 |
| Persistent room host and room requests | 239 | app.rs:126–142,262–383,411–427,2021,2093–2102,2433–2490,2955–2968 |
| Capture catalogs and preview | 148 | app.rs:171–178,181–182,198–208,211,217–235,252–261,1807–1809,1843,2084–2092,2124–2130,2491–2529,2969–3006 |
| Page control and media reads | 156 | app.rs:236–244,1758–1763,1847,1857–1860,2295–2430 |
| WebSocket control and voice shortcuts | 315 | app.rs:245–251,1233–1271,1298–1304,1310–1440,1731–1757,1764–1793,1803,1805–1806,1844,1846,1848–1856,2022,2119–2123,2226–2235,2431–2432,2902–2943 |
| Publication capture, settings and input | 878 | app.rs:1272–1297,1305–1309,1441–1550,1575–1628,1713–1730,1794–1802,1804,1845,2023–2083,2103–2118,2131–2225,2530–2632,2643–2901,2944–2954,3007–3115 |
| External screen input | 370 | app.rs:1551–1574,1629–1712,1810–1842,1861–2020,2236–2294,2633–2642 |

| Longest production functions, signature through closing brace | Lines | Location |
|---|---:|---|
| `connection` | 1,202 | app.rs:1731–2932 |
| `serve_owned` | 224 | app.rs:482–705 |
| `access` | 137 | app.rs:714–850 |
| `App::ensure_host` | 88 | app.rs:287–374 |
| `approve` | 52 | app.rs:1117–1168 |
| `save_bookmark` | 49 | app.rs:953–1001 |
| `launcher_state` | 42 | app.rs:874–915 |
| `open_window` | 36 | app.rs:1048–1083 |
| `prepare_capture` | 35 | app.rs:3007–3041 |
| `upgrade` and `capture_targets`, tied for tenth | 32 each | app.rs:1201–1232,2974–3005 |

## 2. State

Reader counts below are distinct named production functions **in `app.rs`**. A closure counts with its enclosing function. A field read through destructuring counts. Cloning, testing or passing a field counts as a read. Merely initializing or overwriting it does not. `SHARED` marks mutable state written across the jobs above, including interior state such as a watch value. Construction sites are given separately from later writers. Dropping a cloned handle releases that reference only.

| State and fact held | Creation → retirement | Later writers | Readers | Source |
|---|---|---|---:|---|
| `WindowNavigation.latest`, selection sequence | `new(0)` → navigation drop | `open_window` increments before verification | 1 | app.rs:91–99,1063–1075 |
| `WindowNavigation.dispatch`, shell callback | `new` → navigation drop | found none | 1 | app.rs:93–99,1076 |
| `Config.data_root`, `assets`, profile and web roots | Shell constructs `Config` → last App owner drops | found none | 3, 1 | app.rs:102–104,340–346,469–471,499,513–516,631. Example constructor `channel-android/src/lib.rs:70` |
| `open_browser`, `terminal_notice`, startup presentation | Same | found none | 1, 1 | app.rs:105–107,505–507,582–595 |
| `page_player`, `website_permission_reset`, `window_navigation`, shell capabilities | Same | found none for the three slots | 3, 2, 4 | app.rs:108–110,506,854–862,929–930,1059,1089,1760 |
| `cloudflared`, `ice_servers`, hosted-site inputs | Same | found none | 0, 0 here. Hosted runner reads both | app.rs:111–112. app_domain.rs:515,593 |
| `App.config`, `port`, `token`, configuration, actual port, random control credential | `serve_owned` → last `Arc<App>` | found none | 8, 9, 2 | app.rs:183–186,517–525,853–860,1213 |
| `host_creation`, host-creation exclusion lock | `serve_owned` → App drop | Lock acquired by `ensure_host`. Hosted runner takes write side | 1 | app.rs:187,302,526. app_domain.rs:650 |
| `registry`, mutex around site and host records | `serve_owned` → App drop | Slot replacement found none. Contents below | 14 | app.rs:188,303,378,387,527–532,745,926,948,963,1003,1016,1069,1106,1124,1175,1209 |
| `closing`, service shutdown watch | `serve_owned(false)` → last sender | `serve_owned`, `shutdown` | 3 observe the value or subscribe | app.rs:189,304,385,533,610–619,628,651,1225 |
| `launch`, current owned-site launch | `serve_owned(None)` → `shutdown.take()` and `close` | `shutdown`, `begin_probing` in hosted module | 1 | app.rs:190,406–407,534. app_domain.rs:412,440 |
| `desktop`, native desktop controller | `serve_owned` → revoke then close | `serve_owned`, `shutdown` invoke controller methods | 4 | app.rs:191,337,405,518,603,620,2887 |
| `voice_shortcuts`, `external_inputs`, process-wide registration owners | `serve_owned` → App drop | `connection` obtains a voice connection and issues permits through these owners | 1 each | app.rs:192–193,519,522,1793,1872 |
| `capture_targets`, `capture_microphones`, per-kind reader | `serve_owned` → App drop | `CaptureTargetReader::read` changes each reader’s `active` | 1 each | app.rs:194–195,199–219,520–521,2491–2496 |
| `CaptureTargetReader.active`, weak pointer to in-flight result sender | default empty → overwritten on next read or reader drop. Strong sender expires at worker exit | `CaptureTargetReader::read` | 1 | app.rs:177–179,199–221 |
| `Registry.sites`, durable site settings handle **SHARED** | `Sites::open` → registry drop. Stored records outlive handle | `save_bookmark`, `delete_bookmark`, `approve`, `startup` call store mutators | 6 use field | app.rs:157,499,528,875,950,963–999,1003–1009,1139–1142,1193–1196 |
| `approvals`, origin → permission | `serve_owned` loads saved approvals → remove on denial or registry drop | `approve` | 4 | app.rs:158,168,388,508–512,900,1143–1151 |
| `hosts`, `(site,channel,user)` → host **SHARED** | `serve_owned` initializes empty → joined removal, shutdown drain or hosted retirement | `ensure_host`, `join_host`, `shutdown`. External `publish`, `run` also remove | 4 | app.rs:159,310–373,379–394,530,1152. app_domain.rs:317–322,653–659,686–698 |
| `local`, running owned site | `serve_owned(None)` → hosted `run` installs and clears | `run` in hosted module | 7 | app.rs:160,164,391,531,877,1016,1069,1125,1184. app_domain.rs:571,686 |
| `LocalSite.origin`, `domain`, `mode`, `permission`, local address, invitation owner, publication mode, admission handle | Hosted `run` constructs all → clears `local` | Field replacements found none. `publish` changes the domain invitation | 5, 1, 3, 2 | app.rs:143–153,163–169,391,885–912,1016–1018,1069–1071,1125–1138,1184–1189. app_domain.rs:310,571–576,686 |
| `Permission.data_id`, site’s room-storage namespace | `Permission::new` → last permission reference | found none | 1 | app.rs:114–123,340–346 |
| `Permission.revoked`, revocation watch **SHARED** | `Permission::new(false)` → last sender | `approve`, `shutdown`, hosted `run` | 1 subscribes | app.rs:116–123,389–393,1150,1226. app_domain.rs:687 |
| `Host.preparation`, `credential`, `commands`, `ready`, observation, identity check, command sender, admission observation | `ensure_host` → host removal or drain. Returned clones can survive removal | Field replacements found none. `run_host` receives sending/receiving counterparts | 1 each | app.rs:127–131,318–350,360–373 |
| `Host.stop`, host-stop watch **SHARED** | `ensure_host(false)` → last sender | `approve`, `stop_hosts` | 1 inspects value | app.rs:132,310,325,357,413,1155 |
| `Host.task`, shared join completion | `ensure_host` wraps join → removal/drain and last clone | found none | 5 | app.rs:133–139,313,368,377–380,416,1156 |
| `Capture.active`, selected source **SHARED** | Default empty per publication → replacement, end, stop, page retirement or disconnect | `connection`, `retire_producer`. `connection` also mutates selected lease on rebound | 4 | app.rs:1443–1445,1537–1548,1559–1563,1578–1580,2026–2039,2053–2059,2105–2112,2177–2189 |
| `Capture.pending`, candidate plus abort owner **SHARED** | `prepare` creates → cancel, failure, commitment, rebound, retirement or disconnect | `prepare`, `connection`, `cancel_external_input`, `retire_producer`. `install_prepared` writes its phase | 9 | app.rs:1288–1292,1445,1532–1548,1565,1587–1596,1601–1609,1621–1625,1691–1693,1863,2027,2197–2201,2646 |
| `Capture.audio`, publication mixer | Default empty → replacement, external commit or capture drop | `install_prepared`, `connection` | 3 | app.rs:1446,1605–1607,1615–1619,2073–2080,2188,2763 |
| `Capture.audio_settings`, desired mixer settings | Default at entry → capture drop | `prepare`, `configure_audio` | 2 | app.rs:1447,1588–1590,1610,1619,1918,2259 |
| `PendingCapture.kind`, native/external | `prepare` → pending drop | found none | 2 | app.rs:1496–1499,1592–1596,1691,2136,2199,2646 |
| `PendingCapture.request`, current abort handle **SHARED** | `prepare` → replacement or `PendingCapture::drop` | `connection` replaces for external readiness and commit | 2 | app.rs:1498,1591–1596,1714–1716,1944–1947,2602–2608 |
| `PendingCapture.phase`, preparing / waiting for generation / prepared lease / committing generation **SHARED** | `prepare` → replace on transition or pending drop | `install_prepared`, `connection` | 4 inspect it | app.rs:1499–1521,1535,1567,1625,1947,1989,2013,2137,2593–2606,2628–2630 |
| `SourceLease` payload, native `CaptureLease` or `ExternalLease` | Installed on preparation/readiness → moved into commit and active slot or dropped | `connection`, `commit_capture` update native payload. Native lease methods also mutate it | Six `SourceLease` accessors plus `connection`, `commit_capture` directly distinguish variants | app.rs:1449–1489,1625,1989,2028–2033,2155–2189,3066–3069 |
| Short-lived request records | Deserialization → request completion or move into pending operation | Field replacement found none | `SaveBookmark.{id,origin,name}` 1 each, `OpenWindow.url` 1, `Approval.{site,allowed}` 1 each, `Startup.site` 2, `Request.{id,operation}` 2 each | app.rs:939–943,1045–1047,1113–1117,1171–1175,1233–1261,1299–1303,1769–1789,2228–2236 |
| `Operation` payload and `CaptureResult` payload | Wire decode or preparation/commit result → consuming match | Construction or move only | Wire fields consumed by `connection`. `control_request` also inspects `Unknown` and wraps page operations. `connection` consumes `Prepared.{lease,codec}` and `Committed(lease)` | app.rs:1246–1257,1316–1440,1524–1530,2148–2194,3037–3040 |

**Locals retained by loops and their futures.** Each row names the declaring function. It is the sole direct reader/writer of its local bindings unless another function is named. The enqueue and completion lines distinguish the writers inside `connection`. `connection`’s processor scope ends at 2921, including when reading, revocation or shutdown wins the outer select.

| Function and local state | Creation → updates and retirement | Source |
|---|---|---|
| `hello`: `commands`, `ready`, `preparation` | Returned by `ensure_host`. `hello` repeatedly borrows and awaits `ready`, returns the other two on admission, drops them on failure | app.rs:272–284 |
| `ensure_host`: `key`, `creation`, `registry`, `task`, then `_creation` | Key survives joins. Each iteration acquires both guards, drops them before `join_host`, or carries both beyond the loop until returning | app.rs:300–317,372–374 |
| `verify_site`: `client`, `response`, `expected` | GET creates response. `chunk` advances it, `strip_prefix` advances marker remainder. Return/error drops all | app.rs:1025–1041 |
| `serve` / `serve_owned`: `_owner`, `session`, `service`, `address`, `app`, `console`, `router`, `shutdown_app`, `shutdown`, `stop_shutdown`, `result` | Held across service or shutdown await. Router/listener move to HTTP. Shutdown clones share one completion. Service result survives final shutdown | app.rs:469–479,495,517,542,581,601–610,697–704 |
| `serve_owned`: `terminal`, `opening`, `report`, pinned `stop`, `closing`, `desktop_timer`, `refresh` | Terminal taken at exit. Browser receiver installed/replaced and cleared at 682. Report future installed and cleared at 671. Stop/closing are polled, desktop tick updates timer, refresh ticks while terminal exists. Remaining locals drop with callback | app.rs:582–583,594–612,617–632,646–682,697–699 |
| `connection`: `writer`, `reader`, `incoming`, `queue`, `reading`, `processing`, `close_socket` | Socket split, text queued by reader, dequeued in both processing phases. Outer select retires both futures, then conditionally closes writer. `send_control`, `retire_page_capture` also use writer | app.rs:1264–1286,1739–1766,2022,2911–2932 |
| `control_events`, `event_queue`, `pages` **SHARED** | Page dispatcher, native picker and microphone publish events. Processor receives or drains them. `control_event_message` can close a page. Drop at connection exit | app.rs:236–242,1758–1763,1857–1859,2419–2427,2560,2769–2776 |
| `host`, `preparation`, `creator_id`, `voice_shortcuts` | Successful hello establishes first three. Processor advances preparation watch and clones host for work. `connect` establishes shortcut lease, `configure` updates it, `next` reads it. Retire at processor exit | app.rs:1765–1793,1848–1855,2021,2439,2902–2908 |
| `captures` **SHARED**, publication → `Capture` | Empty at 1794. `connection` inserts, rekeys, updates and retains. `retire_page_capture` removes. `retire_external` modifies a matching entry. `cancel_external_input` modifies a borrowed entry. Exit drops map | app.rs:1272–1294,1661–1702,1794,1845,1917,2025–2040,2105–2112,2258,2544 |
| `capture_starts`, `capture_stops`, prepare/commit and confirmed-stop completions | Push at 2562,2610 and 2688. Pop at 2131 and 2103. Unfinished futures drop at exit | app.rs:1795–1797,1804,2103,2131,2562,2610,2688 |
| `audio_errors`, `capture_ends`, native terminal notifications | Push receivers taken from committed lease. Consume once or drop on exit | app.rs:1798–1799,2044,2053,2163–2169 |
| `capture_bindings`, `input_states`, `audio_states`, watch changes | Installed from lease/mixer. `next_state` owns each receiver while waiting. Matching updates requeue it, closed/stale watches fall out | app.rs:1800–1802,2023–2041,2064–2081,2152,2160–2173,2944–2954 |
| `operations` **SHARED**, outstanding page, room, capture and input replies | `connection` pushes boxed futures across jobs. Processor removes completed replies or drops remaining futures at exit | app.rs:1803,2119–2122,2301,2347,2446,2456,2651,2673,2745,2770,2824,2850,2888 |
| `opening`, `metrics`, outstanding room-open and metrics reply | One optional future each. Install on request, clear on completion, drop at exit | app.rs:1805–1806,2093–2101,2433–2442,2471–2489 |
| `targets`, `microphones`, latest catalog request ID and receiver **SHARED** | `connection` replaces. `catalog_reply` waits and takes. Two direct users each. Exit drops outstanding receivers | app.rs:252–259,1807–1808,2084–2091,2491–2500 |
| `previews`, `preview`, worker completion and current `(id,cancel sender)` | Start pushes future and installs slot. Matching cancel takes sender. Completion clears slot. Exit drops both | app.rs:1809,1843,2124–2129,2502–2528 |
| `external_requests`, `external_queue`, page’s WHIP request channel | Sender cloned into permits, receiver polled by processor. Ends with page/permit owners | app.rs:1810,1872,1898–1933 |
| `external_page` **SHARED**, permits by publication and resources by generation | Default empty. `connection`, `retire_external`, `cancel_external_input`, `retire_page_capture` change its maps. Four direct users. Exit drops page | app.rs:1278–1292,1667–1678,1699–1701,1811,1884,1949,2012,2111,2179 |
| `external_offers`, `external_ready`, `external_ends` | Offer pushes preparation. Success installs end and readiness futures. Each completion consumed independently, remainder drops on exit | app.rs:1812–1828,1920–1924,1935–1965,1979,2010 |
| `external_authorizations`, `external_revocations` | Requested authority queued, completion creates permit and watches retirement/cancellation. Stale permit IDs ignored. Exit drops sets | app.rs:1829–1842,1861–1896,2262–2289 |
| Values spanning awaits within one dispatch | `request.id` travels with pending replies. Async work owns command clones, scope/IDs, cancel registration and response senders. `initial_audio`, `initial_input`, `ended`, `result` survive ordered writes. `previous` bookmark and window `intent` survive verification. `stopping` retains joins after registry unlock | app.rs:971–982,1063–1076,1152–1164,1916–1924,2134–2142,2207–2223,2413–2429,2560–2582,2609–2622 |

## 3. Jobs

| What the caller gets | Functions and owned state | Other jobs touched, waits and calls outside the file |
|---|---|---|
| **App service and terminal.** One loopback service, static client, terminal status, browser opening, diagnostics and shutdown | `listen`, `lock_directory`, `serve`, `serve_owned`, `App::shutdown`. Owns App construction, directory guard, listener, router, terminal and shutdown future. app.rs:384–409,430–705 | Awaits bind, published-site start, HTTP serving, stop/closing, desktop tick, terminal input, refresh, browser result, diagnostics, host joins and launch close. Calls filesystem/native lock, session history, diagnostics, rustls, `web`, Axum, `hosted`, `backup`, `whip`, `console`, `terminal`, `Desktop`, launcher view and host shutdown. app.rs:445–479,491–583,601–704 |
| **Launcher and window.** Site/bookmark view, checked navigation and completed shell permission reset | `WindowNavigation::new`, `LocalSite::invitation`, `launcher_state`, `launcher_view`, `launcher`, `operation_failure`, `invalid_request`, `bookmarks`, `save_bookmark`, `delete_bookmark`, `verify_launcher_site`, `verify_site`, `open_window`, `reset_website_permissions`. Owns navigation intent and bookmark operations. app.rs:91–99,150–154,874–1110 | Reads access registry, startup/publication, owned domain and config. Awaits registry, hosted description, HTTP request/chunks with deadline, shell reset oneshot. Calls `Sites`, domain invitation, `web::origin`, `tunnel`, URL/reqwest, shell callbacks. app.rs:875–931,957–998,1013–1041,1059–1109 |
| **Site access.** Discovery, approved health/control, origin-specific HTTP responses, grant/revoke and startup selection | `Permission::new`, `Registry::permission`, `request_origin`, `local_origin`, `access`, `discovery`, `health`, `approve`, `startup`, `upgrade`. Owns permission identities, approvals, revocation and access decisions. app.rs:114–124,156–169,707–873,1117–1232 | Reads service port/token/capabilities and local site. Stops hosts and waits for joins, then renders launcher state. Awaits registry, downstream HTTP and WebSocket upgrade/connection. Calls `web::origin`, `whip::methods`, native capability checks, `Sites`, Axum. app.rs:735–790,851–870,1135–1166,1193–1231 |
| **Room host.** A verified host command endpoint surviving page exit, preparation observations, room open, local endpoint, relay capacity and metrics | `Host::finished`, `App::hello`, `ensure_host`, `join_host`, `stop_hosts`, `host_task`, `open`, room branches of `connection`. Owns host entries, stop/join and per-page open/metrics requests. app.rs:127–140,263–382,411–427,2433–2490,2955–2967 | Checks current grant and service closing. Awaits locks, stopping predecessor, ready watch, host closure, command reservation and result. Relay reply and complete metrics operation have deadlines at different boundaries. Calls native `session::run_host`, `session::request`, host commands, Tokio spawn. app.rs:275–316,323–373,2021,2444–2487 |
| **WebSocket control.** Correlated replies, events, hello sequencing, voice shortcuts and connection retirement | `connection`, `control_request`, `control_reply`, `send_control`, `control_error_reason`. Owns socket halves, reader/processor race, queues and reply multiplexing. app.rs:245–250,1233–1270,1731–1793,2226–2235,2902–2942 | Polls socket, permission/service watches, host, page overflow/events, voice events and every completion set. Calls serde, WebSocket sink/stream, shortcut owner and native retirement diagnostics. app.rs:1741–1763,1844–1861,2119–2123,2902–2930 |
| **Page control.** Page actions, media selection, preparation, metadata/resource reads and cancellation | `control_event_message` and page branches of `connection`. Owns `pages` and page operations, shares event queue and outstanding replies. app.rs:236–243,1758–1763,2295–2430 | Waits for dispatcher requests/work, overflow, queued events and socket writes. Calls `page::Connection` prepare/read/inspect/cancel/stop/request/scoped-source/close methods. Prepared media receives host sender. app.rs:1847,1857–1859,2299–2417 |
| **Catalog and preview.** Shared device enumeration, latest reply per kind, one cancellable preview per page | Both `read` methods, `catalog_reply`, `empty_capture_catalog`, `capture_targets`, catalog/preview branches. Owns weak in-flight readers and page slots. app.rs:171–233,252–260,2491–2529,2969–3005 | Waits for reader mutex, result watch, blocking enumeration, native preview and its cancel receiver. Calls native capture codec/source/audio/microphone/endpoint/activation APIs. Results go to control writer. app.rs:199–231,2084–2092,2124–2129,2974–3004 |
| **Publication capture and input.** Prepare/select/stop/transfer a source, change settings, answer input requests, observe source changes | Six `SourceLease` accessors, `CapturePhase::{candidate_id,prepared}`, `Capture::{pending_for,retire_producer,lease,source,prepare,configure_audio,install_prepared}`, `PendingCapture::drop`, `requested_codec`, `retire_page_capture`, `capture_end_event`, `next_state`, `prepare_capture`, `commit_capture`, `transfer_source`, `edit_capture`, `publish_capture_settings`, capture branches. Owns `captures` and native completion sets. app.rs:1272–1308,1443–1550,1575–1627,1713–1729,2944–2954,3007–3114 | Shares candidate/selected state with external input. Awaits host reservation/results, lease readiness, picker, microphone, input policy/shortcut, binding/input/audio watches, end/error receivers and socket sends. Calls native session, lease/audio/remote methods, desktop shortcut label. app.rs:2023–2082,2131–2224,2530–2900,3015–3069 |
| **External screen input.** A room-authorized ingest endpoint, offer answer, readiness, delete completion and page-visible state | `Capture::external_event`, `external_input_event`, `retire_external`, `cancel_external_input`, `external_format_event`, WHIP branches. Owns page permits, generation resources and five pending sets. app.rs:1551–1574,1629–1712,1810–1842,1861–2020 | Uses capture pending slot, host sender and socket. Awaits authority, retirement/cancellation, HTTP-side requests, `whip::prepare`, lease ready/end and writes. Calls native `AuthorizeInput`, `Inputs::permit`, permit/resource/termination methods. app.rs:1864–1885,1898–1965,1979–2018,2236–2293 |

## 4. Lifetimes

“Scope drop” below means Rust drops the local or future on leaving its enclosing scope. A dropped waiter and a joined worker are distinct events.

| Resource and holder | Normal release | Error release | Cancellation | Owner drop / source |
|---|---|---|---|---|
| TCP listener, directory lock file | Listener moves to HTTP service. `_owner` drops when `serve` returns | Bind/open/lock errors return. Acquired locals drop | Dropping serve future releases its owned handles | File close releases lock. app.rs:430–459,469–479,608–701 |
| Session-history worker | `session.finish("clean")` | `finish("service_error")` | Session destructor sends exit outcome and joins | app.rs:470–477. app_session_history.rs:117,133 |
| Site store, router, assets, console and App | Service completion drops HTTP owners. `console.stopped()` after success | `?` releases locals. Shared shutdown is awaited after HTTP result | Locals/Arcs drop. Explicit async shutdown on arbitrary outer-future drop **not found** | app.rs:499–535,542–581,697–705 |
| Terminal/input, browser opening, diagnostic future | Terminal taken at 697. Browser/report completion clears slot | Browser errors reported. Report error displayed | Callback exit drops receiver/future. Browser worker join here **not found** | `open_browser` returns a oneshot receiver. app.rs:582–599,661–698. app_terminal.rs:20,85 |
| Refresh interval, desktop timer, closing subscription, stop and shutdown futures | Loop break, terminal take, shared shutdown awaited | HTTP result followed by shutdown | Dropped callback releases interval/subscription. Explicit desktop revoke/close on driven shutdown | app.rs:384–408,601–621,697–702 |
| Host task, command queue, ready/preparation/stop watches | Host `run_host` owns counterparts. Stop signal then join. `join_host` removes the same task | Shared join wrapper consumes/logs native and task errors. Failed readiness returns to hello caller | Disconnected approval waiter leaves join in registry. Connection exit drops page clones | Dropping a join handle alone does not join the task. Stop waiter also resolves when sender disappears. app.rs:275–283,323–381,411–426,1152–1164 |
| Registry/creation guards, navigation mutex | Scope exit or explicit unlock before join, probe, or await | Scope drop | Scope drop | app.rs:301–317,963–979,1063–1076,1152–1163 |
| Owned-site launch and desktop controller | Revoke desktop, join hosts, close desktop, take/close launch | Same shared shutdown after HTTP error | Arbitrary outer-future drop driving `launch.close()` **not found** | app.rs:384–408,601–605,697–702 |
| HTTP marker request and body | Consume chunks to end | Return on status, chunk or prefix error | Future drop releases response/client | app.rs:1022–1041 |
| Website-reset reply channel | Shell receives sender, handler awaits completion | Dispatch false, sender loss or shell error returns | Handler drop releases receiver. Shell-side undo **not found** | app.rs:1088–1109 |
| Catalog task, watch, blocking enumeration | Worker sends result and drops strong sender. Reply takes receiver | Error stored as string or closed watch becomes failed reply | Superseding request drops old receiver. Cancelling enumeration when last reader leaves **not found** | App reader retains only `Weak`. Spawn handle discarded. app.rs:199–231,252–259,2491–2499,2974–2997 |
| Control socket, read/event queues, page dispatcher, closing/revoked subscriptions | Outer race drops processor; ordinary close races writer close against shutdown/revoke/deadline | Same for read/processing error | Shutdown/revoke bypass writer-close branch. Future drop releases halves | Page destructor clears media and dispatches owner retirement. app.rs:1221–1231,1739–1764,2911–2932. app_page.rs:714 |
| Voice shortcut registration | Lease leaves processor scope | Same scope drop | Same scope drop | Platform lease destructor stops registration and releases owner. app.rs:1793,1853,2902–2921. app_voice_shortcuts.rs:302 |
| Host-command reservations, pending open/metrics/relay/local-endpoint, page work, edits and input replies | Reserve then `session::request`, reply consumed by specific slot or `operations` | Result becomes control error or socket processing ends | Processor drop drops queued futures. Explicit withdrawal of an already delivered host command **not found** | app.rs:2093–2122,2299–2384,2433–2488,2650–2692,2743–2898,2955–2965,3072–3113 |
| Preview cancel channel and work | Native preview completes, processor clears slot | Error replied, same slot cleared | Matching ID sends cancellation. Processor drop releases sender and future | Explicit join at connection drop **not found**. Completion branch records worker joined. app.rs:2124–2129,2502–2528 |
| Pending capture abort pair, preparation/commit future, picker channels | Phase transition replaces handle. Result installs lease or clears slot | Failure clears live request. Aborted result dropped | Pending destructor aborts. During submitted commit, explicit cancel reports pending | Page map/future drop releases both ends. app.rs:1581–1597,1713–1716,2131–2153,2197–2204,2562–2582,2602–2632,2759–2779 |
| Native lease, mixer, binding/input/audio watches, ended/error receivers | Prepared → commit → active. Rebind updates ownership. Stop/end/replacement drops lease. Valid watches rearm | Preparation/commit error drops uninstalled lease. Terminal events remove matching active source | Page retirement removes capture. Processor exit drops map and pending observations | Native lease destructor calls `stop`; mixer destructor calls control stop with capture enabled. app.rs:1288–1294,2023–2081,2155–2189,2696–2708. peer.rs:315,607 |
| External authority, permit, revocation watch, WHIP request channel | Permit installed after authority result. Removal revokes it and stops matching resource controls | Stale/failed preparation rejected. Room-unavailable retires permit | Authority retirement, explicit cancel or page exit revokes | Page destructor revokes remaining permits. app.rs:1661–1702,1861–1896,1935–1974. app_whip.rs:75–96 |
| External offer reply, prepared lease, generation control, readiness/end futures, pending DELETE | Answer carries generation. DELETE requests stop. End finishes pending DELETE. Resource removed immediately or after commit reply | Lost successful answer stops lease. Failed/stale readiness drops result. Unsupported format can be reported | Abort/permit watch cancels ready wait. Page drop drops remaining work/resources | Resource and external lease destructors stop control/lease. app.rs:1926–1965,1979–2018,2213–2218. app_whip.rs:44–68. peer.rs:119 |
| Write deadlines and host-result deadlines | Completed operation releases timeout future | Elapsed returns error or reason | Losing select branch/processor drop releases timer | app.rs:71,1027,1268,2423–2427,2461–2464,2480–2486,2925–2930 |

## 5. Joints

| Jobs meeting | Shared fact, call or required order | Source |
|---|---|---|
| Service ↔ all HTTP jobs | Service constructs one App, installs route-specific report limit, common body limit and access middleware, supplies shared state | app.rs:517–580 |
| Service ↔ launcher/site | Startup intent controls entry URL and owned-site launch. Terminal refresh gets launcher view. Site action obtains current owner target | app.rs:499–504,537–541,621–622,635–658 |
| Launcher ↔ access/hosted site | Launcher reads current invitation from `domain`, saved publication from `Sites`, approvals from registry. Approval/startup/reset return launcher state. Local LAN verification substitutes owned loopback origin | app.rs:152–153,874–914,1013–1019,1102–1109,1130–1142,1163–1166,1174–1199 |
| Launcher ↔ concurrent launcher/site changes | Bookmark verification releases lock and compares saved entry after await. Window verification precedes a fresh locality check and a locked latest-intent comparison before dispatch | app.rs:971–984,1063–1076 |
| Access ↔ control ↔ host | Health supplies token. Upgrade checks origin, exact protocol and live grant. It subscribes then checks current closing/revoked values. `ensure_host` checks permission object identity under lock, including after joining a predecessor | app.rs:304–319,857–860,1206–1230 |
| Access/service ↔ host | Revoke removes approval, signals permission and all matching hosts, unlocks, joins, relocks for view. Shutdown signals grants, drains hosts, signals **all** stops before awaiting joins, closes desktop then launch | app.rs:384–408,411–417,1143–1166 |
| Host ↔ control | Admission precedes successful hello reply. Initial preparation snapshot follows reply. Host command sender, creator ID and preparation receiver feed later branches. Closed host ends processor | app.rs:272–284,1765–1793,1848–1852,2021,2437–2440 |
| Control ↔ page/catalog/voice | Page-close event retires page before serialization. Generic page request drains a snapshot of queued events before its reply. Catalog replacement replies to superseded ID. Voice configuration reply is sent before polling its new events | app.rs:236–242,2413–2429,2491–2499,2902–2908 |
| Host/page/capture ↔ control | Page prepares and native commands clone the admitted host sender. General work shares `operations`. Opens, metrics, starts and stops use separate completion slots/sets | app.rs:1795–1806,2093–2122,2299–2336,2433–2488,2561–2582,2685–2691 |
| External ↔ capture | Authorization/offer reserves publication pending slot. After await, code checks abort, current authority, existing permit/room, caller liveness, generation or current pending candidate before installing ready lease | app.rs:1861–1885,1912–1924,1935–1965,1979–2004,2236–2289 |
| External ↔ capture commit | End records termination first. If same generation is committing, retirement waits for host result. Commit processing reads termination again, sends commit reply, then retires ended generation | app.rs:2010–2018,2131–2139,2197–2219,2593–2619 |
| Capture ↔ external/page | Native commit removes external permit. External commit clears native audio. Final stop removes page permit if no candidate remains. Page retirement emits external close before removing capture | app.rs:1278–1294,2103–2113,2177–2192,2696–2708 |
| Capture ↔ host/input/UI | Rebind moves entry by producer and replaces scope/session/input handles. Audio/error/end observations resolve current publication again. Stop result rechecks selected ID. Initial mixer snapshot precedes commit reply, initial input follows | app.rs:2023–2081,2103–2116,2155–2176,2207–2223 |
| Control ↔ every page-owned job | Biased outer select prioritizes closing, then revocation, then reading, then processing. Retirement is recorded before processor scope ends. Optional socket close follows scope end | app.rs:2911–2931 |

## 6. Repeated shapes

Groups below are source blocks of at least six physical lines with corresponding declarations, branches or operations. A repeated call by itself is shorter than that threshold.

| Corresponding blocks | What differs | Source |
|---|---|---|
| Path attribute plus module declaration, repeated in runs | Backup, console, terminal, diagnostics, hosted, sites, tunnel and other child modules | app.rs:2–25 |
| Build-time environment match | Variable name, version/revision fallback versus package-target fallback | app.rs:75–86 |
| `hello` / `ensure_host` signatures | Same site, permission, channel, user, credential, name. Return tuple includes ready receiver only in `ensure_host` | app.rs:263–274,287–299 |
| Optional terminal work polled with `pending()` when absent, then slot cleared | Report returns a path. Browser result has outer and inner errors | app.rs:667–677,678–693 |
| Response-header insertion chains | Header name, value, conditional use | app.rs:792–805,820–846 |
| Strict request structs followed by handlers, and tagged operation records | Bookmark/window/approval/startup fields. Wire variants repeat publication, capture, room, controller and request identifiers with operation-specific payload | app.rs:937–947,1043–1049,1111–1118,1169–1175,1316–1439 |
| Match on native/external lease or optional prepared variant | Accessor returns lease ID, producer ID, stopped state, scope, or optional native/prepared reference | app.rs:1460–1489,1517–1522 |
| Decode control request, send correlated invalid reply, continue | Before hello versus established connection | app.rs:1769–1775,2228–2234 |
| Wait for work, serialize event/reply, deadline-bound send, continue | Preparation, shortcuts, pages, authority, external readiness/end, capture watches, catalogs, open/metrics, operations, preview and capture results | app.rs:1847–1897,1967–2019,2044–2129,2194–2224 |
| Resolve watch update, check current owner, publish, requeue | Input keys by publication/producer. Audio resolves by watch-channel identity | app.rs:2064–2072,2073–2083 |
| Start page work, push correlated reply future on success, propagate immediate error | Plain/indexed/MPD preparation, MPD inspection, metadata/resource reads | app.rs:2295–2337,2341–2385 |
| Single-flight request slot | Room open captures room/creator. Metrics captures room/publication and applies deadline | app.rs:2433–2443,2471–2490 |
| Abortable work, registration, cancellation mapping, tuple with request and publication | Authority, native prepare, commit. Commit returns `CaptureResult::Committed` | app.rs:2262–2289,2562–2583,2610–2623 |
| Selected-source lookup followed by deferred host edit | Transfer supplies destination session, stop supplies successor watch, other edits supply pause/title/direct limit | app.rs:2665–2680,2682–2695,2814–2831 |
| Obtain update, enqueue correlated completion, continue or return immediate error | Video settings, input policy, microphone and shortcut. Microphone also awaits picker, shortcut also derives label | app.rs:2743–2752,2767–2784,2848–2857,2885–2900 |
| Convert operation variant to publication/expected-capture/edit tuple | Paused flag versus optional title | app.rs:2790–2807 |
| Reserve command capacity, construct host command with reply, await, translate native error | Open, prepare, commit, transfer, edit, publish settings. Transfer/edit have matching whole-function structure | app.rs:2955–2965,3015–3026,3053–3065,3072–3113 |

## 7. Guards, fallbacks and numbers

Counts are static source sites. A limit reused in several places has one value and several enforcement sites. “Impossible” below uses the source’s explicit `unreachable!` assertions. Ordinary invalid input, stale generations and disconnected peers have separate handling.

| Kind | Count and counting rule | Source |
|---|---|---|
| Impossible-state exits | **3** explicit `unreachable!` sites. Early `return` explicitly identified by the code as impossible: **found none**. Two similar-looking early returns inside a closure select whether a completed external commit needs retirement | app.rs:2028,2134–2139,2606,2812 |
| Caught/discarded results | **10** `let _ =` sites, **11** `.ok()` conversions, **1** ignored close-race outcome. The `.ok()` group includes errors converted to absence and subsequently handled, such as invalid origin/codec. `AddrInUse` is counted under retry | app.rs:238,357,494,592,708,722,758,1216,1307,1910,1914,1918,1939,1969,2165,2168,2524,2775,2929,2951,2991 |
| Retries | **2 explicit resource-acquisition loops**: next discovery port on collision, retry host lookup after joining a stopping host. Hello accepts another request following an error. Timed retry/backoff: **found none** | app.rs:300–317,434–440,1765–1789 |
| Timers/deadlines | **32 deadline sites** using the five-second `IO_TIMEOUT`, including HTTP client, sends, relay, metrics and close. **1** explicit periodic interval. **1** desktop timer slot driven by another module | app.rs:71,611–621,1027,1268,1854–2222,2423,2461,2480,2498,2639,2929 |
| Queue and count limits | **3** bounded MPSC constructions, capacities 64, 64 and 8 **plus a fourth** of 64 for host commands when counting the entire file. **8** kinds of single-outstanding work: terminal report, browser opening, room open, metrics, preview, catalog reply per kind, candidate per publication, external permit per room. Discovery probes at most **10** ports | app.rs:323,434,630–635,1587,1741,1758,1810,1871,2434,2475,2496,2503 |
| Size limits | **2** named byte limits. **4** applications across HTTP body/report and socket message/frame. **4** additional field size checks across bookmark origin/name, window URL and control ID | app.rs:72–73,573,578,960,1050,1222–1223,1238 |
| Missing-value defaults | **21 explicit sites** counting three build fallbacks, six launcher/access/display/ID `Option` fallbacks, four annotated wire defaults, five capture-map `or_default` sites and three publication-ID fallbacks. Implicit optional deserialization and error-to-error translation excluded | app.rs:75–86,641,802,880,902,984,1019,1355–1363,1917,2046,2054,2076,2157,2186,2258,2544 |

| # | Guard, fallback or number and case handled | Producer or source of the case |
|---:|---|---|
| 1 | app.rs:434–441 tries ten loopback ports when no port supplied | Android calls `listen(None)` in `channel-android/src/lib.rs:98`. Producer occupying a particular port: found none |
| 2 | app.rs:453–458 reports data directory already locked | Another successful `lock_directory` holds the file across service execution at app.rs:445–459,469–479 |
| 3 | app.rs:495–498 rejects a non-loopback listener | In-file constructor binds loopback at app.rs:430–435. Non-loopback producer: found none |
| 4 | app.rs:573,578,1222–1223 caps report at 16 MiB, ordinary requests/messages/frames at 256 KiB | HTTP router and socket upgrade accept external input at app.rs:542–579,1201–1224. Oversized producer: found none |
| 5 | app.rs:719–729 rejects wrong Host or present but invalid Origin | `request_origin` turns UTF-8/normalization failure into absence at app.rs:707–709. Invalid header producer: found none |
| 6 | app.rs:748–770 restricts launcher mutations and approval-dependent routes | Method, headers and path come from request at app.rs:714–743. Approval changes at app.rs:1143–1151 |
| 7 | app.rs:1206–1228 requires site, grant, token protocol and live watches | `serve_owned` creates token, `health` exposes it to admitted caller, `approve`/`shutdown` revoke at app.rs:525,857–860,1149–1150,384–393 |
| 8 | app.rs:304–309 rejects closing App or superseded permission object | `shutdown`, terminal quit, denial and later grant produce those states at app.rs:385,628,651,1143–1150 |
| 9 | app.rs:310–316 joins stopped/finished predecessor before retry | `approve` signals stop at app.rs:1155. `run_host` completion feeds shared task at app.rs:351–368,419–426 |
| 10 | app.rs:319–321 rejects different credential for same host key | First hello stores credential at app.rs:360–365. Later hello supplies credential at app.rs:1776–1779 |
| 11 | app.rs:323 bounds host command channel at 64 | Room and capture operations reserve capacity at app.rs:2447,2458,2481,2956,3016,3053 |
| 12 | app.rs:960,973–980 bounds bookmarks, rejects temporary tunnel, checks entry after verification | Caller supplies fields at app.rs:939–943. Concurrent save/delete can change entry at app.rs:988–999,1002–1009 |
| 13 | app.rs:1025–1041 disables redirects, sets deadline, requires exact complete health marker | Response/chunks arrive through `verify_site` GET at app.rs:1030,1038. Wrong-marker producer: found none |
| 14 | app.rs:1050–1056 rejects long URL, missing host, credentials or non-HTTP scheme | Shell API deserializes caller’s URL at app.rs:1043–1049. Invalid URL producer: found none |
| 15 | app.rs:1072–1075 rejects selection superseded during verification | Another `open_window` increments the same sequence at app.rs:1063–1068 |
| 16 | app.rs:1125–1134,1175–1181 protects local site grant and requires permission for nonempty startup site | Hosted runner installs local site at app_domain.rs:571. `approve` removes grants at app.rs:1149 |
| 17 | app.rs:1233–1261 requires bounded nonempty ID, type, and action for page resource; tries page decoder for unknown operation | Wire declarations at app.rs:1299–1303,1316–1440. Malformed request producer: found none |
| 18 | app.rs:1741–1754 closes on full/closed text queue, binary frame, read error or EOF | `reading` pushes received frames, processor drains queue at app.rs:1744–1748,1766,2022. Binary producer: found none |
| 19 | app.rs:1765–1790,2431–2432 requires hello first and rejects repeated hello | Same wire `Hello` is accepted on first phase at app.rs:1317–1322,1777–1786 |
| 20 | app.rs:1847,1857–1859 ends on page event overflow and bounds event writes | Page connection receives bounded event sender at app.rs:1758–1763. Picker also sends at app.rs:2775 |
| 21 | app.rs:1864–1872,2242–2255 reuses only live same-room permit and rejects another permit for room | Successful authorization inserts permit at app.rs:1883–1885. Revocation watcher observes retirement at app.rs:1874–1882 |
| 22 | app.rs:1913–1918,1937–1939 rejects obsolete offer, concurrent candidate or lost response owner | Permit removal at app.rs:1891–1895, candidate installed at app.rs:1591–1596. HTTP offer entry in app_whip.rs:247 |
| 23 | app.rs:1981–1994 skips missing, replaced, aborted or already-ended candidate after readiness | Cancel/remove paths at app.rs:1685–1702,1944–1953,2010–2017,2633–2647 |
| 24 | app.rs:2012–2016 defers external retirement while the same generation commits | Commit marks phase at app.rs:2602–2606. End receiver is installed at app.rs:1948–1952 |
| 25 | app.rs:2046–2080 resolves changed publication and checks lease/producer/watch identity before emitting | Rebind moves capture to new publication at app.rs:2025–2040. Replacement installs successor at app.rs:2177–2189 |
| 26 | app.rs:2105–2112,2142–2147 discards stale stop or aborted start result | Stop queued at app.rs:2682–2692. Pending owner aborts at app.rs:1713–1716,2607 |
| 27 | app.rs:2434,2475,2503 enforces one room open, metrics query or preview per page | Same handlers install slots at app.rs:2438,2479,2506–2508. Completion clears them at app.rs:2093–2101,2124–2128 |
| 28 | app.rs:2461–2464,2480–2486 bounds relay reply and metrics work. Relay capacity reservation precedes its deadline; metrics reservation is inside its deadline | Both create native host requests at app.rs:2458–2461,2480–2483. Specific slow host producer: found none |
| 29 | app.rs:2491–2499 supersedes previous catalog reply, separately for each kind | Earlier request installs same slot. Shared reader subscribes existing in-flight enumeration at app.rs:199–208 |
| 30 | app.rs:2593–2606,2627–2632 requires matching live prepared lease and rejects cancel during commit | Native/external preparation installs lease at app.rs:1621–1625,1987–1990. Commit sets `Committing` at app.rs:2602–2606 |

**Could not establish.** Static source establishes where a waiter, sender, permit or lease is released. It does not establish when an already-delivered native command finishes after its page disappears, whether a particular socket write reaches the peer, or which side wins a readiness/end race in an actual session. Explicit joins for detached catalog enumeration and browser opening on App cancellation: **found none**. app.rs:211–221,594–599,1935–2018,2911–2930,3053–3069