# Mechanism audit, batch 2, reader G: mechanisms 34, 36, 41, 42, 43

Tree read: `the checkout` at `32b69333` (2026-12-01). Paths are relative to it. Line counts are
production lines (tests excluded) counted or estimated from the files named. "Recalled" marks knowledge of other
systems that I did not verify in this session. Nothing was run.

---

## 34. Layered video

### The job

A viewer on a weak link, or a relay forwarding to one, gets a smaller picture that plays smoothly, without
any relay having to decode and re-encode it. The canon asks this directly: "A node re-encodes only when it
must" (`docs/canon.md`, The same rule for every node). ADR-0013 decision 2: "Forward a suitable existing
encoding."

### The simplest form that does the job

A source sends two spatial encodings ("q" half size, "h" full size) to Native peers, which can read them. A
Browser source does this with ordinary WebRTC simulcast (`sendEncodings` with two RIDs). A Native source runs a
second capture encoder at half size. A Native endpoint that receives both keeps them as two complete-frame
feeds. To each child it forwards the largest feed that fits that child's grant: one feed to a Browser (which
cannot take simulcast), and the feeds that fit to another Native (which can forward them further). When nothing
fits, the existing derivation path (mechanism 32, given) encodes a lower output. This is the SFU simulcast model
(LiveKit, mediasoup: the publisher sends layers, the forwarder picks one per subscriber; recalled).

### What the built form adds

| part | files and functions | lines | class | reason |
| --- | --- | --- | --- | --- |
| Two-RID supply at the Native source | `media/local/encodings.rs` `install_lower`, `run` (layer setup and rebuild); `capture/mod.rs` `Settings::lower_layer`; `media/encodings.rs` `Encodings::supplied` | ~60 | plan | Canon "re-encodes only when it must" and ADR-0013 decision 2: a Native relay serves a weak child from "q" without a decoder. |
| Layer inventory with failure retirement | `media/video.rs` `Layers` (`insert`, `remove`, `retire`, `with_retired`, `has_feed`, `snapshot`); `peer.rs` `retired_supply` handling | ~70 | needed | A failed lower encoder must leave the "h" feed playing and keep the negotiated RID so a later rebuild can fill it; without this, one encoder failure ends the share for layered receivers. |
| Browser simulcast toward Native peers | `src/client/channel/transport.ts` (lines ~598, 617-622); `src/client/media/quality.ts` `screenShareEncodings`, the two-layer branch of `configureVideoSender` | ~30 | plan | Same canon line: a Native relay receiving a Browser share gets a lower layer without decoding. Ratios are LiveKit's (cited in the code). |
| RID reception at Native | `peer.rs` incoming track loop, `layered` branches (~3110-3260) | ~50 | needed | str0m delivers each RID on its own SSRC; the receiver must map them to feeds or simulcast cannot be read at all. |
| Multi-RID transit and budgeted supply | `media/video.rs` `Supply::new`, `rates`, `floor`, `supply`; `media/output.rs` the RID loop and `select_layers`; `media/encodings.rs` `demands` RID handling | ~200 | plan | ADR-0013 decisions 2-4: a Native child that forwards needs the layers that fit its grant. |
| Terminal choice among feeds | `media/video.rs` `Supply::select`, `Input::select_available` | ~90 | needed | A Browser child takes one feed; something must choose the one that fits and hold it while costs are unknown. |
| **VP8 temporal-layer selection** | `media/video/temporal.rs` (whole: `Rates`, `Temporal`, `Selection`, `Decision`); in `media/video.rs`: per-TID rate bins in `Video::write`, the `temporal` field of `State` and `Pending`, `temporal_target`, the temporal argument of `select_temporal`, the temporal block of `Input::write`, temporal branches in `Supply::supply` and `select_available`; `Rate<5>` bins in `media.rs` | ~190 | unobserved | See below. |

Why temporal selection is "unobserved": no Piik encoder produces VP8 temporal layers. Native VP8 output sets
only `non_reference` (`capture/process.rs` ~504, `capture/software.rs` ~57). The only producer is a Browser that
sends VP8 simulcast to a Native peer. Chrome's VP8 simulcast carries temporal layers by default (recalled). But
Browser Auto proves H.264 first (R011), so VP8 is the fallback. The selector therefore acts only for a Browser VP8
share relayed by a Native endpoint to a child whose grant fits neither full layer. In that case the spatial
choice (q) or derivation already gives the child a picture. No record traces such a case. The TODO item on
representation selection ("Compare forwarding an available lower layer with encoding full-size output at the
granted rate", `docs/todo.md` ~395) names spatial layers only. The code is a port of LiveKit's temporal selector
that came in whole with `a8c0d60d` (2026-11-01, "use released str0m through owned media adapters"). The commit
names no failure.

### Fixed numbers, queues, one-at-a-time rules, timers

| constant or rule | where | what it limits for a person | what forces it |
| --- | --- | --- | --- |
| Exactly two spatial layers, "q" and "h" | `local/encodings.rs` 180; `transport.ts` 617 | a weak child gets half size or a derived output, never a third size | nothing found (LiveKit's screen-share default, borrowed) |
| Lower layer = half size, quarter bitrate, 150 kbps floor | `capture/mod.rs` `lower_layer`; `quality.ts` `screenShareEncodings` | the quality of the fallback picture | nothing forces it; copied from LiveKit 2.22.1 `publishUtils` (cited in code) |
| Browser sends both layers whenever the receiver is Native, both active | `transport.ts` 617-620 | Browser sharer CPU and upload spent on "q" even with no weak child | nothing found (LiveKit's dynacast pauses unused layers, recalled; there is no pause here) |
| Temporal IDs 0-3, five rate bins | `temporal.rs`, `Video::write` | none | protocol: the RFC 7741 TID field is two bits |
| 50 ms lateness accepted at an IDR handoff | `video.rs` `Input::write` | none (switching smoothness) | LiveKit's source switch (cited); the Input is shared with mechanism 32 |
| Two-frame queue per output, then wait for a keyframe | `video.rs` `Input::write` | one slow output resets to a keyframe | shared Input of mechanisms 31/32, not judged here |
| Auto H.264 four-second startup proof | `local/encodings.rs` 163 | | ledger R010 |

### Removal

**VP8 temporal-layer selection (~190 lines out, ~10 in).** Delete `video/temporal.rs`. `Video` keeps one
total rate (`Rate<1>`). `Input` loses `temporal` and `Pending::temporal`. `select_temporal` becomes `select`.
`Supply::supply` and `select_available` fit on the full feed rate only: a layer fits or it does not. The
`Decision::Recover` path goes too, because frames are no longer dropped by TID. What a person meets: a Browser VP8
share relayed by Native to a child that fits only part of a layer now gets "q", or a derived output, instead of
reduced frame rate at full size. Risk: in the narrow case where "q" also does not fit and the relay cannot
derive, the child pauses instead of getting a low-frame-rate picture.

### Verdict

`over_built`, about **26%** removable (190 of ~728 production lines). Confidence: medium. I did not check
whether the "q" capture encoder costs CPU while nobody pulls it. Its pump reads only when needed, but the encoder
may still consume frames. I did not verify which codec a Browser actually picks in the field, or that Chrome emits
TIDs on screen-content simulcast.

---

## 36. Browser screen, camera and source selection

### The job

From a Browser, with nothing installed, a friend shares a chosen screen, window, tab or camera. They can switch
to another source or cancel, and viewers keep watching while they do. Nothing is captured until they pick.

### The simplest form that does the job

`getDisplayMedia` or `getUserMedia` returns a stream when the person picks. The stream is published, or it
replaces the current source in place on the existing senders (`replaceTrack`), so viewers keep their paths. An
abort signal retires a grant that arrives late. When the track ends, the publication ends. One picker shows
Browser, camera and (when the App is present) Native sources. Camera choice needs labels and a way to tell
devices apart. Discord and Meet do this with device lists and a preview (recalled).

### What the built form adds

| part | files and functions | lines | class | reason |
| --- | --- | --- | --- | --- |
| Late-grant retirement | `media/capture-stream.ts` `acquireMediaStream`, `acquireUserMedia` | 31 | needed | A permission granted after cancel still owns live tracks; without this the camera light stays on. |
| Display-surface unmute wait | `channel/session.ts` `waitForDisplaySurface` | ~17 | needed | Chromium display tracks can start muted until the first frame; publishing earlier shows viewers nothing. |
| In-place replacement across Browser and App, with rollback reports | `session.ts` `startScreen` (transfer_source, rollback to previous source metadata) | ~110 | needed | The Verification record covers "source replacement and cancellation with the viewer still receiving". The person's App capture and Browser capture are different endpoints, so ownership must move. |
| Automatic share title from the track label | `session.ts` `captureSource` | ~25 | plan | `docs/research/room-interactions.md`: "Available capture metadata gives the automatic name", and raw capture ids never become a title. |
| Camera previews | `media/camera-previews.ts`, `components/living/CameraSources.tsx` | ~150 | needed | A person with two or more cameras cannot tell them apart from labels alone. Cameras are opened one at a time because many devices refuse to open several at once. |
| Source picker dialog | `components/living/CaptureSourcePicker.tsx`, `CaptureSourceCard.tsx`, `native/capture-selection.ts` | ~520 | needed | One picker for Browser, camera, Native and OBS sources, with honest empty and failure states. Its Native options belong to mechanisms 37-40. |
| **Sharer-side source-audio gain graph** | `media/host-audio.ts` (`activate`, `start`, `output`, `closeGraph`, `connectSource`, `setVolume`, `attach`); `session.ts` `startScreen` (context, `retainedAudio`, the `source_audio_unavailable` refusal) | ~110 | twice | Each viewer already sets their own loudness per share (`media/viewer-audio.ts` up to 200%). Muting shared sound needs only `track.enabled`. A continuous level for everyone set by the sharer repeats the viewer's control. Low confidence: the owner may value it the way OBS users value a mixer. |
| **Browser share commentary microphone** | `host-audio.ts` `setMicrophone`, `microphoneVolume`, `clearMicrophone`; `session.ts` `sourceMicrophone`, `sourceMicrophones`, `setSourceMicrophone`, `microphoneChange` handling; `stage.ts` `microphone`, `microphoneChange`; `components/living/ShareMicrophoneSettings.tsx` | ~200 | twice | Room voice carries a person's voice (mechanism 42). Commentary was added on 2026-09-21 (`a9b75074`), before room voice existed (`da7218bf`, 2026-10-21). Judged under 42 with its Native half. |
| Codec probe before sending | `session.ts` `preferredVideoCodecForTrack` call | n/a | n/a | ledger R011, not judged again |

### Fixed numbers, queues, one-at-a-time rules, timers

| constant or rule | where | what it limits for a person | what forces it |
| --- | --- | --- | --- |
| Preview capture 320x180 at 15 fps, JPEG quality 0.75, 320 px | `camera-previews.ts` | thumbnail sharpness only | nothing found (cosmetic) |
| Two-second snapshot wait per camera | `camera-previews.ts` `snapshot` | a slow camera shows no thumbnail | nothing found |
| Cameras opened one at a time | `camera-previews.ts` `loadCameraPreviews` | previews fill in one by one | platform: many camera drivers allow one open session at a time (recalled) |
| Capture request bounds 8192 px, 240 fps, 240 Mbps; minimum 1 fps and 100 kbps | `media/quality.ts` `VIDEO_CAPTURE_LIMITS`, `MIN_VIDEO_*` | the largest profile a person can request | nothing found for the upper values. The 100 kbps floor has no cited source. |
| Commentary volume 0 to 2 | `session.ts` `setSourceMicrophone` | | goes with the commentary removal |
| Default camera `facingMode: environment` | `capture-devices.ts` | a phone shares its rear camera first | nothing found (a product choice) |
| One pending source operation per share | `stage.ts` 197 `operation_pending` | | ledger R031 / G021 |
| A failed audio mixer refuses the share | `session.ts` `source_audio_unavailable` | | ledger G017 |

### Removal

**Commentary microphone, Browser half (~200 out).** See mechanism 42, where it is judged as one part with its
Native half.

**Sharer-side gain graph (~110 out, ~15 in).** `HostAudio` shrinks to passing through the picked stream. On
source replacement the transport calls `replaceTrack` on the audio sender. Sharer mute sets
`track.enabled = false`. The share-volume slider becomes a mute toggle. The G017 refusal disappears with the
graph. What a person meets: the sharer can no longer set a 30% level for everyone; each viewer still sets their
own. Risk: on platforms where viewer volume is fixed by the system (iPhone `video.volume`), a loud game cannot be
tamed by the sharer. `ViewerAudio` already works around this with its own gain node.

### Verdict

`over_built`, about **12%** removable (≈310 of 2,552). Commentary is 200 of that and is an owner's product
choice; the gain graph is 110. Without those two parts the mechanism is `as_needed`. Confidence: medium for
commentary, low for the gain graph. I did not render the picker, and I did not trace the codec-probe path (R011).

---

## 41. Local OBS/WHIP input

### The job

A sharer who composes a scene in OBS sends it, with its audio, into a room through the App. They need no window
capture and no projector trick. They can restart the OBS stream without restarting the share, and only their own
OBS on the same machine can push into it.

### The simplest form that does the job

The App serves an RFC 9725 WHIP endpoint on loopback. The page gets a one-time permit for one publication: an
endpoint URL and a bearer token. POST of an SDP offer returns an answer and a session URL. DELETE ends the
session. The received H.264 and Opus enter the ordinary local-source path (prepare, then commit on the first
keyframe). A new POST replaces the previous generation, because OBS reconnects with a new offer. Linux needs a
local candidate because stock OBS gathers no loopback address. This is how MediaMTX and Cloudflare Stream take
OBS WHIP (recalled).

### What the built form adds

| part | files and functions | lines | class | reason |
| --- | --- | --- | --- | --- |
| Permit and bearer token per publication, revoked with the page | `channel-server/src/app_whip.rs` `Inputs`, `Permit`, `Page`; `app.rs` external authorizations and revocations | ~120 | needed | Any local process or web page could otherwise push into a room. `essence.md` §5 lists "Any web page calling the App" as an untrusted boundary. |
| Offer, generation and delete with prepare/commit | `app_whip.rs` `offer`, `prepare`, `delete`; `app.rs` `Request::Offer` / `Request::Delete` handling, `external_offers`, `external_ready`, `external_ends` | ~230 | needed | OBS restarts streams. An old DELETE or end must retire only its own generation (`room-interactions.md` "Local OBS Input"). |
| Native external producer | `channel-native/src/peer/external.rs` `prepare_external`, `run`, `receive_track`, `failure_reason` | ~340 | needed | Turns WHIP tracks into the ordinary Source. A failed audio track does not end a working picture. An unsupported H.264 format gets an actionable message. |
| Linux local candidate with a loopback-only socket filter | `peer/local_input_udp.rs` `bind` | 51 | needed | Traced platform fact, documented with libnice 0.1.22 and libdatachannel 0.24.3 sources in `room-interactions.md`. The filter keeps the input on the machine. |
| CORS preflight for WHIP paths | `app.rs` `whip_preflight`, `methods` | ~40 | needed | A Browser-based WHIP client needs OPTIONS. Origins are checked against approval. |
| **GET description of the endpoint and of a session** | `app_whip.rs` `describe` (GET branch), `describe_session`, `Request::Inspect`; `app.rs` the `Inspect` arm | ~45 | unobserved | RFC 9725 defines POST, DELETE and OPTIONS (recalled), and OBS does not GET (recalled). Added in `4269c217` (2026-11-17, "describe authorized WHIP endpoints"); the message names no failure, and no record says who reads it. |
| Page controls and state | `components/ChannelExternalInput.tsx`, `session.ts` external input events, `app-link.ts` | ~150 | needed | The person starts, sees waiting, ready and failed states, and cancels. |

### Fixed numbers, queues, one-at-a-time rules, timers

| constant or rule | where | what it limits for a person | what forces it |
| --- | --- | --- | --- |
| Page request queue of 8; `try_send` answers 503 when full | `app.rs` 1812, `app_whip.rs` | OBS sees 503 under a burst of requests | nothing found |
| One permit per room per page (`capture_pending`) | `app.rs` 1875 | one OBS input per room | ledger R043 (several shares per person, decided by the owner, not built) |
| H.264 only, single SSRC, sendonly, no simulcast | `external.rs` `supported`, transport | | ledger R036 |
| Bearer token and permit are random UUIDs | `app_whip.rs` `Inputs::permit` | none | the WHIP bearer-token rule (RFC 9725) |

### Removal

**GET description (~45 out).** `describe` answers OPTIONS only. `describe_session` and `Request::Inspect` go, and
`methods` drops GET and HEAD from both paths. What a person meets: nothing in OBS. A hand-run `curl` GET returns
405 instead of 200. Risk: if a WHIP client somewhere probes with GET before POST, it fails. I know of none.

### Verdict

`as_needed`, about **3%** removable (45 of ~1,432). Confidence: medium-high. I did not read `transport.rs`
`accept_local_input`, and I did not check RFC 9725 text in this session.

---

## 42. Room voice, talk modes and playback

### The job

Friends in a room talk and hear each other. Each can mute, deafen, choose open mic, push to talk or voice
activation, pick a microphone and an output device, and set each speaker's volume. Voice continues while they
change views. The interaction record (`room-interactions.md` "Workspace Hierarchy") adds that one endpoint can be
in voice in several rooms. Its voice plays once locally, and one shortcut toggles across them.

### The simplest form that does the job

One microphone capture per page goes through a gain and a gate worklet (push to talk or voice activation) and is
published per joined room as a clone. The writer records voice state. Each listener plays every unmuted speaker
through a media element, with an optional gain node for levels above 100%, and sends the output to the chosen
device with `setSinkId`. Shortcuts drive mute and deafen. This is Discord's model, with Piik's multi-room addition
(recalled for Discord).

### What the built form adds

| part | files and functions | lines | class | reason |
| --- | --- | --- | --- | --- |
| Per-room intent with one shared microphone, release after the last user | `channel/voice-participation.ts` `VoiceParticipation` | ~430 | plan | Multi-room voice and the shared toggle are recorded in `room-interactions.md` (lines ~104-120). Late permission, leave during prompt and authority removal are real states. |
| Gate worklet with release hold and ramp | `media/voice-gate.ts`, `voice-gate-worklet.ts`, `MicrophoneInput.gate` | ~150 | needed | A throttled background page must not delay the push-to-talk release. Hard switching clicks. |
| Per-speaker playback gain above 100% and a shared playback context | `media/viewer-audio.ts` | ~245 | needed | Quiet friends need boost. iPhone ignores `video.volume`. |
| Output device choice for every sink, recovered on device change | `media/playback-output.ts`, `PlaybackDeviceSelect.tsx` | ~140 | needed | Headset users pick an output. An unplugged device must show as failed, not as silent. |
| One playback per source endpoint across joined rooms | `channel/use-voice-playback.ts` | ~70 | plan | Same record: "plays once locally across joined rooms". |
| Shortcuts, page and Windows background | `use-voice-shortcuts.ts`, `use-background-voice-shortcuts.ts`, `voice-shortcut-binding.ts`, App hotkeys | ~270 | n/a | ledger R034, R035, G018 |
| **Share commentary microphone (Native half)** | `channel-native/src/media/local/audio.rs`: `Request::Microphone` / `CancelMicrophone`, `PreparingKind::Microphone`, the `mic` input branch in `run`, `Control::configure_microphone*`, `cancel_microphone`, the two-input alignment in `Mix` (`push` anchors, `pop` mixing); `channel-server/src/app.rs` `Operation::Microphones`, capture catalogue for microphones, `capture_microphone`; `src/client/channel/app-link.ts` `sourceMicrophone`, `sourceMicrophones`, `setSourceMicrophone` | ~380 | twice | A person's voice already has one owner: room voice, under the room's limit and talk modes. The owner decided on 2026-11-26 that one number bounds pictures and a speaker's own voice. Commentary sends the same voice a second way, outside the talk modes and gate. A sharer who is also in voice is heard twice. This predates room voice (`a9b75074`, 2026-09-21). |
| (outside my share) Native microphone capture adapters used only by commentary | `capture/audio.rs` `AudioCapture::microphone`/`microphones`, `capture/linux/audio.rs`, `capture/macos/audio/microphone.rs`, `capture/android/{audio,platform}.rs`, Java `MicrophonePlatform` | ~500 est. | twice | Native does no room voice (`grep voice` finds none in `media/local/audio.rs` or `session.rs`), so these exist only for commentary. |

### Fixed numbers, queues, one-at-a-time rules, timers

| constant or rule | where | what it limits for a person | what forces it |
| --- | --- | --- | --- |
| Speaking threshold -40 dBFS; activation range -70 to -10 dBFS | `voice-gate.ts` | where voice activation can be set | nothing found (tuning) |
| Push-to-talk release 0.2 s, activation hold 0.3 s, ramp 10 ms | `voice-gate.ts` | the end of a word after release or a pause | nothing found (perceptual tuning; not user-adjustable) |
| Listening level capped at 200% | `viewer-audio.ts` `maxLevel = 2` | the loudest boost | nothing found (Discord also stops at 200%, recalled) |
| Analyser window 256 samples | `microphone-input.ts` | level-meter smoothness | nothing found (cosmetic) |
| Voice input context at 48 kHz | `microphone-input.ts` `VOICE_INPUT_SAMPLE_RATE` | none | the RNNoise model's rate (R016 closed) |
| Native mixer: 20 ms frames, two-frame queue per input, 20 ms realignment tolerance | `local/audio.rs` `Mix` | none | the Opus frame size; the queue of two: nothing found. These go away with commentary. |
| Native Opus at complexity 10, CBR | `local/audio.rs` | | ledger R056 |
| Microphone and system-audio preparation refuse each other (`capture_pending`) | `local/audio.rs` 304, 338 | | ledger R031 |
| Commentary volume 0 to 2 | `app-link.ts` schema | | goes with the commentary removal |

### Removal

**Share commentary microphone, both halves (≈580 in my share, about 500 more in the platform adapters).**
Native `audio.rs` keeps one input. `Mix` becomes the single-input pass-through it already has (sample positions
and the cursor), and the alignment of two clocks goes. `Request::Microphone`, `CancelMicrophone`,
`PreparingKind::Microphone` and the mic select branch go. The server loses `Operation::Microphones` and
`capture_microphone`. `app-link.ts` loses three methods. In the page, `HostAudio.setMicrophone` and its helpers go,
along with `setSourceMicrophone` and `microphoneChange` in `session.ts` and `stage.ts`, and
`ShareMicrophoneSettings.tsx`. The platform microphone adapters (mechanisms 37-40) and Android's
`MicrophonePlatform` follow. What a person meets: a sharer narrates through room voice. A viewer who watches
without joining voice no longer hears the narration until they join voice. Listen-only joining is one click with
no microphone. This is the product choice to put to the owner. Risk: a person on the App only, with no page in
voice, loses narration. The App opens the page, so voice is still reachable there.

### Verdict

`over_built`, about **9%** removable within my share (≈380 of 4,302 production lines). Commentary costs about
1,100 lines in total once its Browser half (in 36) and its platform adapters are counted. Removing it is an owner
decision on whether narration belongs to voice. Without that part the mechanism is `as_needed`. Confidence:
medium. I did not read the voice UI components (`ChannelVoiceDock`, `ChannelVoiceRooms`, `ChannelVoiceSettings`)
line by line, or the Windows hotkey file, and I did not count the platform microphone adapters exactly.

---

## 43. Enhanced microphone suppression

### The job

A speaker in a noisy place (a fan, a keyboard, street noise) can ask for stronger noise removal than the
Browser's built-in suppression gives.

### The simplest form that does the job

A worklet in the existing microphone graph, before the gain, runs a known denoiser when the person turns it on.
Browser noise suppression is switched off while it runs. That is the built form: Jitsi's RNNoise worklet,
vendored, plus about 60 lines of integration (`MicrophoneInput.configure`, the constraints in
`voice-participation.ts` `microphoneConstraints`, a switch in `ChannelVoiceSettings.tsx`). Jitsi Meet ships the
same module (recalled). Discord uses Krisp (recalled).

### What the built form adds

| part | files and functions | lines | class | reason |
| --- | --- | --- | --- | --- |
| Vendored RNNoise worklet with ready/close lifecycle | `src/client/media/rnnoise-worklet.js` | 694 (vendored) | needed for the feature | The DSP itself. The only change to it is the lifecycle messages. |
| Integration | `microphone-input.ts` `configure` (enhanced branch), `supportsStrongerSuppression`; `voice-participation.ts` `microphoneConstraints`, `configureInput`; `ChannelVoiceSettings.tsx` switch | ~60 | needed for the feature | Nothing beyond inserting one node and handling its failure. |

Nothing in the built form goes beyond the simplest form. The open question is whether the product needs the
feature. `docs/research/media-fidelity.md` "Stronger Microphone Suppression" records a controlled comparison:
"lower pause noise but lower normal/quiet voice-waveform correlation than Browser default, with about 20.7 ms
added delay", and "does not establish universally clearer speech". The TODO item for issue #518 (physical-device
clarity, echo, mobile cost) is still open. Browser noise suppression, echo cancellation, gain and the talk gates
already serve the job for most people.

### Fixed numbers, queues, one-at-a-time rules, timers

| constant or rule | where | what it limits for a person | what forces it |
| --- | --- | --- | --- |
| 48 kHz, 480-sample frames, mono | worklet, `VOICE_INPUT_SAMPLE_RATE` | enhanced voice is mono | the RNNoise model (v0.1) works at 48 kHz on mono 10 ms frames |
| 16 MiB WASM heap when enabled | vendored module | memory on low-end phones | the Emscripten build of the vendored module |
| Refused without AudioWorklet | `configure` | older Browsers cannot enable it | platform: AudioWorklet |

### Removal

Not proposed as an over-build. If the owner judges the feature unneeded, the worklet file, the NOTICE, about 60
integration lines and the `strongerSuppression` preference go (≈760 lines with the vendored file, ≈60 of our own).
Voice contexts could then use the device rate instead of forcing 48 kHz. What a person loses: an opt-in stronger
denoiser. The recorded evidence shows less background noise in pauses, with a measurable cost to voice fidelity
and delay.

### Verdict

`not_needed_by_the_essence`. The built form is minimal (0% over-built). Whether a second denoiser belongs in
the product is the owner's call, and the recorded measurement does not show clearer speech. Confidence: medium. I
did not check issue #518's text (no network), or whether people use the switch.

---

## What I could not check

- No code was run. The CPU cost of the always-on "q" encoders (Native capture and Browser simulcast) while no
  child pulls them is not measured or traced.
- The field claims about Chrome's VP8 simulcast temporal layers, RFC 9725 methods, OBS behaviour, Discord and
  LiveKit are recalled, not verified in this session.
- Not read line by line: `peer.rs` RID reception, the voice UI components, `windows_hotkeys.rs`,
  `transport.rs` `accept_local_input`, and the platform microphone adapters (their size is an estimate).
- Issue #518 and other GitHub records were not read (no network).
