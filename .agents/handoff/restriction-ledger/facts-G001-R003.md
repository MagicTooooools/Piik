# Facts, share left-00 (G001 to G024, R001 to R003), read at the merge of Codex's line through f55486e7

State of each item in today's code. Condensed from the reader's table.

| id | item | state | today | changed by |
| --- | --- | --- | --- | --- |
| G001 | Receiving an attachment needs OPFS and Web Locks | present | `src/client/channel/transfer-storage.ts:9` throws `file_storage_unavailable` | |
| G002 | The X of a tile is disabled while watch or retry-picture is pending | present | `src/client/pages/ChannelPage.tsx:813`, `:731` | |
| G003 | Chat sends one message at a time per room | present | `ChannelConversation.tsx:232` `sendBlocked`, `session.ts:302` one-slot `outgoingMessages` | |
| G004 | Pull-request runs skip `validate` | present | `.github/workflows/repository-hygiene.yml:364` | |
| G005 | Forwarding default 2, cap 20 | present | `prototype/channel-core/src/access.rs:67-68`; second literal `routes.rs:22` | |
| G006 | A direct shortcut is tried once for good | changed | `publication.rs:24` `shortcut_incumbents`, released when the incumbent parent changes or the pair fails | `e4873f33` |
| G007 | Native encoding execution fixed for the whole share (page lock) | present | `ChannelShareControl.tsx:158`, `:389` `lockedWhileSharing` | |
| G008 | One screen publication per session per room | present | `prototype/channel-core/src/room.rs:1126`, `:1261` `source_already_published` | |
| G009 | The nginx example has no body-size or request-buffering directive | present | `deploy/nginx/piik.conf.example` | |
| G010 | Android ships arm64-v8a and x86_64 only | present | `mobile/android/app/build.gradle:9` | |
| G011 | Site-wide four pending attempts, two per endpoint | changed | the site's four is gone; `transport.rs:19` `ENDPOINT_ATTEMPT_LIMIT = 2` stands | `c508659b` |
| G012 | A stored password hash must carry the exact Argon2 default costs | present | `access.rs:96-106` `valid_password_hash` | |
| G013 | The Browser store refuses every older IndexedDB version | present | `prototype/channel-browser/src/room-host.ts:76`, `:87` | |
| G014 | Backup archives readable only at an exact format version | present | `prototype/channel-core/src/backup.rs:57`, `:97`, `:129`, `:157`, `:242` | |
| G015 | Remote control refused off HTTPS (crypto.subtle) | present | `src/client/channel/input.ts:97` | |
| G016 | Enhanced noise suppression refused off a 48 kHz context | gone | `voice-participation.ts:451` creates the context at the model's rate | `f3a2d672` |
| G017 | A failed source-audio mixer leaves the share picture-only | present | `src/client/media/host-audio.ts:65-69` | |
| G018 | Push to talk only while the page has focus; the App registers toggles only | present | `prototype/channel-server/src/app_voice_shortcuts.rs:6-13` | |
| G019 | Android cannot receive remote control | present | `prototype/channel-native/src/peer/input.rs:39-44` | |
| G020 | Leave and Stop on a watch tile are dead while a join or switch is pending | present | `ChannelPage.tsx:516` | |
| G021 | The share settings panel and Switch source are locked while one setting applies | present | `ChannelShareControl.tsx:189`, `:340` | |
| G022 | Hardware or software encoding fixed for the whole share (same lock as G007) | present | `ChannelShareControl.tsx:158`, `:389` | |
| G023 | Forwarding counts capped at 20 | present | same constant as G005 | |
| G024 | A hosted site cannot restore a deleted room | present | `ChannelRoomControls.tsx:169`, `session.ts:2234` | |
| R001 | The Browser's offer is filtered to H264 and VP8 | present | `src/client/webrtc/video-codec.ts:2-3` | |
| R001 | Metrics codec warning; Native codec list | present (spot check only) | `Metrics.tsx`, `prototype/channel-native/src/media.rs` | |
| R002 | Cap 20, default 2 in Core, Native and page | present | as G005 | |
| R002 | `setForwardingLimit` returns silently out of range | present | `src/client/channel/session.ts:2353-2354` | |
| R002 | `WATCH_MAX_PENDING = 20 * 4` | changed | replaced by the delivery engine's rule 10 | `da41ef7c`, `247a2ab9` |
| R002 | Test-only second literal 2 | present | `prototype/channel-core/src/routes.rs:22` | |
| R003 | A feed's codec is bound for its life | present | `prototype/channel-native/src/media/video.rs:229`, `:252` | |
| R003 | `external_codec_changed` ends an OBS share on a payload-type change | present | `prototype/channel-native/src/peer/external.rs:275` | |
| R003 | The Browser's slot key includes the codec preference | present | `src/client/channel/transport.ts:614` | |
| R003 | Stats treat a codec id as part of a stream's identity | present | `src/client/webrtc/stats.ts:516`, `:773` | |

Counts: present 30 items, changed 3, gone 1. Not verified line by line: the R001 Metrics and Native items.
