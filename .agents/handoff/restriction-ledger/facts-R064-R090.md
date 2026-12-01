# Facts, share left-03 (R064 to R090), read at the merge of Codex's line through f55486e7

State of each item in today's code. Condensed from the reader's table, which split each dossier into its items.

| id | item | state | today | changed by |
| --- | --- | --- | --- | --- |
| R064 | Export limited to the loaded window; no search; no resume | present | `ChannelRoomControls.tsx:446`; `history.rs:16` `HISTORY_WINDOW = 1000`; `transfer-storage.ts:17-21` | |
| R065.1 | `begin()` keeps a Starting or Ready launch whatever is asked | present | `prototype/channel-server/src/app_domain.rs:412-417` | |
| R065.2 | Hosting mode seeded once | present | `main.rs:59`; `channel.rs:1048` | |
| R065.3 | A public tunnel's exit ends the whole launch | present | `app_tunnel.rs:412`, `:280` | |
| R065.4 | Local HTTPS refuses an address not in the LAN list (IPv4 only) | present | `web.rs:53`; `app_domain.rs:715` | |
| R065.5 | Local mode replaces the ICE servers with LAN STUN | present | `app_domain.rs:512-528` | |
| R065.6 | The Server refuses a new site without an owner key | present | `main.rs:78` | |
| R065.7 | The Server refuses to start when `PIIK_ENV` is set | present | `main.rs:52-53` | |
| R066 | Reactions: one per 800 ms, enforced twice | present | `conversation.rs:26`; `room.rs:671,742`; `room-interactions.ts:108-111` | |
| R067 | Receiver quality is not reported live to the writer | present | `wire.rs:273` `FlowState` only | |
| R068 | One room export at a time; a busy database fails it | present | `session.rs:335`, `:3126,3169,3176` `room_busy`; `storage.rs:102-106` | |
| R069 | Live HLS playlists over 64 KiB refused | changed (renamed constant, same rule) | `reader.rs:264-269,770-773` with `RANGE_BYTES` | `da41ef7c` |
| R070 | Browser pooling needs the legacy API, two codecs, two fixed layers | present | `browser-encoding-output.ts:6-18`; `browser-encoding-stats.ts:24` | |
| R071 | Browser relays decode and re-encode | present | `docs/adr/0016-shared-rust-core.md:43`; `media.ts` | |
| R072.1 | 60 MB fragment bound | present | `wire.rs:19` | |
| R072.2 | Media type limited twice (128 Core, 256 App) | changed | the Core's check is gone; the App's 256 stays (`reader.rs:346`, `wire.ts:42`) | `da41ef7c` |
| R072.3 | Cookie count and size refusal | present | `page_media.rs`: 128 cookies, 16384 bytes | |
| R072.4 | Whitespace refusal on a watch URL | present | | |
| R072.5 | `read_metadata` offset pre-check | present | `reader.rs:95` | |
| R072.6 | MPD reply 256 KiB literal | present | `mpd_selection.rs:60-61` | |
| R072.7 | Page candidates, frames, bridge children capped at 128, dropped silently | present | `page_media.rs:139,143,170,187,216` | |
| R072.8 | 32 and 32 projected choices | present (not rechecked) | `page_media.rs`, `app-link.ts` | |
| R072.9 | 64 pending page commands, then `page_player_busy` | present | `page.rs:272-273` | |
| R072.10 | Direct mode closes the whole page on a source change | unclear | | |
| R073.1 | Voice settings disabled when the room is unavailable | present | `ChannelVoiceSettings.tsx:72,78` | |
| R073.2 | Source-audio controls disabled while paused | present | `ChannelShareControl.tsx:396,399,402` | |
| R073.3 | Popovers close on any change of `disabled` | present | `ChannelShareControl.tsx:239` | |
| R073.4 | The Native watch page hides under any open dialog or popover | present | `use-watch-page-slot.ts:43` | |
| R073.5 | The website's film stops on a tab switch or scroll, no resume | present | `player.js:107`, `:121-123` | |
| R073.6 | OS reduced motion locks the page's own switch | present | `main.js:62,216` | |
| R074.A | The text participant reads one room for each instance | present | `text-participant.ts:89`, `:195-196` | |
| R074.B | One current site for a page or App window | present | `app_windows.rs:372-455` | |
| R075 | An excluded app's exit ends all source audio | present | `audio.rs:305`, `:344,479,581,641` | |
| R076 | Server forwarding off by default | present | `main.rs:66` `PIIK_CHANNEL_SERVICE_TRANSIT` false | |
| R077 | The room writer refuses at 64 unanswered replies | present | `remote.rs:690-691` | |
| R078 | Custom feedback sounds limited to three seconds | present | `feedback-clip.ts:4` | |
| R079 | Route changes and relay trials run one at a time | present | `publication.rs:9,21`; `discovery.rs:14` | |
| R080.C09 | Five-second repair cooldown | present | `room.rs:20` | |
| R080.C26 | 90,000-tick media gap window | present | `incoming.rs:20` | |
| R080.C38 | Tunnel startup timeout of 30 s | gone | | `0652f913` |
| R080.C48 | Website's 5000 ms release-metadata abort | present | `site/main.js:24-25` | |
| R080.C52 | `waitForState` fixed at 10 s | present | `session.ts:2027-2033` | |
| R080.C41 | Updater timeouts (four) | gone | the updater is removed | `f55486e7` |
| R081.C08 | Offline rooms withdrawn from the directory through `known_sessions` | present | `remote.rs:227,526,535,738,741` | |
| R081.S1 | Narrowing the creation policy takes existing guest rooms offline | present | `channel.rs:952,1048,1072` `room_creation_restricted` | |
| R081.C09 | Revoke refused outside private rooms | present | `room.rs:789-795` | |
| R082.1 | 64 mentions in a message | present | `history.rs:19,99` | |
| R082.2 | `pageChangeLimit = 100` | present | `room-history.ts:44,128,143` | |
| R082.3 | `maxHistoryBytes` 4 MiB | present | `message-history.ts:43` | |
| R082.4 | `findUnreadMessage` retries twice | present | `session.ts:1693` | |
| R082.5 | Last seven reactions shown | present | `room-interactions.ts:193` | |
| R082.6 | Three chat overlay lanes | present | `room-interactions.ts:38,179` | |
| R082.7 | Image preview: closed list of four types | present | `protocol.ts:79` | |
| R082.8 | Markdown subset without image, table, heading, rule | present | `ChannelMessageContent.tsx:12` | |
| R082.9 | Same-digest thumbnail refusal | present | `history.rs:250,292-304` | |
| R083 | One pair attempt under three 20 s clocks | present | `transport.rs:31`; `transport.ts:18,151,403`; `peer.rs:2249,2719-2720` | |
| R084 | NAT prediction budgets and scope fixed | present | `linear.rs:151,156`; `preparation.rs:383`; `linear-ice-candidate.ts:12` | |
| R085 | App link requests: single slots and fixed deadlines | present | `app.rs:71,1807-1808,2438-2439,2480`; `app-link.ts:33,747` | |
| R086 | Remote keyboard: closed key-code tables | present | `keyboard.rs:129,169,286` | |
| R087.A | A workspace popup's own new windows are always denied | present | `app_windows.rs:546-550` | |
| R087.B | Links with userinfo are neither loaded nor opened | present | `app_windows.rs:440` | |
| R087.C | The page player denies every website permission | present | `page.rs:1326,1333` | |
| R088 | No cloud checks on branches or pull requests | present | `.github/workflows/repository-hygiene.yml:3-8`, `:364` | |
| R089.1 | Room password spacing keyed by member | present | `access.rs:252-253` | |
| R089.2 | Remote-control password lockout arms on every attempt | present | `input/mod.rs:1144-1147` | |
| R089.3 | Stored hash must match the exact default profile | present | `access.rs:96,105-107` | |
| R090 | Degree limit of 64 pairs for an endpoint | present | `transport.rs:17` | |

Counts: present 77 items, changed 2, gone 5, unclear 1.
