# Current TODO Ledger

Last reviewed: 2026-11-28

This ledger contains unfinished work and explicit owner holds. Product modules
own behavior; research and Git/PRs own evidence and completed history.

Current 3.0 internal packages cover the Windows App, Linux Server and existing
Android APK. Build these locally; macOS packaging is outside this candidate.
Prioritize confirmed blocking defects in startup, room access, conversation,
media, recovery and shutdown. UI polish, terminal presentation and alternative
views follow during the feedback period; they do not delay that delivery.

## Now

### Active work

- [ ] **Current candidate priority: NAT connectivity.** Verify relay discovery
  and early relay preparation on independent networks and during concurrent
  activity demand before changing budgets or deadlines. Identify proxies
  and tunnels in regional reachability measurements.
  Repeat the same-egress Android run and capture whether peer datagrams
  arrive after the STUN replies.
- [ ] **Browser/App acceptance scripts.** Run the corrected long scenarios
  with matching newly built executables and record their outcomes.
- [ ] **Windows interaction stalls.** On the reporting setup, compare host
  queue delay and renderer frames during More options, playback-popover closure
  and maximize/restore. Verify the opt-in timing report during a real delayed
  event and normal shutdown.
- [ ] **Native caption visual acceptance.** Restore touch dragging with host-owned
  gestures and keep CSS drag regions disabled. On the matching Windows package,
  compare caption materials with the underlying page in both themes, including modal
  surfaces and maximize/restore. Check touch dragging, shared typography, launcher
  sidebar collapse and the setup action in the Native windows.
- [ ] **Missing chat thumbnails.** On the reporting setup, trace the message
  through stored history, media clearing and rendering. Check whether the
  failure affects older history, new messages or both.
- [ ] **Webpage startup and seek delays.** Define how the delivery owner
  distinguishes an exhausted route search from a pending attempt or a wait for
  capacity before adding a terminal Watch state. On the reporting source, identify
  the delivery path, measure time to the first read, connection and picture, and
  trace stalls and position realignment after seeking through Sync watching.
- [ ] **Browser session ownership.** Continue accepted
  [ADR-0015](./adr/0015-browser-session-lifetime-owners.md) with follow-latest,
  operation feedback and the remaining capture, embed
  and source-setting operations. Review their acquisition and release at the
  actual resource owner.
  Agree the next file handoff first; retain request correlation and local playback
  choices at their existing owners.
- [ ] **Native optional-flow acceptance.** Record whether the receiver presents
  playback and produces audible sound on physical hardware. Reuse the
  [Driver and SDK controls](./research/network-lab.md#native-desired-capacity);
  keep cross-flow allocation separate from SDK congestion control and frame admission.
- [ ] **Apple UDP source selection.** Record patch ownership for the
  [Apple IPv4 source-selection fix](https://github.com/n0-computer/noq/pull/912)
  in the [Native provenance](../prototype/channel-native/README.md#rtc-dependency).
  Verify this fix on macOS before changing the UDP dependency.
- [ ] **Audio device acceptance.** Verify physical output selection across shared
  players. Unplug the selected device and check that the waiting player offers a
  device choice, retains the selection and recovers on replug. Check audible message
  alerts with the Windows App focused and in the background, including when it is
  visible but unfocused or behind another fullscreen window. Check alert suppression
  while its room's conversation popout is focused. Compare throw sounds in their
  intended window states. Room microphones, source audio inputs and system-output
  capture retain their separate scopes.
- [ ] **Capture device loss.** On real hardware, validate what a Windows share
  does when its graphics device is lost (`capture/gpu.rs`, `capture/frames.rs`),
  then state the accepted behaviour in the
  [media standard](./standards/media-quality.md).
- [ ] **Webpage source selection and watching continuity.** Trace which resource
  supplies the selected blob player to prevent automatic selection of an
  advertisement from the same frame. If request order is the only evidence, validate
  a selection policy on actual sources before adopting a duration cutoff. On the
  matching Windows package, check document navigation, popup selection, consecutive
  source replacements and local video reselection in the Native windows. Verify
  retained viewing, retired media grants and window-group closure. After an explicit
  stop, verify the waiting tile, viewer dismissal and a separately started share
  that requires a new Watch action. On the reporting website, change the video or
  its media source through private preview, confirmation and cancellation. Keep
  member-site field acceptance separate.
- [ ] **Webpage viewer readiness.** Distinguish initial preparation from later
  buffering using the current player's presentation proof. Use the site entry's
  long-wait rule in the Watch player. On the reporting setup, reproduce a loading
  viewer shown as already watching, including Native original-page playback. Compare
  the viewer surface and participant list with membership and actual playback.
- [ ] **Virtual LAN invitation and page access.** For intermittent Android 2.x
  failures across browsers, correlate the selected virtual address, effective
  firewall rules and incoming requests. Establish whether page access or media
  delivery failed. For the UU report where only the tab title appears, capture
  the stalled document or script response.
- [ ] **Intermittent App-to-Browser virtual LAN video.** After initial playback
  is reachable, correlate the reported roughly 22-second connection replacement
  cycle with receiver frame counters and the first flow-retirement event.
  Host capture and encoding continue during the observed cycle.
- [ ] **Original webpage closes when a viewer joins.** On the reporting Windows
  setup, correlate the stop reason with the activity, selected page and App
  control connection. [Original-page controls](./verification-status.md#current-evidence)
- [ ] **Freeze the first public 3.0 contract.** Decide
  [ADR-0017](./adr/0017-contracts-fixed-before-release.md) against actual readers,
  writers and release storage fixtures. Complete Browser/App mixed-version artifact
  acceptance before publication alongside the SDK/Server controls, following the
  [rule for extending interfaces](./standards/versioning.md#extending-interfaces).
  Cover every public reader's message families and nested choices, including
  unchanged snapshots, using its actual receive dispatch and populated fixtures.
  Establish unknown outcomes or tested baseline writer projections before the
  first public contract is frozen.
  Confirm the [module and connection-pool owners](./standards/engineering.md#architecture-baseline)
  and [public compatibility boundary](./standards/versioning.md#public-compatibility-promise).
  Verify unknown request outcomes cannot confirm work in the selected Native,
  Browser and SDK readers. Keep API/Bot capabilities within existing actions
  and authority. [Adopted architecture](./adr/0016-shared-rust-core.md) ·
  [Design review](./research/clean-room-design-review.md)
- [ ] **Remaining ownership reductions.** Preserve platform queue retirement and
  destination writer validation when sharing their owners. Verify that a queued
  revocation takes effect before the reply's recipients are chosen. Review SQLite
  single-row storage and a full byte-tree wire change only with their concrete
  ownership benefit and regression cost. Neither is a demonstrated runtime defect.
- [ ] **Calibrate 3.0 forwarding on independent networks.** Compare capability-based
  relay ties and grandparent standby reuse before changing either policy. On
  independent networks, compare the
  [bounded probe and standby policy](./research/channel-forwarding-plan.md#route-planning-procedure)
  with on-demand routing on Browser/App combinations under matched workloads.
  Measure time to usable media, coverage, connection attempts, idle cost and
  disruption. Use local diagnostics for aggregate candidate outcomes, first frame
  and hops. Repeat the
  [file and voice recovery control](./research/network-lab.md#file-forwarding-during-a-room-call)
  on a shared physical uplink before tuning fanout and retry/standby budgets. Any
  remotely collected telemetry needs its own decision.
- [ ] **Public Demo room acceptance.** Verify invite-only discovery and entry
  on the deployed public Demo. Check anonymous admission and persisted identity
  growth at the service boundary before choosing additional resource controls.
  [Local package control](./verification-status.md#current-evidence)
- [ ] **Physical camera orientation.** Check portrait capture on a phone through
  Native and pooled Browser paths. Compare the orientation of the source and
  the decoded viewer picture after a device rotation.
- [ ] **Two-App connection failure.** Correlate the reported failed attempt's
  actual source/viewer endpoints, App control state, Native session generations,
  STUN observations and ordinary/enhanced ICE outcome. Two open Apps do not
  establish that their Native endpoints participated in the media route.
- [ ] **beta.33 Browser window selection stalls.** Reproduce manual selection
  of another Chrome window on the reporting machine, including window audio.
- [ ] **App source selection fails or disconnects.** On the reporting platform,
  capture the failed source request's elapsed time and outcome. If App control
  disconnects during webpage selection, capture its first close diagnostic to
  distinguish a control failure from a picker timeout or enumeration failure.
  On Android, verify request-scoped system selection on the matching package:
  rejected admission, cancellation with the picker open, and a cancelled
  request's delayed intent while another selection is pending.
- [ ] **Member-video viewing on the reporting network.** Verify the authorized
  source with the updated App and Browser on that network. Record the selected
  player and sharing mode, then locate any remaining source-access or delivery failure.
  [Member-video controls](./verification-status.md#current-evidence)
- [ ] **beta.32/33: no media with a weak site and strong source.** Capture the
  affected peers' source limit, selected route and first received media on
  independent networks. The [three-browser control](./research/network-lab.md#screen-capacity-with-an-unreachable-first-viewer)
  measures how a prior viewer's pending assignment occupies a source slot.
- [ ] **Shared-screen blur, stalls and Native performance.** On the affected
  setups, correlate capture, conversion, encoding, applied quality, selected
  route and received, decoded and presented frames during an actual episode.
  Compare normal load and contention before changing quality policy. Keep 2.x
  timeout analysis with its own runtime. [H.264 controls](./research/network-lab.md#hosted-h264-with-two-viewers)
- [ ] **Windows H.264 format changes.** Verify hardware output renegotiation on
  the Intel setup reported in [#452](https://github.com/TNTcraftHIM/Piik/issues/452).
  Retain the hardware and software encoder's frame, bitrate and retirement
  contracts; injected notifications are separate from driver-generated changes.
- [ ] **2.x periodic brief picture stalls.** With a particular Host or Viewer,
  normally clear playback pauses for less than half a second every few seconds
  or tens of seconds, skips several frames and sometimes briefly blurs. A roughly
  2% loss observation is not yet correlated with the stall. Compare existing
  sender, relay and receiver timing, frame dimensions and repair counters before
  attributing this to loss, codec adaptation or changing sender latency. Keep
  optional receive buffering separate from identifying this report's cause.
- [ ] **Windows shared sound only works with process exclusion.** The beta.29
  reporter needs any process excluded for viewers to hear sound, while beta.25
  works normally. Compare default-endpoint packets and queue/output progress
  with process loopback on that setup. For [#534](https://github.com/TNTcraftHIM/Piik/issues/534), record the application's
  playback endpoint and capture result before and after first using exclusion.
  Use the [output-routing control](./research/media-fidelity.md#windows-output-routing)
  as the alternate-endpoint baseline for each setup's trace.
- [ ] **Host UDP errors and blurry viewing.** A reported beta.25 Host repeatedly
  prints Windows network-unreachable error 10051 while a friend can view a blurry
  picture. Identify whether the errors affect the selected media path or other
  ICE candidates, and correlate receive resolution with network and encoder
  budgets. The old console line lacks that association; do not treat the newer
  removed-local-address repair as resolution without a matching control.
- [ ] **beta.25 mobile reconnect report.** Identify the actual Browser RTC setup
  error or socket-close cause on the reporting phone. The supplied recording
  shows site reconnection while waiting for a shared picture.
- [ ] **3.0 viewing remains at 60 fps above the requested setting.** Collect the
  actual capture source, applied resolution/frame rate and receiver counters for
  the reported path. Compare capture, encoded, received and decoded cadence;
  identify the displayed statistic. Controlled worker measurements stay in the
  [encoder assessment](./research/webrtc-encoder-pool.md#rust-worker-cadence-control).
- [ ] **3.0 Windows shared-sound noise.** The reporter confirms electrical or
  crackling sound in beta9/10 as well as beta2, while 2.x sounds normal. Excluding
  the window titled Piik removes it; excluding a silent unrelated window does
  not. On the reporting setup, identify the selected process and check whether the
  updated candidate still crackles and intended sound survives exclusion.
  Distinguish that result from the local-preview fix and the
  [PCM continuity correction](./research/media-fidelity.md#30-pcm-continuity).
- [ ] **Release mirror platform integration.** Verify a supported way to create
  the platform's Release tag or trigger its immediate synchronization during
  publication. Do not assume disabling Pull synchronization makes the repository
  writable. [Mirror operations](./operations/github.md#atomgit-download-mirror) owns setup.
- [ ] **Blue-tinted sharing (#529).** The report has no source, codec, GPU or
  HDR/SDR details. Existing SDR conversion evidence cannot identify its cause;
  obtain a sender/receiver colour-bar or solid-colour comparison before changing
  bitrate, colour metadata or filters.
- [ ] **3.0 iOS/iPadOS room voice feedback.** With noise processing disabled on
  the phone/tablet, a computer listener reports mono sound. Check that device's
  raw capture channels against its received sound.
  Keep the published 2.x mono contract separate.
  [Media fidelity](./research/media-fidelity.md#30-room-microphone)
- [ ] **Linux capture ends after selection (#499).** Follow
  [#499](https://github.com/TNTcraftHIM/Piik/issues/499) on niri/Wayland with
  GStreamer NVENC. The Browser report records capture ending before connection
  cleanup; obtain the native capture failure to distinguish the encoder and Portal.
- [ ] **Mouse input stops when Host Chrome is minimized (#502).** On the reporting
  v2.8.0 setup, obtain a diagnostic across minimize/restore before disconnection.
  Compare the input stage counters while the physical mouse still works and
  restoring Host Chrome resumes control under the same grant. Distinguish mouse from
  keyboard input. Use the Windows `SendInput` button rejection and failed releases
  in the [supplied v2.5.2 reports](https://github.com/TNTcraftHIM/Piik/issues/502)
  as the comparison. Locate the OS rejection trigger before adding desktop recovery.
  Any recovery must preserve grant/release semantics, restore the calling thread's
  desktop context and release owned handles.
- [ ] **2.x: return LiveKit to an upstream pin.** Follow
  [upstream #5016](https://github.com/livekit/livekit/pull/5016). Once upstream
  supplies the allocator input Piik needs, verify recovery and remove the
  temporary replacement. [Dependency provenance](https://github.com/TNTcraftHIM/Piik/blob/eef70ffda0ffddce6aec109521ab70871e5b7c2f/internal/thirdparty/README.md#local-encoder-probe-demand)
  owns the patch and removal boundary.
- [ ] **Replace the official webrtc-rs/rtc Git pin with a published release.** Follow
  the merged parser repair in
  [Native dependency provenance](../prototype/channel-native/README.md#rtc-dependency).
  Once a release includes it, verify the consumers and remove the Cargo patch entries.
- [ ] **Retire the vendored rtc-turn override.** Check an official release against
  Refresh nonce rotation and Piik relay operation before removing the override.
- [ ] **Return str0m to a published release.** Verify consent, ICE restart and
  Native/Browser interoperability against the candidate version using the
  [Native dependency checks](../prototype/channel-native/README.md#rtc-dependency).
- [ ] **Return portmapper to an upstream release.** Follow
  [upstream PR #268](https://github.com/n0-computer/net-tools/pull/268), then
  verify an official release containing the repair.
  [Native dependency provenance](../prototype/channel-native/README.md#rtc-dependency)
  owns the temporary pin and removal procedure.
- [ ] **GNOME cancellation cleanup submission.** Submit the independently
  verified Mutter repair when GitLab authentication is available, under the upstream
  contribution rules. The
  [network design](./research/channel-network-design.md#implementation-boundary)
  owns its cause and validation; Piik does not bundle a compositor fork.
- [ ] **2.x: return Pion to an upstream pin.** Follow
  [upstream #3668](https://github.com/pion/webrtc/pull/3668). Once upstream
  includes equivalent H.264 profile matching, verify the receiver and forwarding
  controls and remove the temporary replacement. [Dependency provenance](https://github.com/TNTcraftHIM/Piik/blob/eef70ffda0ffddce6aec109521ab70871e5b7c2f/internal/thirdparty/README.md#pion-h264-profile-matching)
  owns the patch and removal boundary.

## Next

- [ ] **Concurrent App invitation entries.** Let local and public entries reach
  the same running authority. Define their startup, advertised addresses and
  stop behavior through the existing launcher and listener owners before
  replacing the current exclusive launch choice.

- [ ] **Quiet topology improvement.** Decide
  [ADR-0018](./adr/0018-quiet-topology-improvement.md) after offline replay finds
  recurring opportunities. Validate Native per-flow limits against receiver playback
  before admitting automatic trials. Compare Native and Browser forwarding costs
  within the voice limit. With signaling connected, measure time to picture after
  silent relay loss when the fixture leaves alternate paths to normal recovery.
  Reuse matching-runtime recovery and late-proof controls in the
  [remaining comparisons](./research/topology-improvement-design.md). Calibrate
  candidate budgets and measured benefit on independent networks.
- [ ] **The life of a message.** Decide
  [ADR-0019](./adr/0019-the-life-of-a-message.md): author editing, quote
  behavior and the merge rule for text and reaction changes. Search is not
  built. Set stored fields and requests with their
  consumers. Before publication, verify that supported archive round trips
  preserve meaningful row data.
- [ ] **One vocabulary for extension.** Decide
  [ADR-0020](./adr/0020-one-vocabulary-for-extension.md). Before the first
  release: settle message fields that a reader ignores and a writer leaves
  out, and strict archive boundaries, through the actual Rust, Browser and
  SDK consumers. Editing supplies the first concrete new request; no
  extension interface or generic capability registry is built. A part interface is weighed only by a bounded
  comparison with plain lifecycle-owner extraction.
- [ ] **Remote-writer route continuity.** For any proposal to continue new room
  grants while the writer is offline, define their revocation and lifetime
  separately from physical-pair reuse. Use the
  [local writer control](./research/topology-improvement-design.md#room-writer-turn-cost)
  as the baseline. Measure writer round-trip time and cold repair on independent
  networks.
- [ ] **Prepared-path migration after TURN.** Extend the Native transport handoff to
  full App signaling. Treat unknown candidate provenance as bounded preparation. On
  independent networks, correlate selected-path traffic with picture and sound
  continuity during the handoff.
- [ ] **Physical keyframe acceptance.** Verify the Android NDK output-buffer size
  and offset contract against the binding and supported API levels before changing
  the encoder output reader. On Android hardware, check codec initialization,
  requested keyframes and rebuilding with the longer interval. Extend the Windows
  hardware control beyond the tested NVIDIA encoder and short sequence. Compare
  admitted input and actual output around forced frames and codec priming.
- [ ] **Rust formatting and diagnostics.** At an agreed file handoff, apply a
  separate mechanical format pass and review actionable Clippy findings by owner.
  Keep style-only changes separate from behavior fixes and new lint gates.
- [ ] **3.0 documentation ownership.** Review remaining research files that differ
  from their 2.x copies. Identify which differences current readers or code still
  need and remove obsolete material.
- [ ] **Whole-page collaboration.** Choose the intended co-browsing flow before
  extending synchronized playback. Evaluate a shared page with explicitly
  granted page-scoped input and each site's own collaborative links. Reuse the
  existing media and input owners; verify viewport coordinates, focused text
  entry and native dialogs before offering page-only control.
- [ ] **App update distribution.** Configure the production signing identity and
  decide the beta-feed policy before distributing updater-capable packages;
  retain manual download. The
  [delivery proposal](./research/cross-platform-client-runtime.md#30-app-update-delivery)
  keeps authority, active sessions and data outside the download operation.
- [ ] **Managed one-click deployment.** Validate an ordinary Piik room and data
  recovery on a persistent hosting target. The
  [deployment assessment](./deployment.md#managed-one-click-hosting) distinguishes
  a full Server from a Vercel-hosted frontend that still needs an external Server.
- [ ] **Accept the unified 3.0 sharing experience.** Review the optional
  screen-centred view with the owner and repeat the first share on the release
  candidate. At integration, resolve main CI against the Rust release jobs and
  align the homepage, public source links, Pages guides, latest downloads and
  Demo with the published version. Pin historical 2.x references at the final
  2.x revision.
  Publish the 2.x pinning guidance and verify clear startup refusal for recognized
  incompatible configuration before changing the default major
  ([evidence](./research/container-tags.md)).
  End separate 2.x maintenance at the accepted 3.0 cutover. Decide
  separately whether to offer a short room-code locator.
- [ ] **3.0 playable-route improvement.** Define when a sustained limit warrants
  replacing a playable upstream. Set bounded candidate attempts, a resource budget
  for overlap and strict-benefit proof through the current switch owner. Account
  for disruption on a rejected trial and delayed natural recovery.
  [Controlled switch evidence](./research/network-lab.md#playable-route-improvement)
  Separately compare stable downstream senders during input replacement, measuring
  SDP, keyframes and visible gaps while retaining generation and access fencing.
- [ ] **Field-test same-room screen recovery.** Review the forwarding model against
  the
  [layered-forwarding validation plan](./research/channel-forwarding-plan.md#review-and-validation-plan).
  On restricted networks, compare
  [on-demand relay](./research/channel-network-design.md#idle-room-peers-for-delivery-recovery)
  by measuring first picture, recovery when a peer leaves, load on an existing call
  and the cost of finding a path through two idle peers.
- [ ] **NAT field coverage.** Package the corrected survey client. Compare parallel
  surveys and search budgets under the same preparation deadline before changing the
  accepted limits.
  [Random-mapping and linear-extension controls](./research/nat-traversal.md#random-mapping-collision-control)
  Evaluate the
  [allocator proposal](./research/nat-traversal.md#allocator-prediction-controls)
  against held-out per-destination mappings with burst allocations and missing
  observations, then verify a bounded schedule through authenticated preparation and
  ICE transfer. Compare the
  [field survey's proposed pool](./research/nat-traversal.md#field-survey-and-search-order),
  created between two observations and published as a window per address, under the
  present deadline. Verify interface-scoped mDNS candidate resolution before adding
  a resolver. Define optional Server-port STUN exposure and authenticated ICE
  dispatch before adding a discovery responder to the existing socket owner. On
  difficult physical networks, measure sustained concurrent use and distinguish
  same-IP filtering from cross-IP mapping. Run a physical pair on a network with a
  counter per destination using the present search order and default servers.
  Measure partial-observation recovery and default-server reachability from several
  regions. Then compare a wider bounded set that retains each request's index and
  treats a step across a gap as unknown.
- [ ] **Codec capability and efficiency comparison.** Review the
  [codec interoperability proposal](./research/webrtc-encoder-pool.md#proposed-codec-interoperability-boundary)
  before extending codec or conversion implementations. Measure actual platform
  encoder/decoder and Browser capabilities. Under CPU/GPU contention, compare
  hardware and software execution on matched text and motion to establish whether
  switching helps. Separate capture/copy, encoding and network cost. Include
  compatible H.264 forwarding cost and sustained runtime adaptation. Keep congestion
  control with the RTC owner. Decide on AV1/HEVC integration separately.
- [ ] **Browser content and pool tradeoffs.** Compare text/motion hints through
  the actual startup, clone and pool paths before changing persistent content
  policy. Compare pooled and ordinary Host/relay delivery at matching quality,
  separating sender encoding from receiver and measurement cost. Keep the current
  pool until measured delivery tradeoffs justify narrowing or removing it.
- [ ] **Native representation selection.** Compare forwarding an available
  lower layer with encoding full-size output at the granted rate. Reuse existing
  encoder grants and prove readability, cadence and resource cost before changing
  layer preference.
- [ ] **Native GUI recovery acceptance.** Complete Windows WebView checks in
  both negotiation roles with the matching App. Reuse the
  [SDK and runtime controls](./research/nat-traversal.md#native-ice-disconnection-and-send-consent)
  for send-consent expiry, input release and branch recovery.
- [ ] **Shared-link website coverage.** Trace observed responses to the selected
  frame before extending discovery. Explain local website login before selection in
  the Japanese, Korean and Traditional Chinese picker text. Extend actual website
  and official embedded-player coverage toward VideoTogether's playback coverage.
  Verify source-issued media grants, supported commercial live sources, target
  Browsers and cross-network delivery. Verify provider restoration in the matching
  App and explicit audio selection on a real page with multiple AAC tracks. Retry
  girigirilove when the original player is accessible.
  [Playback and authority boundaries](./research/channel-network-design.md#synchronized-video-sources)
  · [Website evidence](./verification-status.md#current-evidence)
- [ ] **3.0 Native platform acceptance.** Investigate the WebView renderer exit
  during room navigation. On the matching Windows and Android packages, check
  same-room admission, two-way chat, Android image preview and live audio/video.
  Check owner entry through the Windows launcher, terminal and automatic startup.
  Verify physical Android capture and recovery after media-path loss, and Windows
  WebView entry with physical microphones and cameras. Exercise macOS Quit,
  Dock/Finder return, permissions, physical capture, sound and input. Verify Linux
  hardware encoding and physical sound, and complete the remaining Linux
  distribution OBS checks. Check the App source picker and Browser sharing on
  Cinnamon/X11 without a ScreenCast portal backend before deciding native capture
  support. [#552](https://github.com/TNTcraftHIM/Piik/issues/552) ·
  [Device evidence](./verification-status.md#device-evidence-boundary) ·
  [Local OBS coverage](./research/room-interactions.md#local-obs-input)
- [ ] **Enhanced microphone suppression on physical devices (#518).** Compare
  matched-level voice clarity, acoustic echo and mobile runtime cost for the
  optional RNNoise mode.
  [Microphone assessment](./research/media-fidelity.md#stronger-microphone-suppression)

## Held By Owner

- [ ] **Browser/App pairing codes.** Keep automatic App discovery and existing
  per-site approval. A separate first-connection pairing step is declined.
- [ ] **Non-Web desktop interface.** Keep the graphical status-window proof and
  native widget rewrite out of the desktop product.
  [Runtime assessment](./research/cross-platform-client-runtime.md#30-windows-native-entry-prototype)
- [ ] **Automatic room-voice exclusion from Native display sound.** Deferred
  from the first 3.0 internal test. Keep Browser playback; the
  [playback/AEC boundary](./research/channel-network-design.md#implementation-boundary)
  owns the later design constraints.
- [ ] **iOS native App.** Paused in favor of Browser use. Preserve the isolated
  implementation on `feat/ios-client`; native development and publication stay
  outside the current phase.
- [ ] **Additional collaboration cursors.** Deferred by the owner. Keep the
  shared system mouse; do not add multi-cursor or pointer-ownership visualization.
- [ ] **Persistent-loss estimator replacement.** Deferred on 2026-10-18.
  Keep mature congestion control and accept quality reduction under sustained
  high loss; concrete accounting/recovery defects remain ordinary bug fixes.
  [Evidence](./research/node-local-media-design.md#persistent-loss-with-low-source-utilization).
- [ ] **2.x remote control across multiple screens.** Deferred on 2026-10-17.
  Keep remote input bound to one process-wide source.
- [ ] **32-bit Windows/Linux Apps.** Deferred on 2026-10-02. No package or
  website option is planned.
- [ ] **Windows ARM64 App.** Deferred on 2026-10-03. Keep Windows downloads x64-only.
- [ ] **Alternative public-invitation providers.** Deferred on 2026-10-16.
  Keep Cloudflare Quick Tunnel. The [provider assessment](./research/cross-platform-client-runtime.md#alternative-invitation-providers)
  owns alternatives and tradeoffs.

## Parked Product Work

- **First-Join pacing.** Reopen only on an observed admission burst that closes a
  room writer. Review directory visibility and synchronization before adding a
  queue. On the same burst, check whether pacing keeps the writer open and preserves
  each user's permitted directory.
- **NDI and additional codecs (#535, #530).** Assess NDI through the existing
  OBS/DistroAV-to-WHIP input before considering another native dependency.
  VP9/AV1/SVC support needs a concrete interoperability and resource decision.
  AV1 and H.265 implementation is deferred by the owner; compare hardware
  efficiency, frame delivery and compatible fallback before proposing adoption.
  Transport feedback and retransmission remain with the existing RTC owner;
  investigate a demonstrated defect there separately from codec expansion.
- **Native H264 scene-change latency.** Revisit an encoder or SDK improvement
  that reduces coded-frame bursts while preserving quality and live recovery.
  [Encoder assessment](./research/webrtc-encoder-pool.md#h264-burst-and-recovery)
- **Keyframe request spacing.** Measure repeated receiver requests against
  existing output deduplication before adding a minimum interval that could delay recovery.
- **Server TCP media candidates.** Verify pinned SDK framing, Browser
  interoperability and integration with the existing pair owner before proposing
  a transport option. A TCP protocol enum alone does not establish support.
- **Virtual gamepads beyond Windows.** Check the macOS virtual HID prototype against
  the SDK. Verify runtime behavior with an entitled Mac App, and check Linux desktop
  permissions and physical game recognition.
  [Co-play assessment](./research/room-interactions.md#remote-co-play)
- **Platform output.** A registered receiver may act as an ordinary Viewer after
  the [platform-output gate](https://github.com/TNTcraftHIM/Piik/blob/main/docs/research/platform-output.md) passes.
- **Additional languages.** Review community catalogs and rendered UI through
  the [translation guide](./guide/translating.md).
- **Windows code signing.** Revisit when a trusted signing service is available;
  sign executables before archive checksums. Signing does not guarantee the end
  of antivirus cloud scanning.
- **macOS distribution signing.** Developer ID signing and Apple notarization
  need an Apple Developer identity. [#489](https://github.com/TNTcraftHIM/Piik/issues/489)
  reports first-launch blocking; the troubleshooting guide provides a scoped
  opening procedure, not a signing fix. Verify downloaded bundles on a Mac when
  signing becomes available.
- **Managed Demo hosting.** Keep the P2P-only Demo pending a concrete option. Decide
  on migration with the owner after comparing full costs and verifying public UDP,
  stable room authority and persistent SQLite data across a restart.
  [Provider assessment](./operations/website.md#managed-hosting-assessment)
- **Phone as a Host microphone.** Revisit only for a concrete use case. Decide
  whether it justifies
  [revocable Host pairing and a share-owned input](https://github.com/TNTcraftHIM/Piik/blob/e79e658d5f2430e2b40534b1dfe20b2d20d344b0/docs/research/camera-and-microphone.md#phone-microphone-assessment)
  beyond the existing microphone selector.
- **Mobile controlled endpoints.** Separate scope from desktop keyboard/mouse
  control and desktop co-play.
