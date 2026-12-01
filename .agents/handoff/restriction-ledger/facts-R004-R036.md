# Facts, share left-01 (R004, R005, R012 to R036), read at the merge of Codex's line through f55486e7

State of each item in today's code. Condensed from the reader's table. The reader checked each dossier's main
place and did not split every dossier into all its items: R019, R022, R024, R027, R031, R034 to R036 have more
items than rows here.

| id | item | state | today | changed by |
| --- | --- | --- | --- | --- |
| R004 | Media-layer shortcut latch (`direct_attempted`) | changed | `publication.rs` `shortcut_incumbents`, retried when the incumbent parent changes | `e4873f33` |
| R004 | Transport-layer latch (optional demand ignores `retry_after`; one alternative per room) | present | `transport.rs:280-281`, `discovery.rs:648-651` | |
| R005 | `direct_attempted` one-shot | changed | as R004 | `e4873f33` |
| R005 | Screen-only list, stage ladder, C61 gate | present (not rechecked) | | |
| R012 | Whole-playlist refusal for PART, PART-INF, SERVER-CONTROL, unknown URI tags, SAMPLE-AES | present | `prototype/channel-server/src/app_page/reader.rs:551`, `:732`, `:754`, `:756` | |
| R013 | 256 files and 256 MiB of retained copies; 1000 registrations | present | `attachment.rs:42-43`; `file_room.rs:13` `FILE_REGISTRATION_LIMIT = 1000` | |
| R014 | A dynamic MPD is refused on both routes | present | `src/client/channel/watch-dash-media.ts:26` | |
| R015 | PeerTube pinned to one host; closed YouTube host and path list | present | `watch-peertube-source.ts:1,8,16,19,26` | |
| R016 | Enhanced noise suppression needs a 48 kHz context | gone | `voice-participation.ts:451` | `f3a2d672` |
| R017 | Random-port preparation capped at two per process, dropped without a permit | present | `prototype/channel-native/src/peer/preparation.rs:49`, `:586` `try_acquire` | |
| R018 | Watch start refused when the CORS probe cannot read the address | present | `watch-media.ts:238,445,447,462` | |
| R019 | A source replacement turns remote control off; the simultaneous toggle revokes both ways | present | `prototype/channel-native/src/input/mod.rs:244,266`, `:946-951` | |
| R020 | Predicted candidates get one five-second window | changed | the five-second term is gone at sender (`transport.rs:1938-1942`) and receiver; the cap of 16 stays | not traced |
| R021 | Native encode and derive are H.264 only off Windows and Android | present | `capture/mod.rs:275-279` | |
| R022 | Live HLS without program-date-time, or under native playback, is refused | present | `watch-hls-timeline.ts:7,34,66` | |
| R023 | A twenty-second site outage releases captures and voice | changed | Native's clock is gone; the reader says the page's `beginRecovery` and `releaseMedia` remain at `session.ts:654,4097,4185`: TO VERIFY, Codex's `115d6c31` removed the page's timer | `115d6c31` |
| R024 | A. Native `room_data_failed` one-shot latch | present | `peer.rs:780,2247,2264,2302,2312` | |
| R024 | B. Browser `roomDataFailed` latch | present (not rechecked) | | |
| R024 | F. Updater workspace latch | gone | the updater is removed | `f55486e7` |
| R025 | Native H.264 output fixed to Constrained Baseline | present | `prototype/channel-native/src/media.rs:74-81` | |
| R026 | Only the sharer's session controls shared playback | present | `room.rs:951-952,970-971,1065-1066` `not_watch_owner` | |
| R027 | Pausing drops remote-control grants | present | `input/mod.rs:450-460` | |
| R028 | One producer failure disables the whole Browser encoding pool | present | `browser-encoding-pool.ts:47,55,252,354,380,390,420-422` | |
| R029 | 128 sessions, 32 active rooms, 64 rooms, compiled in | present | `identity.rs:11`; `channel.rs:15,17` | |
| R030 | Moving an embedded video needs `moveBefore` | present | `watch-embed-source.ts:28-29,36` | |
| R031 | Capture and page operations refuse each other while one is pending | present | `stage.ts:53,93-94,103,197` | |
| R032 | Capacity growth beyond the room number is not in the product | present | `access.rs:67-68` | |
| R033 | H.264 above Level 5.2 refused on input | present | `media.rs:288` | |
| R034 | Voice shortcuts: closed key list with a required modifier | present | `voice-shortcut-binding.ts:10,18` | |
| R035 | Background voice shortcuts: Windows only, one page, connected, one-second freshness | present | `app_voice_shortcuts.rs:4`; `app-link.ts` `SHORTCUT_ACTION_MAX_AGE_MS` | |
| R036 | WHIP input: local only, send only, no simulcast, H.264, one SSRC | present | `prototype/channel-native/src/peer/transport.rs:276,280,286` | |

Counts: present 29, changed 3, gone 2 (items as the reader split them).
