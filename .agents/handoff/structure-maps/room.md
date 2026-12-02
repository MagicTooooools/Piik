## 1. Size

prototype/channel-core/src/room.rs has **5,722 physical lines**. The inline test module occupies **3,995**, including its attribute. Of the 1,727 lines before it, 16 belong to a test-only import and two test-only methods. That gives **1,711 production lines and 4,011 test-only lines**, counting comments and blank lines. `room.rs:1–18,221–226,1647–1654,1728–5722`

The 74 production functions occupy 1,537 lines. The other 174 production lines contain imports, types, attributes, comments, implementation boundaries and spacing. Function counts below run from the signature through the closing brace, inclusive. Locations without a directory are under `prototype/channel-core/src`.

| Job | Functions | Function lines | Location |
|---|---:|---:|---|
| Room creation, admission and management | 8 | 85 | `room.rs:125,143,202,746–796` |
| Room and recipient views | 5 | 208 | `room.rs:115,119,228–431` |
| Browsing and file availability | 6 | 89 | `room.rs:472,516–558,609–652` |
| History and message requests | 3 | 56 | `room.rs:798–855` |
| Reactions | 4 | 88 | `room.rs:654–744` |
| Shared watching and source handoffs | 12 | 215 | `room.rs:857–1074` |
| Screen publications, voice and subscriptions | 13 | 295 | `room.rs:1076–1380` |
| Relay eligibility, route planning and transport feedback | 22 | 481 | `room.rs:147–200,433–471,475–515,559–608,1403–1645,1656–1725` |
| Session retirement | 1 | 20 | `room.rs:1382–1401` |

| Longest production function | Lines | Location |
|---|---:|---|
| `reconcile_with_pairs` | 235 | `room.rs:1403–1637` |
| `project` | 100 | `room.rs:332–431` |
| `recipient` | 82 | `room.rs:249–330` |
| `publish` | 72 | `room.rs:1082–1153` |
| `subscribe` | 56 | `room.rs:1273–1328` |
| `start_watch` | 53 | `room.rs:857–909` |
| `reaction` | 44 | `room.rs:654–697` |
| `transfer_source` | 39 | `room.rs:1233–1271` |
| `relay_sessions` | 29 | `room.rs:570–598` |
| `observe_files` | 29 | `room.rs:624–652` |

## 2. State

Reader counts below are distinct **production functions in this file**. Looking up, iterating, filtering, borrowing or updating an existing collection entry counts as reading the collection. A blind assignment or clear does not. Calling another reader does not count again. Writers include mutations through returned references and delegated methods. The common constructor and implicit drop are given separately from subsequent writers. `SHARED` marks writers in multiple jobs, excluding common construction and whole-owner drop. `room.rs:23–139,151–166`

**RoomRuntime.** `new` initializes every field at `room.rs:125–140`. Each field lasts until the runtime drops unless overwritten or cleared as listed. For compactness, **reconcile** means `reconcile_with_pairs` at `room.rs:1403`, and **retire** means `retire_session` at `room.rs:1382`.

| Field and location | Fact held | Subsequent writers and retirement | Readers |
|---|---|---|---:|
| `history_lineage` `room.rs:63,127` | Identity of the history sequence | Host `seed_history` replaces it at `host.rs:1597–1602` | 1 |
| `last_message_seq` `room.rs:64,128` | Latest known message sequence | Host `seed_history`, `finish_peer` at `host.rs:1602,1802–1812` | 1 |
| `policy` **SHARED** `room.rs:65,129` | Supplied `RoomState`, including grants and room settings | `set_service_relay_preference`, `set_default_relay_capacity`, `enter`, `update`, `invite`, `revoke`. Grant removal at `room.rs:794` | 20 |
| `activity` **SHARED** `room.rs:66,130` | Session → activity | Entry creators `set_relay_capacity`, `browse`, `commit_reaction`, `join_watch`, `subscribe`, `set_voice`. Other nested writers listed below. Entries removed by retire and reconcile at `room.rs:1395,1446` | 26 |
| `publications` **SHARED** `room.rs:67,131` | ID → publication, including logical flows and reactions | `publish`, `unpublish`, `set_voice`, retire, reconcile change membership. Nested writers also `reset_routes`, `service_endpoint`, `forwarding_available`, `commit_reaction`, `set_screen_direct_limit`, `set_title`, `set_paused`, `transfer_source`, `subscribe`, `failed_pair`, `commit_ready_switches`, `flow_state`. `owned_screen` lends mutable access. `room.rs:164,1167,1383,1444` | 24 |
| `watch_activities` **SHARED** `room.rs:68,132` | ID → shared watch | `start_watch`, `stop_watch`, retire, reconcile change membership. Other writers through entries are `update_watch`, `set_watch_byte_source` and the byte-tree writers below. `room.rs:896,1069,1385,1431` | 14 |
| `writer` `room.rs:69,133` | Writer session and hosting mode | `set_writer` replaces it. Explicit clear found none. `room.rs:468–470` | 2 |
| `transit` `room.rs:70,134` | Service endpoint and offered forwarding kinds | `service_endpoint` replaces it, `reset_routes` clears it, reconcile filters it by online-peer status. `room.rs:158,192,1410–1415` | 3 |
| `disconnected_pairs` `room.rs:71,135` | Supplied down-pair set for media | Host `dispatch` replaces contents from its input at `host.rs:1928,1937–1938` | 1 |
| `delivery_frontiers` `room.rs:72,136` | Sources and receivers still seeking delivery | `reset_routes` clears, reconcile clears and fills from files, watches and publications. `room.rs:157,1502,1536,1546,1616` | 2 |
| `repair_at` `room.rs:73,137` | Next required route-repair time | `reset_routes` and reconcile clear it. Reconcile sets it only if absent. `room.rs:159,1416–1419,1630–1635` | 2 |
| `failed_data_pairs` `room.rs:74,138` | Unordered pairs whose assigned byte path failed | `room_data_state`, `failed_pair`, `reset_routes`, reconcile. Cleared on reset or no waiting bytes, filtered on repair or lost confirmation. `room.rs:160,1523,1627,1676–1695` | 3 |
| `files` **SHARED** `room.rs:75,139` | File offers, receivers and their byte routes | `remove_message_files`, `file_command`, `finish_file`, `refuse_byte_branch`, reconcile. `reset_routes`, `service_endpoint`, `forwarding_available`, `retire_byte_pair` mutate trees via `byte_trees_mut`. `room_data_state` and `failed_pair` call `retire_byte_pair`. `room.rs:151,472–553,1443,1534,1684` | 9 |

**Activity.** An entry starts with derived `Default` at any of the six entry-creation sites. Retire or reconciliation removes the whole entry, including its fields. The table gives additional field-level retirement. `room.rs:22–32,446,616,739–742,1042–1046,1314,1351,1395,1446`

| Field and location | Fact held | Field writers and retirement | Readers |
|---|---|---|---:|
| `handoffs` **SHARED** `room.rs:24` | Predecessor and target for pending viewer transitions | `handoff` appends, retargets or removes. `join_watch`, `subscribe`, reconcile remove. `room.rs:910–925,1051,1285,1316,1449` | 5 |
| `reading` `room.rs:25` | Session has browsing active | `browse` sets either value. `room.rs:617` | 5 |
| `file_observation` **SHARED** `room.rs:26` | Current availability query | `observe_files` replaces or clears, `browse` clears on exit, reconcile clears on disconnect. `room.rs:619,647,1462` | 1 |
| `watch_subscriptions` **SHARED** `room.rs:27` | Watch ID → mode | `join_watch` inserts/removes. `stop_watch`, retire, reconcile remove. `room.rs:1042–1049,1071,1398,1456,1467` | 8 |
| `watching` **SHARED** `room.rs:28` | Screen ID → optional presentation helper | `subscribe` inserts/removes. `unpublish`, `transfer_source`, reconcile remove. Reconcile can clear just the helper. `room.rs:1163,1268,1324–1326,1455,1470–1475` | 10 |
| `voice` **SHARED** `room.rs:29` | Joined session’s mute/deafen state | `set_voice` installs or clears. Reconcile clears for a non-peer. `room.rs:1351,1454` | 4 |
| `relay_capacity` `room.rs:30` | Optional per-session allowance | `set_relay_capacity` replaces or clears. `room.rs:446` | 3 |
| `next_interaction_at` `room.rs:31` | Earliest next reaction time | `commit_reaction` replaces it after a successful commit. `room.rs:739–742` | 1 |

| Nested field and location | Fact held | Creation, writers and retirement | Readers |
|---|---|---|---:|
| `SourceHandoff.predecessor` `room.rs:36` | Original view source | Created by `handoff` at `room.rs:924`. Retired with handoff. Subsequent writer found none | 2 |
| `SourceHandoff.target` `room.rs:37` | Current successor | Created by `handoff`, rewritten there at `room.rs:917`, retired with handoff | 4 |
| `FileObservation.id`, `.keys` `room.rs:42–43` | Observation identity, ordered message/attachment keys | Both created by `observe_files` at `room.rs:647–650`, replaced or retired with observation | 1 each |
| `Watch.replace_id`, `.source` `room.rs:48,52` | Claimed predecessor, watch source | `start_watch` installs both at `room.rs:896–905`. Last until watch removal. Subsequent writer found none | 1, 2 |
| `Watch.user_id`, `.session_id` `room.rs:50–51` | Owning user and session | Same creation and retirement. Subsequent writer found none. `room.rs:901–902,1069,1385,1431` | 2, 10 |
| `Watch.playback` `room.rs:53` | Playback state and timeline identity | `start_watch` creates, `update_watch` replaces on same timeline. Retired with watch. `room.rs:904,954–957` | 3 |
| `Watch.byte_source` **SHARED** `room.rs:56` | Requested byte provider | `start_watch`, `set_watch_byte_source`, retire, reconcile. Cleared when provider retires or leaves peer set. `room.rs:905,977,1392,1439` | 7 |
| `Watch.bytes` **SHARED** `room.rs:49` | Committed root/branches and refusals | `start_watch` creates. `set_watch_byte_source`, `refuse_byte_branch`, reconcile and the four `byte_trees_mut` consumers above mutate it. Retired with watch. `room.rs:153,509,900,976,1540–1548` | 5 |

**Returned state.** `recipient` constructs every `RoomRecipient` field at `room.rs:277–329`. Subsequent in-file field writers found none. The projection owns the returned views at `room.rs:419`. A snapshot has separate storage, constructed for example by `recipient_snapshot` at `host.rs:588–592` or `summary_snapshot` at `remote.rs:819–820`. Returned fields retire when their owning value drops. Counts exclude generated clone and serde implementations.

| Type and fields, in declaration order | Facts held, in the same order | In-file readers per field |
|---|---|---|
| `RoomRecipient.handoffs`, `screen_helpers`, `transit_endpoint` `room.rs:95–98` | Pending transitions, selected screen helpers, recipient’s service role | 0, 0, 0 |
| `watch_subscriptions`, `watch_bytes`, `can`, `reading` `room.rs:99–104` | Watch modes, byte instructions, permissions, browsing state | 1, 0, 2, 1 |
| `file_availability`, `relay_override`, `members`, `files`, `subscriptions` `room.rs:106–111` | Observed availability, capacity override, visible grants, file instructions, requested publication IDs | 0 each |
| `RoomSnapshot.watch_activities`, `watch_subscriptions`, `watch_bytes`, `files` `room.rs:81–84` | Shared watches, recipient modes, watch byte plans, file plans | 0 each |
| `room`, `publications`, `voice`, `subscriptions` `room.rs:85–88` | Room description, publication views, voice participants, recipient publication IDs | 0 each |

**Loop state.** Each named local below has one containing reader function, also its only local writer. Ranges show creation through last use or transfer. A loop binding for a single item expires at iteration end. No local crosses an await. `room.rs:156–1725`

| Function and location | Locals retained across iterations, and their ends |
|---|---|
| `service_endpoint` `room.rs:177–192` | `previous` and its `session` identify the departing service across both retirement loops. `retired` is the endpoint copy passed to reconciliation, then dropped. |
| `project` `room.rs:332–430` | `views` supplies watch viewers, picture visibility and recipients, then moves into `projection`. `projection` accumulates retained frontiers and is returned. `waiting` is the requested-pair map for the frontier loop. |
| `forwarding_participants`, `relay_sessions` `room.rs:559–597` | `participants` accumulates media, file and watch sessions and is returned. `active`, `candidates` accumulate different eligibility sets and are returned. `service` is the comparison ID. |
| `subscriptions`, `retire_byte_pair` `room.rs:1363–1379,1684–1689` | `requested` accumulates screen and voice IDs and is returned. `assigned` ORs removal results across every tree and is returned. |
| Reconcile, eligibility `room.rs:1410–1501` | `transit_endpoint` saves the incoming service role through line 1485. `repair_due` survives through retry at 1576. `needs_repair` accumulates through 1631. `readable` governs retention through 1447. `peers` supplies sanitation and moves into `routable` at 1484. `service` remains available through the relay filter. |
| Reconcile, demand and graph `room.rs:1478–1536` | `requested` survives through subscriber selection at 1572. `new_relays`, `active`, `routable`, `connected`, `limits`, `neighbors` hold eligible new relays, existing participants, allowed sessions, connected subset, room limits and confirmed adjacency. Last uses are 1616, 1513, 1559, 1625, 1584 and 1616 respectively. |
| Reconcile, byte routes `room.rs:1512–1549` | `relays`, `kinds`, `offered` supply publication routing through 1609–1616. `byte_relays`, `byte_neighbors` survive file routing and all watches through 1547. `waiting_bytes` starts with file demand, ORs each watch result, and is read at 1627. `receivers`, `source`, `parents` are per watch, with parents moved into `commit`. |
| Reconcile, media `room.rs:1550–1626` | `reserved` counts directed screen-relay uses across publications. Per-publication `helpers`, `subscribers`, `screen_limits`, `carried` survive the nested flow/reservation work where applicable and expire at iteration end. `screen_limits.shared` accumulates receivers inside the inner loop. |
| Remaining loops `room.rs:161,180,425,482,486,911,1070,1163,1386,1396,1433,1448,1465,1505,1526,1696,1702` | Each traverses an argument, room field, borrowed collection or iterator. Additional independently retained mutable local accumulators beyond the rows above: found none. |

## 3. Jobs

All production entry points are synchronous. Awaits, channel operations, timer handles and blocking waits in these jobs: **found none**. Time-dependent jobs consume a caller-supplied `now` or return a deadline. External calls below name domain operations, excluding ordinary collection, iterator, clone and serde operations. `room.rs:115–1725`

| What the caller gets | Functions | State owned, other jobs touched, external calls |
|---|---|---|
| A room with an access decision or management result `room.rs:125,143,202,746–796` | `new`, `policy`, `authorize`, `enter`, `update`, `invite`, `invitation`, `revoke` | Owns policy and initial runtime construction. Routing setters also write policy. Calls `Uuid::new_v4`, `RoomState::{reads,manages,enter,update,invite,invitation}`, `supports_audio_send_bitrate`. `enter` passes the caller’s retry map and time through. |
| A room-wide projection with session-specific visibility and instructions `room.rs:115–121,228–431` | `reads`, `manages`, `projection`, `recipient`, `project` | Owns output records. Reads policy, history markers, browsing, media, watches, reactions’ containing publications and routes. Calls `FileRoom::{available,plans}`, policy permissions/read/manage, `RoomSummary::from_policy`, publication delivery/flows and `RoomProjection::requested_pairs`. |
| Browsing state, attachment availability and file participation `room.rs:472,516–558,609–652` | `remove_message_files`, `file_command`, `finish_file`, `reading`, `browse`, `observe_files` | Owns reading, observation and file participation. Uses admission and room ID. Calls `FileRoom::{remove_messages,remove,install}`. `file_command` can return `HistoryRequest::Attachment` for the host to complete. |
| An authorized history read, seek or send request `room.rs:798–855` | `history`, `seek_history`, `chat` | Owns returned requests and draft. Reads policy and identity. Calls `MessageDraft::new`. Storage completion is outside these functions. |
| A validated reaction event, committed count and next eligible time `room.rs:654–744` | `reaction`, `publication_reaction`, `publication_reactions`, `commit_reaction` | Owns cooldown and publication reaction counts. Reads policy, endpoint presence and publication kind. Calls `Uuid::new_v4`, policy `reads`, reaction counter `add`. |
| A watch, its playback, viewer mode, provider instructions and pending successor `room.rs:857–1074` | `start_watch`, `handoff`, `watch_owner`, `watch_user`, `update_watch`, `set_watch_byte_source`, `validate_watch_byte_source`, `watch_receivers`, `watch_byte_pairs`, `watch_byte_plans`, `join_watch`, `stop_watch` | Owns watch records, mode and handoff intent. Uses admission, screen subscriptions, endpoint capability and byte routes. Calls source/playback `validate`, `Endpoint::online_peer`, `ByteTree::{default,clear_branches,branch}`. |
| A screen or voice publication and the set of sessions requesting it `room.rs:1076–1380` | `publication`, `publish`, `unpublish`, `owned_screen`, `set_screen_direct_limit`, `set_title`, `set_paused`, `transfer_source`, `subscribe`, `voice`, `voice_joined`, `set_voice`, `subscriptions` | Owns publication identity/metadata, voice, screen requests, helper choice and viewer order. Uses admission, endpoint capability, pending handoffs and relay limit constant. Calls `validate_video_settings`, wire `title`, `Publication::{new,set_paused,transfer_source}`, `Endpoint::online_peer`. |
| Eligible relays, byte plans, media flows and next repair time `room.rs:147–200,433–471,475–515,559–608,1403–1645,1656–1725` | `set_service_relay_preference`, `byte_trees_mut`, `reset_routes`, `service_endpoint`, `selected_service`, `set_default_relay_capacity`, `set_relay_capacity`, `relay_limits`, `set_writer`, `forwarding_available`, `refuse_byte_branch`, `forwarding_participants`, `relay_sessions`, `media_sessions`, `reconcile_with_pairs`, `next_route_deadline`, `flows`, `room_data_state`, `retire_byte_pair`, `failed_pair`, `commit_ready_switches`, `flow_state` | Owns writer/service roles, relay settings, route evidence, frontiers and repair time. Reads and prunes the other live jobs’ records. Calls file demand/reconcile/route/frontier/wait/refusal methods, byte-tree branch/commit/refusal/retirement methods, publication route/reset/feedback/switch/deadline methods, `Endpoint::online_peer` and service-kind `media`. |
| Removal of a departing session’s room activity `room.rs:1382–1401` | `retire_session` | Removes owned publications, watches and session activity, clears provider references and prunes other sessions’ watch modes. External domain calls: found none. |

## 4. Lifetimes

“Not found” denotes a release path absent from the inspected code. Dropping a Rust owner releases its owned in-memory values. A session command to leave, stop or unsubscribe is listed under cancellation where supplied. `room.rs:23–112,125–141`

| Resource and holder | Normal release | Error or loss | Cancellation | Owner drop |
|---|---|---|---|---|
| Activity entry `room.rs:446,616,741,1044,1314,1351` | `retire_session` 1395 | Reconcile removes unreadable session 1446 | Separate entry cancellation not found | Runtime map |
| Availability observation, `Activity.file_observation` `room.rs:647` | Replacement or empty keys 647 | Disconnect 1462, unreadable session 1446 | Browse off 619 | Activity |
| File participation and branches, `files` `room.rs:516–553` | Disable/remove 533,550, message removal 473 | Reconcile 1443, refusal 505, pair/service retirement 181,1687 | Disable command 526–534,546–551 | `FileRoom` |
| History/attachment requests, returned by value `room.rs:527,805,823,842` | Moved to caller. File completion reaches `finish_file` at `host.rs:2140,2148` | Construction can return `Err` before transfer at `room.rs:820,844–853`. Post-transfer release here not found | not found | Returned request’s owner |
| Reaction event and cooldown `room.rs:690–696,739–742` | Event transferred to caller, cooldown superseded by next commit | Validation errors precede event creation 664–688, counter error precedes cooldown 732 | not found | Event owner and activity respectively |
| Watch and its byte tree `room.rs:896–907` | Replacement/stop 894,1069 | Owner loses readability 1431, provider loss 1392,1439. Provider replacement clears branches 976 | `stop_watch` 1057 | Watch map |
| Watch-mode subscription `room.rs:1042–1049` | Stop 1070, retire/prune 1395–1399 | Non-peer loses peer mode 1456, missing watch pruned 1467 | `join_watch(None)` 1048 | Activity |
| Pending source handoff `room.rs:912–925` | Retargeted or consumed by join/subscribe 917,1053,1316 | Missing target pruned 1449 | Predecessor unsubscribe 1053,1285–1287,1316 | Activity |
| Screen/voice publication and logical flows `room.rs:1128–1149` | Unpublish 1162, voice leave 1357, retire 1383 | Peer loss 1444, route reset/transport failure 165,184,1697 | Unpublish or voice leave | Publication map |
| Screen request, helper and viewer order `room.rs:1314–1326` | Unpublish 1163, transfer removes target’s request 1268 | Reconcile clears requests, dead IDs and ineligible helpers 1455,1470–1475 | Unsubscribe removes order and request 1321,1326 | Activity and publication |
| Voice membership `room.rs:1351` | Leave or session retirement 1351,1395 | Peer loss 1454 | `set_voice(joined=false)` 1351 | Activity |
| Service role and route evidence `room.rs:169–193` | Replace/withdraw service, retire previous tree and publication proof 177–192 | Offline service filtered 1411–1415 | Reset 156–166 | Runtime |
| Writer role `room.rs:468–470` | Replacement 469 | not found | not found | Runtime |
| Failed byte pair and repair deadline `room.rs:1676–1681,1631–1635` | Ready 1678, due 1416–1419, no waiting demand 1627–1635 | Pair failure removes old data-failure mark 1692–1695, lost confirmation prunes 1523 | Route reset 159–160 | Runtime |
| Frontiers, projections and iterator borrows `room.rs:151,332,423–430,1502,1656` | Frontier rebuild/reset, projection returned, iterators exhausted or dropped | not found | Dropping iterator ends borrow | Runtime or returned-value owner |
| Spawned tasks, sockets, channels, timer handles, permits, capture handles, leases `room.rs:59–76,115–1725` | found none | not found | not found | No such holder found |

## 5. Joints

| Jobs meeting | Call, shared fact or required order |
|---|---|
| Admission → command jobs `room.rs:202,442,501,525,615,631,664,767,780,785,790,804,817,841,868,945,968,1038,1063,1091,1241,1281,1350` | Each listed command checks `authorize` before its protected operation. A selected service sender takes the separate refusal path at 500. Management checks use the same room policy that grants and revocation change. |
| Admission → routing and views `room.rs:196,257–270,307–309,1421–1447` | Policy controls service selection, recipient presence/permissions, readable sessions and peer pruning. Reconcile derives readable sessions before removing their activities. |
| Browsing/files ↔ views/routing `room.rs:233–245,259,309–318,366,378,561,582,1443,1462,1487,1534–1537` | Projection calls `relay_limits`, file availability/plans and `reading`. Browsing gates picture and observation, adds relay candidates and affects retiring-service eligibility. File demand adds participants, and file waiting/frontiers seed route repair. |
| Watches ↔ screens `room.rs:890–895,910–925,1051–1054,1282–1291,1314–1317` | Handoff inspects both subscription kinds. Replacement records the successor before stopping the predecessor. Either subscription API can consume a pending transition. Host cross-kind stop/unpublish calls `handoff` before removal at `host.rs:869–877,887–898`. |
| Watches ↔ routing ↔ views `room.rs:151–153,260,288–306,338–361,506–512,562,997–1027,1538–1548` | A watch owns provider intent, routing writes its tree, and `watch_byte_plans` reads both. Only peer-mode viewers enter byte demand. Service retirement, reset and refusal act on watch and file trees. Projection publishes viewer IDs from recipient modes. |
| Media ↔ reactions `room.rs:676–678,699–717,727–735,1162` | Validation reads publication identity/kind. Commit looks up the ID again, changes its counter, and reads back the snapshot before setting cooldown. Removal between calls can make commit fail. |
| Media ↔ routing `room.rs:559–606,1317–1326,1363–1379,1478–1484,1550–1625,1656–1667` | Voice and screen demand supply participants and subscribers. Helper choice changes flow presentation. Reconcile snapshots requested subscriptions after pruning, subtracts a screen’s existing reservations, plans against other screens’ reservations, then adds its resulting reservations back. |
| Routing → views `room.rs:245,261–268,333,395–411,420–428` | Capability filters projected relay IDs. Service visibility requires assigned work. Selected decoded flow or delivery failure determines audience state. `project` filters stored frontiers against the new projection’s requested pairs. |
| Host/session retirement ↔ live jobs `room.rs:1382–1401,1431–1476` | Retirement removes owned maps before pruning watch modes. Reconcile also prunes screen requests, helpers, handoffs, voice and observations using current policy and endpoint inputs. |
| Service replacement ↔ routing `room.rs:176–193,1409–1419,1485–1495` | Previous endpoint proof is retired and reconciliation sees a disconnected copy before the new transit value is installed. Reconcile saves the incoming role before filtering live transit. |
| History ↔ host/views/files `room.rs:363–364,472–473,526–534,798–855` | Host seeds/advances history markers, projection copies them, file requests carry message/attachment keys, and message-range removal retires file state. `host.rs:1597–1602,1810–1812,2140–2148` |
| Re-read after an await `room.rs:960–978,1241–1266,1282–1318,1403–1637` | found none. Provider, transfer and subscription paths repeat lookups synchronously. Reaction validation/commit and file request/completion are separate host calls. |

## 6. Repeated shapes

Ranges below are inclusive source blocks of at least six physical lines. They identify the matching operation and the operands that differ.

| Locations | Repeated shape and difference |
|---|---|
| `room.rs:156–166,176–185,481–494,1692–1698` | Visit byte trees and then publications to change route state. Operations are reset, retire endpoint, restore forwarding eligibility, and fail pair. The last uses a byte-tree helper. |
| `room.rs:249–261,1012–1026` | Derive a recipient-specific delivery plan from session identity and room state. The former aggregates file/watch plans, the latter derives one watch branch. |
| `room.rs:624–638,947–953,1172–1178,1219–1225` | Look up an entry and require the state/owner needed for the command. Maps and failure values differ. |
| `room.rs:798–810,812–828` | Authorize read and construct a room-keyed history request. `Read` carries before/inline flags, `Seek` checks the cursor and excludes the caller’s author ID. |
| `room.rs:938–958,960–979` | Authorize a watch update, verify owning session, validate or compare replacement data, then assign. Playback preserves timeline, provider change clears branches. |
| `room.rs:1057–1073,1155–1164` | Check owner if present, remove the source, strip its ID from session subscriptions. Missing watch succeeds, missing publication returns `false`. |
| `room.rs:1041–1054,1314–1326` | Change a session’s subscription map and remove resolved handoffs. Watch stores mode, screen stores helper and also maintains viewer order. |
| `room.rs:1096–1105,1204–1209` | Map an optional name through wire `title` and transpose validation failure. Explicit title setting also filters blank strings. |
| `room.rs:1172–1183,1219–1229,1241–1248` | Require an existing publication, matching owner and screen kind/metadata before editing or transfer. The final operation and error strings differ. |
| `room.rs:1385–1400,1431–1441,1465–1472` | Retain eligible watches, clear ineligible provider references, retain subscription IDs against surviving sources. Retirement compares one departing ID, reconciliation uses derived sets. |
| `room.rs:1538–1548,1604–1625` | Build per-source demand/limits, reconcile delivery, collect frontiers and accumulate outstanding work. Byte trees report waiting receivers, publications report repair demand. |
| `room.rs:1579–1584,1619–1625` | Traverse a screen’s relay flows and adjust directed-pair reservations around planning. First subtract existing use, then add resulting use. |

## 7. Guards, fallbacks and numbers

Counts distinguish source sites from policies. Several sites can implement one policy.

| Kind | Count and counting rule |
|---|---|
| Early returns `room.rs:208–1365` | **41** explicit `return` sites, including closure returns: **36** `Err`, **3** `Ok`, **1** `None`, **1** empty set. Explicit early return labelled unreachable/impossible: **found none**. Five separate `unwrap()` assumptions occur at `room.rs:974,1119,1265,1317,1581`. |
| Caught errors `room.rs:717,1425` | **1** discarded result error via `.ok()` when listing publication reactions. **1** authorization result converted to a membership predicate with `.is_ok()`. |
| Retries `room.rs:752–754,871–880,1523–1524,1576–1578` | **1** idempotent start replay, **1** due-repair pass with two effects: reconsider failed byte pairs and call `retry_required` on publications. **1** caller-owned admission retry map passed through. Local retry loops: **found none**. |
| Timers and deadlines `room.rs:20,671,742,1416,1631–1644` | **0** timer handles, **2** locally maintained time thresholds, **1** minimum over delegated publication deadlines and the room deadline. |
| Queue and count limits `room.rs:443,594,639,883–896,1123–1128,1192,1256–1262` | Queue bounds: **found none**. **3** explicit upper-bound validation sites for session relay capacity, observed-key count and screen direct limit. **2** source cardinality rules: one watch per session and one publication per session/kind. Transfer also checks the latter. Zero effective relay allowance excludes new candidates. |
| Missing-value defaults `room.rs:94–106,275–326,446,594,616,741,1044,1314,1351,1365,1507–1508,1518,1544,1556,1599,1622` | **16** explicit default-combinator sites: 11 `or_default`, 4 `unwrap_or_default`, 1 `unwrap_or`. Additionally **4** serde field defaults, **1** explicit empty-set return for missing activity, and **3** empty-vector branches for unauthorized output. |

| # | Site and case | Producer of the condition or input |
|---:|---|---|
| 1 | `room.rs:207–217` Missing read grant yields hidden/unavailable or access-required. Manage also needs manager status. | `revoke` removes a grant at `room.rs:789–794` |
| 2 | `room.rs:261–270` Hidden unauthorized recipient omitted unless this session has service work. | `update` supplies hidden policy at `room.rs:757–772`, service role set at `room.rs:192` |
| 3 | `room.rs:401–410` Screen audience defaults to preparing until failure or selected decoded proof. | `subscribe` records viewer at `room.rs:1324`, `flow_state` supplies feedback at `room.rs:1724` |
| 4 | `room.rs:443–446` Per-session relay override above 20 rejected. | Capacity input from `host.rs:832`, maximum defined at `access.rs:67`. In-file producer of an oversized override: found none |
| 5 | `room.rs:500–511` Unassigned watch branch or root trying to refuse is rejected. | Refusal command at `host.rs:782–783`, assigned branches committed at `room.rs:1542–1545` |
| 6 | `room.rs:590–596` Missing override uses room capacity, zero excludes new relay candidacy. | `set_relay_capacity` stores `None` or zero at `room.rs:446`, room default set at `room.rs:434` |
| 7 | `room.rs:632–638` Observation requires active reading. | `browse(false)` at `room.rs:617`, session removal at `room.rs:1395` |
| 8 | `room.rs:639–646` Observation rejects excess keys, nil IDs and sequences outside `1..=i64::MAX`. | Keys and observation ID supplied at `host.rs:766–771`. Bound is page size × attachment limit at `wire.rs:1013–1014`. In-file producer of invalid keys: found none |
| 9 | `room.rs:665–667` Reaction must belong to the interaction allowlist. | Reaction input at `host.rs:1724`. In-file producer of an invalid string: found none |
| 10 | `room.rs:668–674` Reaction before cooldown expires gets `rate_limited`. | `commit_reaction` sets event time plus 800 ms at `room.rs:742`, `conversation.rs:18` |
| 11 | `room.rs:679–687` Person target needs a connected readable endpoint. | `revoke` removes readability at `room.rs:794`, endpoints supplied to `reaction` at `room.rs:660` |
| 12 | `room.rs:703–717` Missing/non-screen publication cannot supply reaction state. List drops the error. | `publish` accepts voice at `room.rs:1106–1109,1145`, `unpublish` removes an ID at `room.rs:1162` |
| 13 | `room.rs:791–794` Revocation requires private access and a non-manager target. | `update` accepts access policy at `room.rs:762–772`, revoke target supplied at `host.rs:2058` |
| 14 | `room.rs:819–822` Seek cursor above `2^53−1` rejected. | `after` supplied at `host.rs:1791`. In-file oversized-cursor producer: found none |
| 15 | `room.rs:871–880` Replayed watch start succeeds only for matching session, predecessor, source and timeline. | First start installs identity at `room.rs:896–905`, repeated start can enter at `host.rs:852` |
| 16 | `room.rs:883–895` Explicit predecessor must be the owner session’s current watch. | Prior start at `room.rs:896`, prior stop at `room.rs:1069` |
| 17 | `room.rs:950–957` Playback update rejects a different owner or timeline. | `start_watch` sets session and playback at `room.rs:902–904`, update input at `host.rs:863` |
| 18 | `room.rs:987–993` Byte provider must be an online peer of the same user. | Provider input at `host.rs:852,867`, endpoint lookup at `room.rs:988–991` |
| 19 | `room.rs:1092–1095,1131–1139` Voice rejects a screen source, new screen requires one. | Kind and optional source passed independently at `host.rs:880–886` |
| 20 | `room.rs:1106–1108` Voice publication requires joined voice. | `set_voice(false)` clears membership at `room.rs:1351`, new activity defaults at `room.rs:22–29` |
| 21 | `room.rs:1109–1127` Existing ID must match owner/kind. Second publication of same session/kind is rejected. | Prior `publish` inserts identity at `room.rs:1128–1148` |
| 22 | `room.rs:1191–1195` Explicit screen direct limit must be `1..=20`. | Limit supplied at `host.rs:903`, maximum at `access.rs:67`. In-file invalid-limit producer: found none |
| 23 | `room.rs:1249–1262` Transfer needs an online same-user target without another screen. | Existing target screen created at `room.rs:1128`, target session supplied at `host.rs:914–916` |
| 24 | `room.rs:1282–1292` Unsubscribe from an absent screen can still consume a predecessor handoff. | `handoff` records predecessor at `room.rs:924`, host hands off before unpublishing at `host.rs:887–898` |
| 25 | `room.rs:1293–1307` Screen viewer must differ from owner. Helper must differ from viewer, match user and be online. | `publish` sets owner at `room.rs:1143–1145`, helper resolved at `host.rs:919–932` |
| 26 | `room.rs:1410–1419,1485–1495` Lost service eligibility filters transit. Retiring service and hosted writer have separate routability checks. | `service_endpoint` marks old endpoint disconnected at `room.rs:186–192`, `set_writer` supplies hosting mode at `room.rs:468–469` |
| 27 | `room.rs:1431–1475` Unreadable owners, non-peers, disconnected observations, missing source IDs and ineligible helpers are pruned differently. | `revoke`, `stop_watch`, `unpublish`, and endpoint inputs at `room.rs:794,1069,1162,1405` |
| 28 | `room.rs:1523–1548,1627–1629` Failed byte pair excluded from adjacency until due, unconfirmed, ready or no bytes remain waiting. | `room_data_state(false)` records failure only after retiring an assigned pair at `room.rs:1676–1681` |
| 29 | `room.rs:1576–1578,1625–1644` Outstanding repair gets a five-second deadline, preserved while pending. Earliest publication/room deadline wins. | `publication.needs_repair` and surviving failed byte pairs at `room.rs:1625–1633`, duration at `room.rs:20` |
| 30 | `room.rs:1715–1724` Flow feedback requires matching flow ID, sender and receiver. | Reports enter at `host.rs:2073–2079`, publication reconciliation changes assignments at `room.rs:1605–1614` |

**Could not establish.** Static source establishes where inputs enter, which conditions are representable, and which state this file changes. It does not establish how often a guard fires, whether an external client has sent a particular invalid value, or when a caller actually schedules a returned deadline. Repository-wide reader counts for exported records and release of requests after ownership leaves the inspected code were outside the file-bounded count. `room.rs:80–111,527–534,798–855,1639–1645`