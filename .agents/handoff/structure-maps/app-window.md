## 1. Size

prototype/channel-server/src/app_windows.rs has **1,479 physical lines**. `run_window` occupies **566**. Its caller holds the profile lock and session checkpoint. Its event loop receives worker, WebView and native-window events, and returns only after the loop exits and the service worker is joined. `bin/app.rs:57` → `app_windows.rs:897–912,914–982,1408–1411,1471–1479`.

| File measure | Lines | Source |
|---|---:|---|
| Production, including declarations, comments and blank lines | 1,366 | app_windows.rs:1–1479 |
| Five standalone test functions, including their attributes | 111 | app_windows.rs:236–293,449–474,476–491,859–869 |
| Test-only event variant and attribute | 2 | app_windows.rs:177–178 |
| Inline test module | 0, found none | app_windows.rs:1–1479 |

Job counts below assign each listed physical line once. Constructors count under window creation, even where they install another job’s callbacks. The remaining production lines include declarations, embedded scripts, spacing and the separate error-reporting entry point. Ranges following a filename in a cell all refer to that file.

| Job | Lines | Counted spans |
|---|---:|---|
| Run and close an App session | 179 | app_windows.rs:296–342,343–347,348–359,362–367,897–900,903–912,914–915,918,923–939,969–970,982–984,991–992,995,1356–1413,1471–1479 |
| Give the user native windows, controls, tray and saved sites | 523 | app_windows.rs:71–82,100–108,118–123,166–174,226–228,524–598,671–796,798–802,804–821,824–852,854–857,871–882,916–917,920–921,971–972,974–975,977–978,1018–1044,1048–1054,1104–1167,1176–1227,1253–1282,1331–1355 |
| Admit navigation and commit workspace changes | 144 | app_windows.rs:381–412,414–421,423–428,429–446,493–513,953–958,973,1055–1083,1283–1305 |
| Present a voice overlay and propagate opener appearance | 82 | app_windows.rs:600–641,643–657,1306–1330 |
| Deliver download status, reveal confirmation and website permission decisions | 131 | app_windows.rs:919,940–952,976,979,993–994,996–1017,1084–1092,1228–1252,1414–1470 |
| Connect the App page player to native windows | 34 | app_windows.rs:922,959–968,980,1045–1047,1093–1103,1168–1175 |
| Measure window-loop responsiveness | 7 | app_windows.rs:981,985–990 |

| Rank | Production function | Inclusive lines | Source |
|---:|---|---:|---|
| 1 | `run_window` | 566 | app_windows.rs:914–1479 |
| 2 | `MainWindow::new` | 126 | app_windows.rs:671–796 |
| 3 | `PopupWindow::new` | 75 | app_windows.rs:524–598 |
| 4 | `Core::start` | 47 | app_windows.rs:296–342 |
| 5 | `PopupWindow::set_overlay_mode` | 42 | app_windows.rs:600–641 |
| 6 | `WorkspaceOrigins::room_navigation` | 32 | app_windows.rs:381–412 |
| 7 | `fit_initial_window` | 29 | app_windows.rs:824–852 |
| 8 | `workspace_navigation` | 21 | app_windows.rs:493–513 |
| 9= | `WorkspaceOrigins::handles` | 18 | app_windows.rs:429–446 |
| 9= | `MainWindow::position_caption` | 18 | app_windows.rs:804–821 |

## 2. State

Reader counts are distinct production functions **in this file**. A callback counts under its enclosing named function. A read includes selecting a field, consuming its previous value, or using a captured alias of the same cell. Passing the entire containing object does not count as reading every field. Writers include initialization. A handle being assigned and its target being mutated are recorded separately. `SHARED` marks writers in different jobs, including different arms of `run_window`. In the tables, `run` alone means the public `run` function and `RW` means `run_window`.

| Field | Fact | Created → retired | Writers | Readers |
|---|---|---|---|---:|
| `WindowControls.width`, `.height` | Caption control dimensions | Deserialized at app_windows.rs:916–917 → last window/callback copy drops | RW via Serde | 2 each, `size`, `position_caption` at app_windows.rs:226,804 |
| `Core.stop` | Sender still available for the one shutdown request | `Core::start` → `Core::stop.take()` | `start`, `stop` at app_windows.rs:302,339,343–346 | 2, `stop`, RW at app_windows.rs:344,1128,1414 |
| `Core.worker` | Join handle for the service thread and nested panic/service result | `start` → `finish` or `drop` takes and joins | `start`, `finish`, `drop` at app_windows.rs:303,340,350,364 | 2, `finish`, `drop` |
| `WorkspaceOrigins.launcher` | Origin selected for the launcher | Empty at app_windows.rs:701 → replaced on `Ready`, then last `Rc` drops | `MainWindow::new`, RW at app_windows.rs:701,1359 **SHARED** | 2, `overlay_document`, `handles` |
| `.site` | Committed workspace origin | Empty → initial entry or successful commit → replacement/drop | `MainWindow::new`, RW, `commit_opening` at app_windows.rs:701,1359,418 **SHARED** | 2, `room_navigation`, `handles` |
| `.opening` | Pending destination origin and local-room flag | Empty → navigation → commit, load failure, replacement or drop | `MainWindow::new`, RW, `commit_opening` at app_windows.rs:701,1294,1300,1359,419 **SHARED** | 4, `room_navigation`, `commit_opening`, `handles`, RW |
| `.local_room` | Committed origin eligible as a local room | Empty → matching commit → replacement/drop | `MainWindow::new`, RW, `commit_opening` at app_windows.rs:701,1359,417 **SHARED** | 1, `overlay_document` |
| `PopupWindow.overlay_document`, `.overlay_token` | Optional opener generation and per-popup UUID | Computed/passed at app_windows.rs:540,746–749,1272 → popup removal | `PopupWindow::new` at app_windows.rs:594–596 | 1 each, RW at app_windows.rs:1324–1328 |
| `.panel_geometry` | Previous panel size and maximized state | Empty → saved on leaving panel → taken on return, or popup drop | `PopupWindow::new`, `set_overlay_mode` at app_windows.rs:596,607,618 **SHARED** | 2, `set_overlay_mode`, RW at app_windows.rs:1074,1080,1335 |
| `.caption` | Child caption controller | app_windows.rs:580,596 → popup drop | `PopupWindow::new` assigns | 1, RW at app_windows.rs:1179–1180,1185,1217,1334,1343 |
| `.content` | Child content WebView | app_windows.rs:545–572,596 → popup drop | `PopupWindow::new` assigns | 4, `MainWindow::new`, `set_overlay_mode`, `follow_main_appearance`, RW at app_windows.rs:750,636,644,1015 |
| `.window` | Native child-window owner | app_windows.rs:741,1270 → last `Rc` drops | `PopupWindow::new` assigns at app_windows.rs:596 | 2, `set_overlay_mode`, RW |
| `MainWindow.origins` | Shared workspace-policy handle | app_windows.rs:701,789 → last navigation callback/owner drops | `MainWindow::new` assigns. Pointee writers above | 2 including captured alias, `MainWindow::new`, RW at app_windows.rs:738,746,1064 |
| `.receipts` | Download-receipt book for main-window reveals | app_windows.rs:927,766,789 → last `Rc` drops | `MainWindow::new` assigns | 0 direct field reads here. `Confirmation::prepare` reads it at reveal.rs:73 |
| `.document` | Main top-level load generation | Zero at app_windows.rs:698 → last view/callback owner drops | `MainWindow::new` initializes and increments at app_windows.rs:714 | 2, `MainWindow::new`, RW at app_windows.rs:717–730,747,1171,1309,1326 |
| `.caption` | Main caption controller | app_windows.rs:787–792 → main drop | `MainWindow::new` assigns | 2, `position_caption`, RW at app_windows.rs:812,1028,1081,1177,1211 |
| `.content` | Main workspace WebView | app_windows.rs:705–760,791 → main drop | `MainWindow::new` assigns | 2, `set_overlay_mode`, RW at app_windows.rs:639,942,1363 |
| `.window` | Native main-window owner | app_windows.rs:680–688,792 → last `Rc` drops | `MainWindow::new` assigns | 5 including captured opener, `MainWindow::new`, `present`, `position_caption`, `set_overlay_mode`, RW at app_windows.rs:704,740,798,804,638,1370 |
| `APP_ICON` | Per-thread optional native icon | Thread-local empty → lazy load → thread exit | `window_builder` at app_windows.rs:67–81 | 1, `window_builder` |

**Loop and callback state.** “Exit” below is return/unwind from RW at `app_windows.rs:1478–1479`. “One” means RW is the sole named in-file reader of that local binding. Other functions receiving its value appear in the jobs and joints.

| Binding | Fact, creation → retirement | Writers | Readers |
|---|---|---|---|
| `events`, callback `target`, `flow` | Tao event source at app_windows.rs:918 → exit. Tao supplies target and control-flow reference per callback | RW builds loop, sets wait each event and exit on `Finished` at app_windows.rs:982–983,1408–1410 | One for loop/target. In-file read of `flow` found none |
| `controls`, `context`, `window` | Parsed controls, persistent WebView context, optional main window at app_windows.rs:916–942 → exit, explicit main drop at 1477 | RW initializes each. `MainWindow::new` and `Prompt::new` receive mutable context at app_windows.rs:923–930,1002,1456 | One each |
| `pending` | FIFO permission deferrals at app_windows.rs:919 → pop, retirement or clear at 1059,1079,1402,1417,1424,1475 | RW pops, requeues, clears. External `permissions`, `retire_pending`, `Permission::answer` enqueue/remove at permission.rs:251,210,193 **SHARED** | One local reader. Both constructors pass queue handles at app_windows.rs:583,767 |
| `popups` | Shared live-child list at app_windows.rs:920 → retain/clear at 1080,1403–1405,1476 | `MainWindow::new` callback and RW add, RW retires at app_windows.rs:751,1275,1080,1405,1476 **SHARED** | 2 accessing list, `MainWindow::new`, RW |
| `pages` | Native page-player registry at app_windows.rs:922 → clear at 1472 | RW via `Pages` methods and `Request::apply` at app_windows.rs:1036,1046,1061,1093–1103,1166,1171,1181,1218,1383,1472 **SHARED** | One |
| `permission_profile` | Optional WebView2 profile for stored permissions | RW sets at app_windows.rs:940–944 → exit | One at app_windows.rs:1086,1445 |
| `permission_reset_events`, `navigation`, first `page_events` | Service-callable UI senders | RW creates and moves into three optional config callbacks at app_windows.rs:943–968 → service/config drop | One each |
| `core`, `result`, borrowed `failure` | Worker control, window outcome, session outcome label | RW starts/consumes core, writes `result` at app_windows.rs:969–970,1367,1478. `with_session` initializes `failure`, `Core::finish` may replace it at app_windows.rs:906,351–357 **SHARED** across session wrapper and worker outcome handling within the session job | One each for RW bindings. `with_session` reads the final label at app_windows.rs:909 |
| `language`, `theme` | Current main appearance | RW initializes English/light and replaces both on appearance at app_windows.rs:971–972,1023–1028 → exit | One each |
| `launcher_url` | Service-provided launcher including path | RW initializes empty, sets on `Ready` at app_windows.rs:973,1361 → exit **SHARED** | One at app_windows.rs:1038,1128,1254,1353 |
| `tray` | Optional installed notification icon | RW initializes, installs, restores/replaces, takes and drops at app_windows.rs:974,1117,1130–1137,1371–1374,1415,1473 **SHARED** | One |
| `bookmarks_window` | Last saved-sites window ID | RW initializes empty, replaces after successful load at app_windows.rs:975,1273–1275 → exit. Explicit reset on close found none | One. Lookup requires a live list match at app_windows.rs:1257 |
| `prompt` | Single active reveal/media dialog | RW initializes, installs, takes or drops at app_windows.rs:976,1004,1057,1062,1077,1230,1239,1400,1416,1465,1474 **SHARED** | One |
| `slot`, `minimum_scale` | Last header coordinates, last scale used for minimum-size maintenance | RW initializes at app_windows.rs:977–978. Load clears slot, header replaces it at 1070,1151 **SHARED**. Resize updates scale at 1203 → exit | One each |
| `permission_events`, second `page_events`, `samples` | UI-side senders and latency accumulator | RW creates at app_windows.rs:979–981 → exit. RW calls `Samples::received` at 988 | One each |
| `present_permission`, `had_prompt` | Event-is-permission flag and prompt existence **before** dispatch | RW sets once per callback at app_windows.rs:993–994 → callback return. First survives permission-drain iterations | One each at app_windows.rs:1420–1424 |
| Popup `document` / `loading_document` | Child generation shared with permission requests | `PopupWindow::new` sets zero and increments on Started at app_windows.rs:538–539,559,583 → view/permission owners drop | 1 in-file, `PopupWindow::new` |
| Callback captures | Owner IDs, event proxies, opener, generation, origin table, popup list, controls, pending queue and target retained across callbacks | Constructors initialize captures at app_windows.rs:534–540,546–589,691–705,737–751,762–786. `workspace_navigation` captures origins at 493–509 → callback release | Each capture binding has 1 enclosing-function reader |
| Worker captures and await-live locals | `config`, `port`, `events`, `has_window`, `stopped`, `runtime`, `signal`, `listener`, `launcher`, `ready`, `entry`, pinned `service` | `Core::start` creates/captures/moves at app_windows.rs:296–331 → selected branch, service completion or worker unwind. `serve_owned` sends entry at app.rs:592 | 1 each in-file, `Core::start` |
| `posted`, probe `pending` | Enqueue instant and shared outstanding-probe bit survive worker/UI handoff | `sample` allocates/sets bit, RW clears at window_loop.rs:57–65 and app_windows.rs:985–988 **SHARED** | 1 in-file consumer of each event field |
| `current`, `target`, `fragment`, `room`, `route_query` | Navigation inputs, fragment builder, room-seen bit, query predicate | `room_navigation` initializes at app_windows.rs:381–396, accumulates at 398–403, consumes at 407–411. Predicate is used before the fragment loop | 1 each |
| `_owner`, `session`, `failure`, `profile` | Profile lock, optional checkpoint, failure label and path survive the entire loop via its caller | `run`, `with_session`, `Core::finish` at app_windows.rs:348–358,897–911 → checkpoint finish/drop, then lock drop | `profile` 1 in `run`, `session` and label 1 each in `with_session`. Explicit read of `_owner` found none |

`ServiceEvent` is queued data. Its payloads carry a probe time/flag, take-once reset/page commands, page or window IDs, URLs, document generations, request bodies, window actions, appearance, download status or booleans. `Ready` carries both entry and launcher. `Finished` and `Permission` carry no fields. `ContentMessage` carries theme/language/optional material or optional header coordinates. `Language`, `Theme`, `ModalMaterial` and `WindowAction` have fieldless variants. Senders and consumers are paired below. `app_windows.rs:89–159,175–218,982–1413`.

## 3. Jobs

| What the caller or person gets | Functions and owned state | Other jobs’ state, waits and outside calls |
|---|---|---|
| **A running App session, fallback browser and final outcome** | `run`, `with_session`, `Core::{start,stop,finish,drop}`, RW setup, `Ready`, close routing, `Finished`, teardown. Owns lock/checkpoint, worker, stop sender, event loop and result. app_windows.rs:296–367,897–939,969,1356–1413,1471–1479 | Calls `app::{lock_directory,listen,serve_owned}`, `Session`, `attach_console`, Tokio runtime, shutdown signal, Tao. Worker awaits listen, races stop receiver against OS signal, ready receiver against service, and optional sampler against service. UI blocks in `run_return`, then joins worker. Reads window availability, writes origins/launcher/tray, retires page/prompt/popup owners. app_windows.rs:302–335,934–936,982,1356–1374,1472–1478 |
| **Usable main and child windows, captions, tray, saved sites** | `window_builder`, `Language::code`, `Theme::code`, `disable_drag_regions`, `WindowControls::size`, both window constructors, `present`, `position_caption`, `fit_initial_window`, `fit_axis`, `set_minimum_client_size`, RW presentation arms. Owns handles, geometry, controls, appearance, tray, bookmark ID and popup collection. app_windows.rs:67–123,166–174,220–229,524–598,671–882,1018–1044,1104–1252,1253–1282,1331–1355 | Calls Tao/Wry/WebView2, Win32 monitor/window APIs, `caption`, `activity`, `tray`, `popup::builder`, `download::install`, `permissions`. Waits through events for load, IPC, activation, title, caption ready, close, resize, fullscreen and shell callbacks. Uses navigation policy, page IDs, prompts and `Core::stop`. app_windows.rs:545–592,705–787,1110–1145,1156–1186,1215–1226 |
| **A verified workspace navigation decision** | `WorkspaceOrigins::{room_navigation,commit_opening,overlay_document,handles}`, `workspace_navigation`, RW navigation adapter, `Navigate` and `ContentLoading`. Owns launcher/site/pending/local origin facts and same-document room-fragment transformation. app_windows.rs:370–446,493–513,953–958,1055–1082,1283–1304 | Calls URL parser/serializer, WebView2 `NavigationStarting`/`SetCancel`, `webbrowser::open`, Wry load, page mount release, permission retirement, caption reset. Waits for navigation command and later load-start event to commit. Reads live URL and generation-related state, mutates popup/prompt/slot lifetimes. app_windows.rs:394–410,440–443,495–507,1061–1081,1285–1301 |
| **A local voice overlay with native panel, editing and pinned modes, and opener appearance for bookmarks** | `set_overlay_mode`, `follow_main_appearance`, RW `OverlayAvailable`/`VoiceOverlay`. Owns mode transition, saved panel geometry and overlay eligibility checks. app_windows.rs:600–657,1306–1330 | Uses child token/generation and opener URL/origins. Calls Tao focus, size, cursor and topmost APIs, Win32 layered alpha, `activity::{foreground,sync}`, `caption::window_size`, Wry script evaluation. Waits for load-finished, overlay IPC or appearance events. app_windows.rs:601–639,643–655,717–722,1306–1329 |
| **A download status or an answer to a reveal, media or reset request** | RW reveal/download/reset/permission arms and post-dispatch queue drain. Owns pending queue, optional profile, prompt, reset adapter. Receipt book belongs to main window. app_windows.rs:919,927,940–952,993–1017,1084–1092,1228–1252,1414–1470 | Calls `download::report`, `Confirmation::{prepare,answer}`, `permission::{profile,reset,retire_pending}`, `Prompt` and request methods. Waits through `Permission`, `PermissionReady`, `PermissionDecision` and profile-read completion. Reset carries a oneshot reply. Reads document/owner, appearance, context, popups and stop status. app_windows.rs:998–1005,1085–1090,1237–1249,1420–1466 |
| **Native page playback, mounting, popup handling and a share-picker request** | RW page dispatcher, `Mount`, `PageCommand/Message/ProcessExited/Navigate/Popup`, `ShareWatchPage`. Owns `pages` and page event proxies. app_windows.rs:922,959–968,1045–1047,1093–1103,1168–1175 | Calls `Pages` command/message/exit/navigation/popup, appearance, mount release, caption, resize, close, share-picker and clear methods, plus `watch_mount::Request::apply` and `reveal::origin`. Waits for dispatched commands and page callbacks. Reads main document/site and can present main. app_windows.rs:1036,1046,1061,1095–1102,1170–1181,1218,1383,1472 |
| **A measurement of UI event delivery** | Worker polls `window_loop::sample`. RW probe arm clears outstanding flag, timestamps handling, updates `samples`, returns before general dispatch. app_windows.rs:324–331,981–990 | Sampler sleeps, then posts only if a probe is not outstanding. Service completion ends the race. Calls `Instant::now`, atomic store and `Samples::received`. window_loop.rs:25,52–69 and app_windows.rs:326–329,985–989 |

`report_error` and synchronous UTF-16 `message_box` are a separate path from the binary’s error handler. `run_window` does not call either. `bin/app.rs:16`, `app_windows.rs:84–87,884–895`.

## 4. Lifetimes

“Drop” means the visible Rust owner releases its handle. Separate native unregister or completion paths are identified where present. “Not found” means the indicated release path was not located.

| Resource and holder | Normal release | Error release | Cancellation | Owner drop / source |
|---|---|---|---|---|
| Profile file lock `_owner`, optional `Session` | Finish checkpoint, then leave scope | Error outcome passed to `finish`, then lock drops | Unwind drops session before lock | Session records panic/unconfirmed exit and joins. app_windows.rs:903–912, app.rs:445–459, app_session_history.rs:117–142 |
| Worker thread in `Core.worker` | `finish` takes and joins | Worker captures panic/result, posts `Finished`, `finish` joins and classifies | `stop` sends once. `drop` also stops and joins | app_windows.rs:302–305,334–366,1408–1410,1478 |
| Shutdown oneshot, OS signal, runtime, listener and service future | Service owns listener and awaits shutdown, runtime leaves worker scope | `?`/unwind releases constructed locals | Either shutdown input completes the selector. Losing input drops with future | app_windows.rs:302–320,324–337,343–346, app.rs:430,482 |
| Ready/entry oneshot, launcher URL, sampler future and its sleep | Entry consumed once. Sampler ends or drops when service wins | Closed entry skips `Ready`, worker still awaits service | Dropping selected futures releases unfinished receiver/sleep | app_windows.rs:309–331, window_loop.rs:52–69 |
| Tao loop, proxies, queued `ServiceEvent`s and take-once command envelopes | Dispatch consumes event, `Mutex<Option<_>>::take` moves command once | Dispatcher returns send success flag. Many notification send results discarded | Loop exits on `Finished`. Specific queued-event drain not found | Handles leave scope with config/views/loop. app_windows.rs:185,918,943–969,982,1084–1096,1408–1411 |
| Reset reply sender and saved-state read | Reset replies from callback. Saved-state completion reposts `Permission` | Explicit unavailable reply, reset helper completion, or stored/default state | Sender/command drops if delivery fails. Separate cancellation reply not found | app_windows.rs:945–950,1084–1090,1445–1452, permission.rs:49–77,118–154 |
| Main window, WebContext, caption and content views | `drop(window)` after popup clear. Struct field order drops caption/content before native-window reference | Partial constructor drops constructed locals. RW can continue headless | Same teardown after loop exit | Context leaves RW scope. app_windows.rs:661–668,680–688,760–795,921–942,1473–1479 |
| Popup window, views, token, geometry, document and captured opener references | Remove by ID, navigation retain, or final clear | Failed constructor/load drops temporary popup before insertion | Site change retires all children. Other main loads retire children with saved panel geometry | Field drop order at app_windows.rs:515–521, construction/insertion at 538–596,739–756,1270–1275, retirement at 1073–1080,1402–1405,1476 |
| Navigation, load, IPC, title, download, permission, fullscreen and close registrations | Held by view/callback owners | Registration `?` unwinds view construction | Individual unregistration in mapped file not found | View drop visible. COM registration tokens passed to temporary outputs. app_windows.rs:493–510,545–592,705–783 |
| Native activity subscription, thread icon and copied window icons | Activity listener removed on `WM_NCDESTROY`. Icon cache lasts for thread | Icon load `?` leaves cache empty. Window constructors propagate install errors | Individual icon-cache eviction not found | activity.rs:23–34,57–59, app_windows.rs:67–81,579,786 |
| Download receipt book and filesystem-backed WebView/page profiles | In-memory handles drop with views/context/pages | Constructor locals drop | On-disk deletion not found | app_windows.rs:659–668,764–767,921–927,1472–1479 |
| Tray shell icon/menu entry | `take` or final `drop` | Failed restore takes old tray, presents hidden main | Stop takes tray | `Tray::drop` deletes icon and menu entry. app_windows.rs:1113–1118,1130–1141,1414–1417,1473, tray.rs:219–225 |
| Media deferral, pending FIFO, active media prompt | Saved decision completes request or user answer consumes prompt and matching queued requests | Missing owner, stale request and failed prompt construction drop request | Navigation, owner close, stop and final clear retire requests. Closing dialog posts deny | `Permission::drop` completes false. `Prompt::drop` re-enables owner. app_windows.rs:1055–1079,1228–1249,1383–1405,1414–1467, permission.rs:181–212,396–419 |
| Reveal confirmation in prompt | User decision calls `answer` with current main | Busy prompt or construction failure explicitly answers false | Stale/closed-owner/shutdown prompt is taken. Separate reveal answer on those drops not found | app_windows.rs:996–1006,1062,1076–1078,1237–1242,1400,1416,1474, permission.rs:396–419 |
| Page registry, player windows, mounts and pending page commands | Commands consumed, main load releases mounts, close delegated, exit clears registry | Process exit delegated to `pages.process_exited` | `pages.clear()` before main drop | app_windows.rs:1045–1047,1061,1093–1102,1383,1472, page.rs:301,311–326 |
| Temporary COM URL strings, worker/command locks and collection borrows | `take_pwstr` consumes strings, lock guards end after use, origins borrow explicitly dropped before popup retirement | Error before transfer returns from callback/constructor | Separate cancellation path not found | app_windows.rs:497–509,743–746,1063–1073,1085,1094 |
| Capture, semaphore permit, explicit lease, locally spawned Tokio task | Found none | Not found | Not found | Listening socket and OS worker thread are acquired at app_windows.rs:303–311. Share-picker dispatch is at app_windows.rs:1168–1174 |

## 5. Joints

| Producer → consumer | Shared fact, call or required order |
|---|---|
| Binary → session → worker/UI | Profile lock precedes checkpoint rotation. UI capability and config callbacks are decided before config moves to worker. Checkpoint finishes after join. bin/app.rs:57, app_windows.rs:897–911,923–969,1472–1478 |
| Service → workspace → window/tray | `ready.send(entry)` precedes `Ready`. RW installs origins and stores launcher **before** loading entry. Successful load enables visibility and tray installation. Load failure stores error before stopping. app.rs:592, app_windows.rs:318–320,1356–1374 |
| Worker → loop → checkpoint | Worker posts `Finished` on normal service return, service error or caught panic. Loop stops/exits, releases UI owners, joins, gives window error precedence. app_windows.rs:303–336,348–358,1408–1410,1472–1478 |
| Window constructors → navigation policy | Both views install `workspace_navigation`. Main new-window callback checks `handles` before creating a child. Child new-window callback consults `handles` and always denies the nested window. app_windows.rs:493–509,546–552,575,737–751,763 |
| Service navigation → load callback | Same-room routing preserves eligible query/path and selects room/invite fragment. Other navigation writes `opening` before `load_url`. Failed load takes it. A later matching `ContentLoading` commits `site` and `local_room`. app_windows.rs:381–420,953–957,1055–1067,1283–1302 |
| Main load → permissions/pages/windows | Increment generation before posting load event. On receipt retire stale media, release mounts, retire stale reveal, commit origin, optionally leave fullscreen, clear caption slot, drop origin borrow, retire dialogs/requests **before** retaining children, notify caption. app_windows.rs:711–718,1055–1081 |
| Child load → permissions/appearance | Child increments its own generation and posts `ContentLoading`. Finished child load posts `PopupLoaded`, which syncs activity and applies current opener appearance. app_windows.rs:557–563,583,1055–1060,1350–1354 |
| Main IPC → overlay/reveal/mount | IPC captures request URI and document generation before posting. Overlay delivery re-reads main generation, source eligibility, current URL, child generation and child URL. Reveal preparation and mount application receive the same evidence. app_windows.rs:720–732,996–1002,1045–1047,1306–1329, reveal.rs:44,78, watch_mount.rs:75–77 |
| Popup creation → overlay/panel | An eligible opener and `about:blank` supply generation. UUID goes into injected script and child state. Overlay IPC selects by UUID. Panel resizing and navigation retirement both inspect saved geometry. app_windows.rs:540–544,594–619,743–751,1073–1080,1321–1338 |
| Appearance → other owners | Main caption always receives appearance. Language change updates tray. Preference change updates pages, matching bookmark children and current prompt. Caption/prompt readiness and later child loads read latest values. app_windows.rs:1018–1042,1176–1181,1228–1235,1341–1354 |
| Window identity → dispatch | ID resolves main/child for download and activation, main/child/prompt/page for caption actions, main/child/page for caption readiness and resize. Close tries page, prompt, main, then child-owner cleanup. app_windows.rs:1011–1016,1048–1053,1156–1166,1176–1185,1188–1219,1377–1405 |
| Window geometry → caption/platform | Header sets slot, content load clears it, resize/fullscreen repositions it. Normal non-minimized resize at a new scale recalculates minimum. Caption reads fullscreen to choose visibility. app_windows.rs:804–820,871–881,1067–1071,1150–1154,1196–1225 |
| Tray/caption → session | Tray exit, main caption close and native main close ask `core.stop()`. Tray restoration requires launcher and unconsumed stop sender. End-of-event stop state retires tray, prompt and queue. app_windows.rs:1120–1140,1156–1159,1390–1395,1414–1418 |
| Permission producers → queue → prompt | Callback enqueues before posting. Dispatch snapshots `had_prompt`, then compares after handling. It reposts when a prompt retired with requests waiting. Pending saved-state read puts request back at front. A later event rechecks currency, owner, prompt availability and saved state. app_windows.rs:993–994,1419–1466, permission.rs:118–154,251–261 |
| Prompt close/decision → owner | Close posts a negative decision. Decision checks current prompt ID, takes it before answering, then looks up original owner again to restore content focus. Reveal and media share the same prompt slot. app_windows.rs:998–1005,1237–1250,1383–1389,1456–1466 |
| Downloads → reveal | Main download installer gets receipt book, popup installer gets no book. Download events report to originating content. Reveal checks the main receipt book before prompting. app_windows.rs:576–578,764–767,927,996–1015, reveal.rs:44,73 |
| Caption → bookmarks/player | Bookmark request requires main ID and launcher, checks cached ID against live children, loads before storing ID/inserting. Share request reads current site and generation, presents main only after page registry accepts. caption.rs:78–80, app_windows.rs:1168–1174,1253–1275 |
| Worker timer → UI → sampler | Worker marks outstanding before send. UI clears flag before recording receipt and bypasses permission housekeeping. window_loop.rs:57–69, app_windows.rs:985–994 |
| Literal post-`await` UI-state reread | Found none. RW has no `.await`. The interleaving boundaries above are queued callbacks. Worker `.await`/`select!` sites are at app_windows.rs:308–331, UI dispatch at app_windows.rs:982–995 |

## 6. Repeated shapes

Each listed occurrence spans at least six physical lines. These are source-level correspondences, including blocks whose final action differs.

| Locations | Common operations and differences |
|---|---|
| app_windows.rs:314–323,324–332 | Pin service, select on service result or another future, await remaining service. Other future supplies entry in the first block and samples the loop in the second. |
| app_windows.rs:557–564,711–719 | Branch on load Started, wrapping-increment shared generation, enqueue `ContentLoading`. Completion emits child ID or main URL/generation. |
| app_windows.rs:565–571,720–736 | Decode IPC body by type and enqueue typed event. Popup tries panel/appearance. Main tries overlay/mount/reveal/content and stamps the first three with URI/generation. |
| app_windows.rs:572–583,760–768 | Build child WebView, disable drag regions, clone download sender, install navigation/download/permissions. Receipt book and ordering of caption/activity installation differ. |
| app_windows.rs:584–593,768–784 | Register a WebView2 event handler, capture sender, enqueue a Tao event, return COM success, discard registration token. Close carries child ID. Fullscreen queries sender state. |
| app_windows.rs:739–752,1269–1277 | Build undecorated native popup, construct `PopupWindow`, insert into shared vector. Browser path returns WebView handle. Bookmarks path loads URL and stores ID first. |
| app_windows.rs:943–952,959–968 | Capture proxy in service callback, wrap payload in `Arc<Mutex<Option<_>>>`, send event, return delivery success. Reset carries site/reply, page dispatch carries command. |
| app_windows.rs:1084–1092,1093–1102 | Lock and take a command, delegate to native owner. Reset checks profile/sends reply. Page command forwards target/proxy alongside other page event dispatch. |
| app_windows.rs:1011–1017,1048–1054 | Find main by ID, otherwise search popup list, invoke same operation on selected owner. Download reports URL/status. Activation syncs window/content. |
| app_windows.rs:1156–1167,1176–1182 | Dispatch caption event by main ID, child ID, then delegated owner. Action also handles prompt/close. Readiness also lays out child. |
| app_windows.rs:1055–1062,1228–1235 | Check active prompt’s media generation, take stale prompt, then inspect surviving owner. Load continues retirement. Ready updates appearance and shows. |
| app_windows.rs:996–1008,1456–1467 | Construct `Prompt` with target/proxy/context/action/owner/appearance, install on success. Reveal failure answers false. Media failure logs and drops the action. |
| app_windows.rs:1311–1317,647–655 | Serialize current page identity and evaluate a script that checks page identity again before dispatch. Overlay checks origin/path. Bookmarks also checks query and sends appearance. |

## 7. Guards, fallbacks and numbers

Counts use **production source sites**, so a single event delivered many times still counts once. Different rows can describe the same site.

| Kind | Count and boundary |
|---|---|
| Early returns | **23** explicit Rust `return` sites, plus **1** in embedded JavaScript. **16** Rust sites reject missing, ineligible, changed or failed state at app_windows.rs:392,404,408,415,416,433,497,603,645,738,843,1322,1324,1326,1328,1335. The other seven accept a handled case at 431,438,723,727,731,989,1259. JS guard at 58. Explicit claim that a rejected state is impossible: found none. |
| Asserted states | **7** `unwrap`/`expect` sites, including two mutex locks. app_windows.rs:77,350,1085,1094,1196,1239,1312 |
| Discarded errors | **36** explicit `let _ =` result discards, **15** `.ok()` conversions, **8** success-only `if let Ok` matches. The last group includes IPC format selection. Other explicit adaptations include false on parse failure, default deny and logged errors. app_windows.rs:170–171,319–365,556–589,632–653,715–777,812–849,942,1005,1089,1159,1206–1213,1243–1249,1285–1315,1388–1389,1421 |
| Retries | **1** explicit front-of-queue retry for the same request. **1** shell-triggered tray restoration/reinstallation site. **1** prompt-retirement wake-up for remaining queue work. Fixed retry count or backoff in this file: found none. app_windows.rs:1127–1141,1419–1425,1445–1449 |
| Timers/deadlines | **0** timer constructions and **0** deadline checks here. **1** delegated periodic sampler, with one outstanding probe. `Instant::now` in RW timestamps receipt. app_windows.rs:324–329,985–988, window_loop.rs:11,57–65 |
| Queues and count limits | **0** explicit length limits on permission FIFO or popup vector. **1** active prompt slot, **1** remembered bookmark-window ID, **2** locally constructed single-use channels and **2** take-once command envelope types. app_windows.rs:180–185,302,310,659,919–920,975–976,1085,1094,1257,1423 |
| Defaults when missing | **1** explicit value-producing `unwrap_or` for missing caption slot, **1** `unwrap_or_else` for failed popup construction, **1** missing-main success branch on initial entry load. English/light are **2** initial preferences. Empty `Option`s, COM output buffers and default-initialized collections are counted as state initialization in §2. app_windows.rs:754–757,811,971–978,1362–1365 |

| # | Site and case | Producer of that case |
|---:|---|---|
| 1 | app_windows.rs:934–938 — main construction fails, attach terminal and enable browser | Fallible main window/view/integration construction at app_windows.rs:681–687,760–787 |
| 2 | app_windows.rs:351–358 — preserve window failure, otherwise classify service error/panic | Initial load error at app_windows.rs:1366–1368, worker errors/panic capture at 304–334 |
| 3 | app_windows.rs:343–346 — stop sender already consumed | Earlier `Core::stop.take()` at app_windows.rs:344, reachable from 1123,1158,1368,1394,1409 |
| 4 | app_windows.rs:350 — finishing assumes a live worker handle | `Core::start` stores `Some(worker)` at app_windows.rs:340. Producer of missing handle before consuming `finish`: found none |
| 5 | app_windows.rs:319 — ready sender closes without entry | `serve_owned` owns sender, service races receiver at app_windows.rs:311–320. Explicit close-without-entry send: found none |
| 6 | app_windows.rs:385–392 — pending navigation, wrong site/path or unequal routing query excludes fragment-only load | RW sets pending destination at app_windows.rs:1293–1295. Current and requested URLs enter at 1283–1288 |
| 7 | app_windows.rs:396–409 — unsupported fragment key or missing nonempty room excludes fragment-only load | Navigation target comes through app_windows.rs:953–957. In-file constructor of a malformed room target: found none |
| 8 | app_windows.rs:415–416 — no opening or loaded origin differs | Empty/default and commit clear at app_windows.rs:701,419. Requested origin and actual load URL arrive separately at 1294,714–715 |
| 9 | app_windows.rs:430–439 — `about:blank` or recognized workspace origin allowed | Main starts blank at app_windows.rs:705. Known origins written at 1359,1294,417–419 |
| 10 | app_windows.rs:440–445,504–507 — external browser handoff only for eligible scheme, credentials and initiation | Native navigation flags at app_windows.rs:499–505. New-window handlers pass `true` at 549,738 |
| 11 | app_windows.rs:754–757 — deny child creation on error | Fallible native window, opener source and popup construction at app_windows.rs:741–749 |
| 12 | app_windows.rs:811–820 — absent header slot gets top-right controls, bounds clamped | Main construction passes `None` at app_windows.rs:794. Load clears slot at 1070. Header can carry `None` at 141–143 |
| 13 | app_windows.rs:839–851 — failed monitor/frame query skips fit, oversize/off-area frame is fitted | Queries produce fallible results at app_windows.rs:839–841. Initial dimensions come from 685 |
| 14 | app_windows.rs:1198–1205 — recalculate minimum only at changed scale in ordinary window state | Initial scale at app_windows.rs:978. Maximize, minimize and fullscreen paths at 1156–1163,1220–1225, caption.rs:81–82 |
| 15 | app_windows.rs:942–952 — absent profile removes reset dispatcher | No main window at app_windows.rs:933–938 or failed `permission::profile` at 942 |
| 16 | app_windows.rs:1086–1090 — reset command without profile gets error reply | Only local reset producer is installed with profile at app_windows.rs:944–951. Producer of that combination: found none |
| 17 | app_windows.rs:999–1005 — busy prompt or failed reveal dialog answers false | Active prompt installed at app_windows.rs:1004,1465. Construction returns `Result` at 1002–1005 |
| 18 | app_windows.rs:1056–1062 — stale dialog/request or obsolete mount on load | Generation increment by popup/main callbacks at app_windows.rs:559,714. Mount accepted through 1045–1046 |
| 19 | app_windows.rs:1073–1080 — site switch removes all children, other main loads remove saved-geometry overlays | `commit_opening` at app_windows.rs:414–420, saved geometry at 618 |
| 20 | app_windows.rs:1127–1141 — shell recreation restores or reinstalls tray, failure re-presents hidden main | Tray event producer at activity.rs:68. Hide path at app_windows.rs:1113–1116 |
| 21 | app_windows.rs:1257–1260 — focus existing saved-sites popup | ID/list insertion at app_windows.rs:1274–1275. Close can remove list entry at 1403–1405 |
| 22 | app_windows.rs:1290–1301 — skip identical room URL, clear pending origin on failed full load | Normalized room target at app_windows.rs:410–411. Full-load `Result` at 1293–1295 |
| 23 | app_windows.rs:1309–1316 — enable overlay only for current generation and eligible address/current URL | Main load callbacks post URL/generation at app_windows.rs:711–718. Eligibility uses committed origins at 423–427 |
| 24 | app_windows.rs:1322–1328 — reject missing main/child, wrong token, stale generation or nonblank child | Main-only IPC at app_windows.rs:720–723, child UUID/opener at 540,746–749, removal at 1080,1405. Headless main-generated overlay IPC producer: found none |
| 25 | app_windows.rs:602–619,628–639 — failed click-through stops transition, compact size uses 304 × 216, pinned alpha uses 204 | Mode arrives via app_windows.rs:1321–1329. Native cursor operation supplies failure at 602 |
| 26 | app_windows.rs:1333–1338 — panel presentation skips resize while overlay geometry is saved | `set_overlay_mode` saves geometry at app_windows.rs:612–619 |
| 27 | app_windows.rs:1362–1369 — headless ready succeeds without a view, entry load failure stops service | Headless fallback at app_windows.rs:933–938. `load_url` returns the windowed outcome at 1363 |
| 28 | app_windows.rs:1414–1425 — stop clears permission/tray state, retired prompt wakes waiting FIFO | Stop takes sender at app_windows.rs:343–346. Decision takes prompt at 1239. Enqueue at permission.rs:251–261 |
| 29 | app_windows.rs:1427–1441 — skip stale request, drop request with no matching owner | Generation changes at app_windows.rs:559,714. Window owners removed at 1080,1403–1405. Enqueue records owner at permission.rs:251 |
| 30 | app_windows.rs:1445–1466 — pending profile read requeues, saved allow/deny completes, default opens prompt | `Permission::saved_state` starts/readbacks lookup and callback posts `Permission` at permission.rs:118–129,153–154 |

**Could not establish.** Native release timing after the final Rust/COM handle drops, explicit unregistration for the discarded WebView2 subscription tokens, and an explicit reveal reply when a stale prompt is dropped were not found in the mapped paths. Runtime frequencies, queue high-water marks and whether any particular platform call actually fails cannot be established from this source reading. `app_windows.rs:493–510,585–592,769–783,1055–1079,1414–1478`, `permission.rs:396–419`.