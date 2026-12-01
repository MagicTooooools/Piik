# Facts, share left-02 (R037 to R063), read at the merge of Codex's line through f55486e7

State of each dossier's items in today's code. Condensed from the reader's table (one row per item there); a
dossier whose items all stand is one row here, with its main places.

| id | items | state | today | changed by |
| --- | --- | --- | --- | --- |
| R037 | A new flow or secret registration drops the remote-control grant | present | `prototype/channel-native/src/input/mod.rs:596-663` | |
| R038 | Watch reads refused busy at a concurrency bound (App's fifth read, DASH 4, HLS 4, worker 4, page 32, Native 32 readers) | changed or gone | they wait: `app_page.rs:621-639` acquires a permit; `windowWatchReads` on the page; the page's 32 and Native's 32 are gone. Left: the duplicate read id refusal `app_page.rs:630`, the candidate and slot `watch_source_busy` (`app_page.rs:451,457`, `mpd_selection.rs:22`) | `d73db598`, the delivery work |
| R039 | Statements that defer something to "a separate decision" | A, B gone; C changed; D, E, F present | D `docs/todo.md:6` macOS packaging outside the candidate, no cause; E, F `docs/adr/0018-quiet-topology-improvement.md:96-103` | `f55486e7` and document passes |
| R040 | Encoder execution: macOS requires hardware; `validate` Windows only; only `E_FAIL` marks a failure; Linux closed plugin list; software never replaces a sustaining encoder; fixed while sharing; `validate` called twice | all present | `capture/macos/encoding.rs:74`; `capture/mod.rs:367-372`; `mf_common.rs:140`; `capture/linux/encoding.rs:289-335`; `ChannelShareControl.tsx:158-160,389`; `session.rs:2230`, `peer.rs:274,491` | |
| R041 | Fourteen swallowed failures (Native and App) | all present | `peer.rs:1915-1921`; `session.rs:1110`; `capture/sdr.rs:75-80`; `capture/android/audio.rs:215`; `media/derived.rs:285-288`; `input/linux_shortcut.rs:60`; `peer/input.rs:80,113`; `peer/discovery.rs:283-289`; `app.rs:2995`; `app_diagnostics.rs:26`; `app_sites.rs:156,171`; `app_windows.rs` (8 `eprintln!`, `:602`); `domain.rs:341,362` | |
| R042 | A manual or automatic codec preference refuses where it could negotiate | present | `src/client/webrtc/video-codec.ts:7-24` | |
| R043 | One screen, one external input for a session in a room | present | `room.rs:1126,1261`; `app.rs:1587,1875,2259,2635` `capture_pending` | |
| R044 | Reactions: closed list of sixteen names | present | `conversation.rs:27` | |
| R045 | Eleven swallowed failures or single gates on the page | all present | `attachments.ts:347`; `session.ts:2809`, `:1913`, `:745-749`; `ChannelPage.tsx:481`; `text-participant.ts:224,234,369`; `prototype/channel-browser/src/lib.rs:254`; `HostRemoteControl.tsx:47,58,68-72` | |
| R046 | DASH: unknown EssentialProperty refuses the manifest; tracks dropped across Periods; no text tracks; a video choice required; XLink refused; fragment on a URL refused; default height 1080 | all present | `resolver-entry.js:18,25,93,283,286`; `mpd_selection.rs:88`; `watch-dash-media.ts:63-65`; `prototype/channel-mpd/src/lib.rs:190`; `watch-plan.ts:68` | |
| R047 | Audio latches: Android wake flag; host mixer passthrough; viewer boost off after a rejected resume; cue decode failure silent | all present | `CapturePlatform.java:21,39,52,54`; `viewer-audio.ts:123,147,187`; `feedback-audio.ts:112` | |
| R048 | A bookmark save refuses a Quick Tunnel origin and needs a live probe | present | `app.rs:974` | |
| R049 | A cross-origin redirect refused; the ETag validator pins the exact final URL | present | `reader.rs:209`, `:400-402` | |
| R050 | Committed text dropped while two grants coexist; one source per App holds grants | present | `input/mod.rs:1302`, `:142,837` | |
| R051 | Linux grant needs keyboard and pointer; shortcut unbind revokes all; macOS preflights only; first standard gamepad only | all present | `capture/linux/source.rs:388,442`; `input/linux_shortcut.rs:234,241`; `input/macos.rs:384`; `gamepad.ts:113` | |
| R052 | Transit peers without conversion accept baseline H.264 only | present | `peer/transport.rs:240` | |
| R053 | A timeline change refused; the peer player closed on a source change; each route tried once per join | all present | `room.rs:955`; `stage.ts:303-309`; `session.ts:3318-3324` | |
| R054 | Queues that end something when full: input lane 8192 bytes; reply queue; video two-AU queue; App socket 64; 256 offline signals | all present (two not rechecked) | `input-session.ts:5,115`; `input/mod.rs:1347,1353`; `app.rs:1745,1747` | |
| R055 | Windows only: updater (gone), window overlay, process audio floor 19041 | updater gone; rest present | `lib.rs:5`; `capture/audio.rs:296-297` | `f55486e7` |
| R056 | Audio send bitrate ceiling 320 kbit/s; Native Opus forced CBR | present | `access.rs:66`; `media/local/audio.rs:431,808,1097,1198` | |
| R057 | Nine single slots that refuse while busy | all present | `capture/linux/source.rs:87`; `input/linux_shortcut.rs:101,186`; `app_voice_shortcuts.rs:265,270`; `app.rs:634`, `:1932`; `domain.rs:299`; `app_windows.rs:1000,1005`; `channel.rs:2110`, `:1151` | |
| R058 | One site-wide permit for room restore and copy; per-room and Browser staging slots | present | `domain.rs:620`; `backup.rs:234-235`; `session/room_owner.rs:21,134`; `room-host.ts:111-135` | |
| R059 | Loading a room copy refuses a full backup; hosted sites hide restore; App refuses a hosted site's backup | present (one document sentence gone) | `backup.rs:127`; `session.ts:2166,2184,2191`; `app_domain.rs:645`; `domain.rs:588` | |
| R060 | Android mic routing check; macOS commentary mic ends on a configuration change; a share refused without the mixer at a non-unity level | all present | `MicrophonePlatform.java:80-81`; `capture/macos/audio/microphone.rs:101,107`; `session.ts:2697` | |
| R061 | Remote text 2048 bytes; 20 controllers; 4 gamepads | all present | `prototype/channel-core/src/input.rs:10`; `input/mod.rs:36,609`; `input/gamepad.rs:14,61,105` | |
| R062 | Unknown fields refused: durable archives, and non-durable popup IPC, saved quality preference | present | `backup.rs`; `popup.rs:25,47`; `src/shared/protocol.ts:58` | |
| R063 | A local encoded frame above 4 MiB fails the encoder | changed (one constant where three were; the rule stands) | `media.rs:102` `MAX_AU` | `bc56bd29` |

Counts by item, as the reader split them: present about 100, changed 11, gone 5, not rechecked 6. The reader's
remark: none of the dossiers' own "generalize" or "remove" verdicts in this share had been acted on in code,
apart from R038.
