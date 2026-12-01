# Mechanism audit, batch 2, reader E: NAT and relay paths

Tree read: `the checkout` at `32b69333` (2026-12-01). Paths are relative to it. Line counts
are production lines (tests excluded) and are estimates from reading, not tool counts unless stated.
Restriction-ledger ids are cited where a part is already there; R017 (the semaphore of two) is left out as asked.

Shared context for all six: Browser WebRTC owns its own ICE, STUN and TURN; everything below is Native (App and
Server) except the 13-line Browser admission in 23 and the status display in 22. A pair here is one physical
peer connection leased by the site (`core/transport.rs`).

---

## 22. Authenticated UDP preparation

### The job
Two friends who both run the App, where one sits behind a NAT that gives each destination a different port
(a "hard" NAT) and the other behind one that keeps its port, get a direct path within a few seconds instead of
one of them being carried by TURN, the Server or another friend. Ordinary ICE cannot do this: the hard side's
port toward the peer is unknown to anyone.

### The simplest form
The birthday-paradox method Tailscale describes (recalled, not verified; it is the source the record cites,
`docs/research/nat-traversal.md:160`): each side asks two or three STUN servers what its mapping is; the pair
exchanges observations and a shared secret through the site; the hard side opens N sockets toward the easy side's
one observed tuple; the easy side sends authenticated STUN checks to M random ports of the hard side's address;
the first authenticated mutual hit is handed to the existing ICE connection as one extra local/remote candidate
pair; ICE nominates. One strategy, one role split (hard pools, easy searches), one deadline. If both sides are
easy, ordinary ICE already connects them; if both are hard, nothing cheap helps and the relay paths serve.

### What the built form adds beyond the simplest form

Files: `prototype/channel-native/src/peer/preparation.rs` (813 production lines of 2,312), the driver in
`peer.rs` (`Pending::start` call at 2162-2172, `stop_preparation`, `prepared`, `preparation_result`, about 60),
`peer/transport.rs` (`Command::Adopt` 637-660, `PreparedPath` 2393-2398, shared IPv4 socket 920-937, about 50),
`channel-core/src/udp.rs` (70), `channel-core/src/wire.rs` (`UdpPreparation`, `UdpSignal`, `UdpObservation`,
`valid`, `target`, about 120), `channel-core/src/channel.rs` (`can_prepare_udp`, `preparation_for`, the UDP branch
of Signal validation, about 35), and the status display (`peer.rs` `PreparationAttempt`, `publish_preparation`
1348-1375; `channel-server/src/app.rs` 1793, 1852; `src/client/channel/app-link.ts` 365-390, 497-505;
`presentation.ts` 75-90; `session.ts` 452-460; `ChannelConnections.tsx` 132-140; `ChannelVoiceRooms.tsx` 52;
about 150 together). Total about 1,300.

| Part | Files and functions | Lines | Class | Reason |
| --- | --- | --- | --- | --- |
| STUN survey: route-selected source, up to three concurrent Binding transactions on one socket, send-ordered samples | `preparation.rs` `resolve_servers`, `survey_source`, `observe`, `bindings` | ~190 | needed | The survey is part of the simplest form. Concurrency (`5e92f10e`) and source selection (`60e3abec`) each fix a traced lab failure (a delayed reply exhausting the window; a split route losing replies) that the simplest form would still meet. |
| Partial observations kept as a measured endpoint (`Observed`) | `observe` 362-375, `wire.rs` `Observed` | ~20 | needed | The field survey records lost alternate-port replies on 9 of 13 networks (`nat-traversal.md:259`); the matched baseline without it delivered no frame in eight trials (`:320`). |
| Offer/Answer with secret, `Ready`, `Complete`, `Unavailable` signals | `exchange_observations`, `check_plan`, `wire.rs` `UdpSignal` | ~90 | needed | Secret authenticates the checks; `Ready` lets the pool exist before the search; `Complete` is mutual proof (`3f52e4a8` fixed a one-sided handoff); `Unavailable` ends the other side at once. |
| Random pool (256 sockets) and search (1,024 targets) | `ProbePlan::new` first two arms, `check_plan` random branches, `search_targets` | ~110 | needed | This is the simplest form itself, and the only part with a lab result where ordinary ICE failed (`nat-traversal.md:163-170`). |
| Stratified, bit-reversed target order instead of a uniform distinct sample | `stratified_targets`, `search_targets` | ~35 | unobserved | The record's own bound: at full budget a uniform distinct sample misses a 256-port pool 1.650% of the time against 1.664% for strata (`nat-traversal.md:190-193`). The gain is earlier coverage, a median 126 against 166 probes in simulation (`:276`), about 80 ms at 2 ms per probe. No person-visible case traced. |
| Easy-to-easy "target check": 8 fresh sockets or the retained one, 7 rounds at 100 ms, 64-packet budget, toward the peer's observed port | `ProbePlan::new` `_` arm (non-random), `check_plan` round arm 643-650 and the non-random budgets 593, 608, 633-634; `Stable` versus `Observed` split | ~45 | twice | When both mappings keep their port, ordinary ICE already checks the same server-reflexive tuples from the shared IPv4 socket and punches APDF filters by sending both ways. No record shows this branch connecting a pair ICE missed. |
| Sequential prediction: classify a constant step, target `last+4*step`, alternate `last+8*step` | `observe` 376-391, `ProbePlan` alternate 425-435, `wire.rs` `Sequential`, `valid`, `target` | ~35 | unobserved | Only programmed allocators show it working (`nat-traversal.md:75-98`). The field survey argues against its premise: per-destination counters cannot be read from other destinations (`:270-273`), the one shared counter moved 300-550 ports a second (`:252`), and the same-port defaults "produced apparently sequential mappings on a campus where peer destinations used separate counters" (`:297-299`). The random pool already reaches any contiguous 256-port block within 512 targets (`:190-191`), which is what a sequential allocator produces. |
| Hostname label validation of STUN URLs | `udp.rs` `parse_stun` 57-69 | ~12 | defence | Operator configuration. An invalid name fails its DNS lookup and preparation ends in ordinary ICE; the check only changes whether the capability is advertised. Scheme and port parsing stay. |
| Prepared socket adoption into the live ICE agent | `transport.rs` `Command::Adopt`; `Prepared::commit` | ~30 | needed | The handoff to ICE is part of the simplest form; skipping adoption when ICE already holds send consent and no TURN exists avoids useless work. |
| Per-flow status rows (running, prepared, selected, unsuccessful) to the page | `peer.rs` `publish_preparation`, `PreparationAttempt`; App relay; page schema and display | ~150 | plan | Status transparency is on record (`docs/standards/media-status.md`; `docs/todo.md:35` "verify preparation feedback"; `3d460bb4`). |
| ...of which the flow, publication, room and binding expansion done in Native and again on the page | `publish_preparation` 1350-1366; `session.ts` `scopedNativePreparation`; schema fields `roomId`, `bindingId`, `publicationId`, `flowId`, `connectionId`, `direction` | ~35 | twice | The page already maps pairs to flows from its own snapshot (`receivingUdpPreparation` walks `state.pairs`). Native need only publish `pairId` and state; pair ids are fresh per lease. |

### Fixed numbers, queues, one-at-a-time rules and timers (R017 left out)

| Constant or rule | Where | What it limits for a person | What forces it |
| --- | --- | --- | --- |
| Preparation lifetime 5 s, survey and search together | `preparation.rs:99` | A slow survey or late signal ends the attempt; ICE continues | Nothing found. NAT UDP mappings live far longer (RFC 4787 REQ-5, two minutes). Its working role is bounding 256 sockets and the R017 slot. |
| Survey window 1.5 s | `preparation.rs:353` | Slow STUN replies classify nothing | Nothing found; the record traces a failure the window itself caused (`nat-traversal.md:304-306`) |
| 2 ms mean send interval | `preparation.rs:46` | Search takes about 2 s for 1,032 sends | Nothing found beyond the matched control's choice |
| 256 pool sockets | `preparation.rs:38` | Hit probability | Follows the cited Tailscale analysis; not forced |
| 1,024 targets (+8) | `preparation.rs:41-42` | Hit probability against traffic | Measured choice, 55 to 63 of 64 mappings reached (`68d1409d`, `nat-traversal.md:172-176`); not forced |
| 16 replies, 8 triggered requests (random) | `preparation.rs:43`, `:634` | Answers to an authenticated peer | Nothing found; the peer is authenticated by the shared secret |
| 64-packet budget, 8 sockets, 7 rounds at 100 ms (non-random) | `:37`, `:593`, `:643` | Easy-to-easy attempts | Nothing found; goes with the removal below |
| Signal queue of 4, full fails preparation | `preparation.rs:95`, `:134` | A burst of signals ends the attempt | Nothing found |
| At least two distinct STUN authorities | `udp.rs:33` | No preparation with one server | Forced by method: one destination cannot reveal destination-dependent mapping (RFC 5780 §4.3) |
| At most three STUN destinations | `resolve_servers` 296 | Survey width | Three samples are the minimum that show a step; forced only while Sequential exists |
| Step within ±16 | `preparation.rs:383` | Sequential class | R084 |

### Removals
- **Easy-to-easy target check (twice).** `ProbePlan::new` keeps two arms: local easy with remote hard gives
  `Search`, local hard with remote easy gives `Pool`; every other combination returns an error and the pair keeps
  ordinary ICE, as the both-hard case already does. In `check_plan` the 100 ms round arm, the 8-socket branch,
  `CHECK_PACKET_BUDGET` and the random/non-random ternaries go; `Stable` and `Observed` merge into one easy
  observation (wire, `MappingKind`). A person meets nothing: ICE checks the same tuple. Risk: a NAT whose mapping
  keeps its port only per socket while ICE's shared socket is mapped differently; no record traces one. About 45
  lines leave, none added.
- **Sequential prediction (unobserved).** Any observation whose ports differ is hard and takes the pool role.
  `Sequential`, its step test, `target`'s step arithmetic and the alternate go. A person on a slow shared counter
  is served by the pool (a contiguous block is reached within 512 targets) at the cost of 256 sockets instead of
  8; two sequential peers fall to ordinary ICE and relays, as two partially observed sequential peers already do
  (`nat-traversal.md:321-322`). About 35 lines leave.
- **Stratified order (unobserved).** Draw 1,024 distinct uniform ports in 1,024-65,535 (a partial shuffle).
  About 30 leave, 5 added; the expected hit is later by tens of probes.
- **Status expansion done twice.** Native publishes `{pairId, state}` per prepared pair; the page joins it with
  `state.pairs` it already reads. About 35 leave.
- **STUN hostname label rules (defence).** Keep scheme, port and non-empty host. About 12 leave.

### Verdict
`over_built`, about 10% removable (about 150 of 1,300 lines). Confidence medium. Not checked: whether str0m's ICE
on the shared IPv4 socket has any behaviour that makes the easy-to-easy branch succeed where ICE fails (I found no
record of it); field rates of any strategy (none exist); lines in the 1,500 test lines.

---

## 23. One-sided linear port prediction

### The job
A friend in the App behind a slowly counting NAT reaches a friend in a Browser directly, where the Browser can
neither open a socket pool nor search ports; the App offers the Browser a few predicted ports of its own mapping.

### The simplest form
Native already sends three STUN requests from the pair's socket during ordinary gathering. If the three mapped
ports advance by a constant step, signal a handful of server-reflexive candidates at the next ports in both
directions, in the current ICE generation, once, and stop at the first ICE connection. The Browser treats them as
ordinary candidates. This is the "sequential prediction" of the cited Takeda draft (recalled).

### What the built form adds
Files: `peer/linear.rs` (178 production lines), hooks in `peer/discovery.rs` (`binding` 355, 379-390, `Config`,
about 25), `peer/transport.rs` (`linear_enabled`, `linear_current`, exclusive socket rule at 894, about 12),
`core/wire.rs` `CandidateOrigin::Linear` (about 10), `src/client/webrtc/linear-ice-candidate.ts`
`LinearCandidateAdmission` (13 of 44; the rest is shared generation parsing) and `channel/transport.ts` 106, 158, 957.
About 240.

| Part | Files and functions | Lines | Class | Reason |
| --- | --- | --- | --- | --- |
| Cohort per IPv4 base, first base with three samples in send order wins | `linear.rs` `Linear`, `Cohort::sent`, `resolved` | ~90 | needed | Send order is what shows a step; multiple bases are real (`02dfc675`, `nat-traversal.md:227`). |
| Template candidate kept per observed IP | `Cohort::candidates`, `templates` | ~20 | needed | str0m reports a registered candidate only on first insertion; deduplicated mappings lost the batch (`0e2edb07`). |
| Hypothesis rewrite keeping foundation, priority, ufrag | `hypothesis` | ~15 | needed | The Browser must pair it with the current generation. |
| Exclusive per-pair sockets for Browser pairs | `transport.rs:894-941` | ~10 | needed | A shared socket's counter is consumed by other pairs; the prediction is per socket. |
| Browser admission: drop after connect, current generation, at most 16, no duplicate | `LinearCandidateAdmission.admit` | 13 | mostly R020; generation check twice | The 16 cap is R020/R084. The generation check repeats the WebRTC rule that `addIceCandidate` rejects a `usernameFragment` not in the remote description (W3C WebRTC, recalled). |
| Sequential step test written a second time | `linear.rs` `resolved` 133-150 against `preparation.rs` `observe` 376-391 and `wire.rs` `valid` | ~12 | twice | One function could classify both; vanishes if 22's Sequential goes. |

### Fixed numbers, queues, rules, timers
| Constant or rule | Where | What it limits | What forces it |
| --- | --- | --- | --- |
| 8 ports each side, step ±16, cap 16 | `linear.rs:151,156`, `linear-ice-candidate.ts:12` | Number of guesses | R084, R020 |
| Three samples | `Cohort::sent` | Needs three replies | Forced: two samples cannot show a constant step |
| One batch per pair, first base only | `Linear::candidates` 51-53 | A later base cannot predict | Nothing found beyond R084's scope |
| Ports at or above 1024 | `resolved` 156 | Low ports never guessed | Nothing found (NATs rarely allocate them; harmless) |

### Removals
- Browser generation check (twice): drop `currentCandidateGeneration` from `admit` and let `addIceCandidate`
  reject; a rejected candidate then no longer spends one of the 16 slots before being refused. About 2 lines.
- Shared step classifier (twice): about 10 lines, only if 22 keeps `Sequential`.

### Verdict
`as_needed` in form, about 5% removable. Confidence medium on the form, low on its value: there is no field
success, and the field survey (cited under 22) found the sequential premise false on the per-destination-counter
and fast-counter networks and misleading on one campus. Whether to keep a Browser-facing prediction with no field
evidence is the owner's product question (canon: "Direct paths are worth real effort"); `docs/todo.md:38` already
holds the field measurement. Not checked: whether Native peers ignore incoming linear candidates on every path.

---

## 24. NAT64

### The job
A friend whose App runs on an IPv6-only network with a DNS64/NAT64 translator, and no OS-provided IPv4 (CLAT),
reaches a friend who has only IPv4 candidates directly.

### The simplest form
Nothing in Piik. Android provides 464XLAT/CLAT on IPv6-only networks, so the App gets an IPv4 address and ordinary
IPv4 ICE works; STUN and TURN named by hostname reach their servers through DNS64's synthesized AAAA records with
no app code; where neither holds, TURN, a friend's relay or the Server's transit carries the pair (recalled, not
verified: Android CLAT since 4.3; desktop CLAT on Windows and macOS is recent or partial). Inside the mechanism,
the simplest synthesis is RFC 7050 discovery and the RFC 6052 layouts, which is what is built.

### What the built form adds
Files: `peer/nat64.rs` (176 production lines of 352), `peer/discovery.rs` `nat64`, `deliver_nat64` (38),
`peer/transport.rs` (`nat64` field, `nat64_candidate`, IPv6 refresh hook 1927, retirement at 1956, 2077, 2268,
2287, 2292; about 30). About 245.

| Part | Files and functions | Lines | Class | Reason |
| --- | --- | --- | --- | --- |
| Whole mechanism: DNS64 discovery, six layouts, aliases for IPv4 UDP candidates | all of the above | ~245 | unobserved | Added as a feature (`2cd64413`), no traced failure; one lab translator with a `/64` prefix (`nat-traversal.md:137-142`); "physical networks ... remain outside this evidence". |
| Start on a late IPv6 base | `transport.rs:1927`, `b079e283` | ~10 | unobserved | Same. |
| Well-known-prefix filter for non-global IPv4 | `global_unicast`, `Prefix::permits` | ~20 | needed within the mechanism | RFC 6052 §3.1 forbids the WKP for non-global addresses. |

### Fixed numbers, queues, rules, timers
| Constant or rule | Where | What it limits | What forces it |
| --- | --- | --- | --- |
| DNS64 lookup 5 s | `discovery.rs:284` | A slow resolver gives no aliases | Nothing found |
| At most 8 prefixes, 16 answers read | `nat64.rs:56`, `discovery.rs:297` | Prefix count | Nothing found (harmless) |
| Six prefix lengths, two well-known addresses | `nat64.rs:9-10` | Layouts | RFC 6052 §2.2, RFC 7050 §2 |
| Aliases share the 128-candidate bound | `nat64.rs:57` | Alias count | General bound of mechanism 21 |

### Removal
Remove `nat64.rs`, the two discovery functions and the transport hooks; about 245 lines leave (and 175 test
lines). A person on an IPv6-only network without CLAT, opposite an IPv4-only peer, connects through TURN (a
hostname TURN URL resolves through DNS64), a friend's relay or the Server, or not at all where none exists. Risk:
desktop IPv6-only Wi-Fi without CLAT (conference or enterprise networks) loses direct paths.

### Verdict
`not_needed_by_the_essence`: the essence names gateway mappings and predicted candidates, not NAT64, and the
platform's CLAT plus relays cover the case. A product choice for the owner; a person would lose direct paths only
in the case above. Confidence medium-low: I did not verify current desktop CLAT coverage or how often App users sit
on such networks.

---

## 25. Gateway port mappings

### The job
A friend whose home router supports UPnP, PCP or NAT-PMP gets an extra reachable address for the App without
touching the router, so a pair that filtering would block connects directly.

### The simplest form
Tailscale's `portmapper` (the library used here) probes the gateway, asks for a mapping of the socket's local port,
renews it and reports the external address; Piik adds that address as a server-reflexive candidate and releases
the mapping when the socket goes. One owner per mapped socket.

### What the built form adds
Files: `peer/mapping.rs` (152 production lines), `peer/transport.rs` runtime `gateway`/`mapped` state 534-626 and
`admit_gateway`, `add_gateway_candidate`, `clear_gateway_observation` (about 50), `peer.rs` per-pair `mapping`
2972-2978 and `close_pair` 3735-3747 (about 18). About 220.

| Part | Files and functions | Lines | Class | Reason |
| --- | --- | --- | --- | --- |
| Gateway lookup off the runtime, wait for the host candidate on the gateway's interface | `Mapping::start`, `select_base` | ~30 | needed | Mapping a socket on another interface publishes a useless address (`f2ad5b85`). |
| Forward external-address updates; absence clears | `forward` | ~20 | needed | The router may change the port or expire the lease. |
| Two owners: one shared-socket producer in the transport runtime, one per pair in the peer driver for exclusive sockets | `transport.rs` 570-626 and `peer.rs` 2972-2978, 3735-3747, `add_gateway_candidate` non-shared branch | ~25 of the 68 | twice | Both map one socket for its lifetime; the runtime already owns every socket and its retirement. |
| Gateway probe diagnostics event | `with_lookup` 61-70 | ~10 | needed | Field acceptance needs to know which protocol answered. |

### Fixed numbers, queues, rules, timers
| Constant or rule | Where | What it limits | What forces it |
| --- | --- | --- | --- |
| Candidate queue of 128, a full queue drops | `mapping.rs:47`, `:38` | Late host candidates | Nothing found; harmless |
| IPv4 host candidates only | `eligible` | No IPv6 pinholes | PCP can open IPv6 pinholes; nothing found that forbids it, but nothing records a need |
| Renewal timing | portmapper | Lease life | The library's protocol timers |

### Removal
Make the transport runtime the one owner: when it installs a socket for an engine it starts or feeds that socket's
`Mapping` and closes it when the socket's last user retires, for exclusive and shared sockets alike. The driver's
`mapping` field and its start, observe, cancel and close go, and so does the non-shared branch of
`add_gateway_candidate`. About 25 lines leave, about 5 are added. Nothing changes for a person. Risk: the driver's
path keys on emitted candidate events; the runtime must see refreshed exclusive bases too.

### Verdict
`as_needed`, about 9% removable (one owner instead of two). Confidence medium-high. Not checked: any field call
that depended on a gateway lease (none recorded).

---

## 26. TURN allocations and relay I/O

### The job
A friend in the App on a network that blocks direct UDP (or behind two hard NATs) still connects through the
operator's TURN server, over UDP, TCP or TLS on 443.

### The simplest form
What libwebrtc's `TurnPort` does for Browsers (recalled): per peer connection, resolve each configured TURN URL,
allocate with long-term credentials, add the relayed candidate, create permissions for peers, carry data in Send
indications or ChannelData, refresh, and deallocate. str0m has no TURN client, so Native must wire `rtc-turn`
to its sockets.

### What the built form adds
Files: `peer/turn.rs` (372), `peer/turn_stream.rs` (148), `peer/transport.rs` (`TurnReady`, `drain_turn`,
`close_turn`, the Transmit branch 2201-2219, `retired_turn`, about 70), shared URL parsing in `discovery.rs`.
About 600 own lines; the vendored `native/third_party/rtc-turn` (5,041 lines) is a dependency whose only local
change is a stale-nonce Refresh retry, tracked for retirement at `docs/todo.md:266`.

| Part | Files and functions | Lines | Class | Reason |
| --- | --- | --- | --- | --- |
| Concurrent resolution and setup, one address per family | `turn::setup` | ~70 | needed | A stalled TLS handshake must not hold another URL (comment, `3f3202ec`); both families are real. |
| UDP, TCP and TLS transports with framing | `Endpoint::setup`, `turn_stream.rs` | ~190 | needed | TLS on 443 is the usual way through restrictive firewalls; framing is protocol. |
| Pending permission queue | `Endpoint::send`, `Pending`, `pending_units`, the `available` sum in `drain` | ~35 | needed | Permissions are created on first send; without the queue the first ICE checks are lost until retransmission. libwebrtc instead creates permissions when a remote candidate arrives (recalled); that is no shorter. |
| Stream writer reserve: shed relayed data when 4 or fewer slots remain | `Stream::write` 29-38 | ~10 | needed | Without it a full queue fails the whole allocation; with it data is shed as UDP would, and refresh survives. |
| Failure removes the endpoint, invalidates its candidate | `drain_turn` | ~25 | needed | ICE must stop using a dead relay. |

### Fixed numbers, queues, rules, timers
| Constant or rule | Where | What it limits | What forces it |
| --- | --- | --- | --- |
| DNS lookup 5 s | `turn.rs:35` | A slow resolver loses that URL for the pair | Nothing found (lookups already run concurrently) |
| TCP/TLS connect 5 s | `turn.rs:139` | A slow handshake loses that URL | Nothing found |
| At most 128 allocations per pair | `turn.rs:83` | Never reached | Nothing found; harmless |
| 128 frames per stream, 4 reserved | `turn_stream.rs:10`, `:29` | Burst on a slow stream | Nothing found for the sizes; the reserve's purpose is above |
| 128 pending permission units per pair | `transport.rs:2203` | Early checks queued | Nothing found |
| One address per family per URL | `turn.rs:41` | Alternative addresses of one name unused | Nothing found |

### Removals
None proposed.

### Verdict
`as_needed`, about 0% removable. Confidence medium-high. Not checked: whether `rtc-turn` refreshes permissions
itself (I assumed it does); behaviour under TURN server rotation.

---

## 30. Optional site transit

### The job
When friends cannot reach each other and no friend can relay, a group running its own Server can let that Server
carry the screen, voice or file, ranked after every friend's path, at the operator's cost and with the room's
consent.

### The simplest form
The Server's Native endpoint, which already exists to host rooms, joins the route planner as one more relay
candidate ranked last; one operator switch offers it; the site refuses a writer's plan that uses it without the
offer. The planner, leases and media paths are the ones friends use.

### What the built form adds
Files: `channel-server/src/main.rs` 61-66 (switches), `channel-server/src/lib.rs` (service registration, about
20), `peer/server_udp.rs` (94, fixed listeners shared with hosting), `channel-core` `host.rs` `TransitKinds`,
`ServiceTransit`, `room.rs` `service_endpoint`, `selected_service`, relay filtering 1405-1520, `channel.rs`
`byte_transit`, projection checks 493-530 and 1590-1660, `remote.rs` 624-650, `access.rs` `allow_service_relay`.
About 300 core lines are transit-specific; I did not read every one of the 163 references.

| Part | Files and functions | Lines | Class | Reason |
| --- | --- | --- | --- | --- |
| Per-kind switches (screen, voice, files) | `main.rs:61-66`, `TransitKinds`, `offered` in `room.rs:1517-1520`, channel checks | ~40 | plan | Owner decision recorded in `039a5dfe` and `channel-server/README.md#site-forwarding`. |
| Room preference `allowServiceRelay` | `access.rs`, `host.rs`, `room.rs` `selected_service` | ~30 | plan | Same record; `docs/research/channel-network-design.md:541`. |
| Site rejects a projection that gives the service an unoffered kind or an unconsenting room | `channel.rs` 1590-1660, 493-530 | ~60 | needed | The writer can be any creator's device; `Channel::accept_host` is a real boundary, and the operator pays. |
| Transit view without Read (service gets routes, not history) | `room.rs` `transit_endpoint`, `channel.rs` `byte_transit` | ~40 | needed | Canon: forwarding authorizes only what it carries. |
| Withdrawing proofs when the service socket changes | `room.rs` `service_endpoint` | ~20 | needed | A new service connection cannot inherit the old one's delivery proofs. |
| Fixed listeners with optional advertised public address | `server_udp.rs` `bind`, `mapped_candidate` | ~70 | needed | A Server behind a port forward must advertise its public tuple; shared with hosting. |
| One transport runtime holds the listeners at a time | `ServerUdp::lease` | ~15 | needed | Two readers on one UDP socket split its datagrams (OS behaviour). |

### Fixed numbers, queues, rules, timers
| Constant or rule | Where | What it limits | What forces it |
| --- | --- | --- | --- |
| Transit off by default | `main.rs:66` | No Server relay unless offered | R076 |
| Per-kind defaults on | `main.rs:62-64` | Kinds offered | Owner decision (`039a5dfe`) |
| One runtime per listener set | `server_udp.rs` `lease` | A second runtime gets no transport | OS socket semantics |

### Removals
None proposed.

### Verdict
`as_needed`, about 0% removable. Confidence medium: the planner weave in `room.rs` and `channel.rs` was read at
its transit branches, not line by line, and its ranking belongs to route planning, judged in the first batch.
