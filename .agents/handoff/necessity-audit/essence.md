# Piik: business base logic

Sources: `docs/canon.md`, `README.md` and the main flows of the 3.0 code. Short paths: `core/` is `prototype/channel-core/src/`, `server/` is `prototype/channel-server/src/`, `native/` is `prototype/channel-native/src/`, `client/` is `src/client/channel/`.

## 1. Purpose

Piik lets friends who trust each other meet at a link, talk, and share and watch screens with low delay and a clear picture, using only a browser. Anyone hosts it from their own device, media travels between participants first, and nothing depends on a service the project runs.

## 2. Actors and who decides

- **The site** (in code: channel, domain; `core/channel.rs`). Decides who is a member and who is the owner, who may create rooms, the room directory, where room writers live, which two endpoints connect, and whether its own service forwards. It relays signalling and room requests and holds no room policy.
- **A room's writer** (`core/host.rs` `RoomHost`, `core/room.rs` `RoomRuntime`). Exactly one per room: the creator's Browser or App on a lightweight site, the Server on a hosted site. Decides who may read the room, its settings, the order of messages, the live activities and who receives each from whom. It saves before it confirms.
- **A person's device** (a Browser page, or the App's Native endpoint joined as the same person). Decides to capture, to speak, to accept remote control, how much it forwards for others and which sites its App serves, and keeps its own files.
- **The operator** sets the address, STUN and TURN servers, creation policy and forwarding switches at start.

## 3. Essential facts, each with one owner

- Site identity, owner key, members (name, picture, credential digest), creation policy, hosting mode, room directory: the site (`Identity`, `Channel`), saved in `channel.sqlite`.
- Sessions, connections, capabilities, peer pairs with their flow leases, each room's current writer binding: the site (`TransportBook`, `RemoteRoom`), never saved.
- Room policy (access, password hash, invitation key, grants, voice bitrate, relay capacity), confirmed messages, reactions, attachment descriptions: the writer (`RoomState`), saved in that room's own store (a SQLite file or IndexedDB).
- Presence, publications, voice state, watch activities, subscriptions, delivery trees and their proofs: the writer (`RoomRuntime`), never saved. The site keeps only the last projection it accepted.
- File bytes: the participants who hold them.
- Personal credential, signing key, preferences, forwarding limit: the person's device.
- Approved sites and how this device's own site is published: the App (`server/app_sites.rs`).
- Capture, encoders and peer connections: each runtime, never saved.

## 4. Essential operations

1. **Enter a site.** The page opens one WebSocket and sends Join with a name, its saved credential and a signing key. A newcomer becomes a member and receives a credential; the owner proves itself with the owner key or a one-time local launch ticket. The site replies with a full snapshot and sends a new one after every change.
2. **Make a room.** A permitted member asks, the site assigns the id and reserves the entry, the writer creates the stored room and registers, the site binds it.
3. **Enter a room.** Members read a public room. A private room admits by password or invitation key, checked by the writer, which saves a grant.
4. **Chat.** A signed request travels over the site connection to the writer, which stores it and then confirms to every reader. A file is described in its message; its bytes are pulled between peers and checked against the hash.
5. **Talk.** Join voice, open the microphone, publish audio; everyone in voice receives every other speaker.
6. **Share a screen.** Choose a source in the Browser picker or the App's capture and publish it.
7. **Watch one.** Subscribe; the writer places the viewer in that publication's tree; the site turns the tree into pair leases; the two endpoints build one peer connection, signal through the site and report it connected; the viewer reports decoded frames as proof.
8. **Pass a picture on.** A viewer forwards the stream it receives to the next viewer, within the capacity that person allows. The site's service carries only receivers no participant reaches, and only where operator and room allow.
9. **Reach across NATs.** ICE with the site's servers; Native endpoints add gateway port mappings and predicted-port candidates; a failed pair is reported and another path is tried.
10. **Watch a video together.** One person starts it; position is shared; bytes come from the web or from that person's device.
11. **Hand over control.** Only the sharer's App authorizes and executes a viewer's input.
12. **Run the App.** A loopback service starts this device's own site on the LAN, through a public tunnel or at the person's own address, and for each approved site runs one Native endpoint that hosts that person's rooms, captures and forwards.
13. **Run the Server.** One program serves the page, the site and a Native endpoint that writes hosted rooms and optionally forwards.
14. **Back up and restore** a site or a room, by its owner.

## 5. Real boundaries

Untrusted input enters here, so validation here is legitimate:

- The site socket: `server/domain.rs` `upgrade` (origin, socket count, frame size), `core/wire.rs` `Request::parse`, `core/lib.rs` `Authority::join` and `Authority::handle`.
- A writer's output, which may come from any creator's device: `core/channel.rs` `Channel::accept_host`.
- What reaches a writer: `core/host.rs` `RoomHost::dispatch`, and signed requests through `Channel::relay_conversation` and `core/conversation.rs` `verify`.
- Room entry: `core/access.rs` `RoomState::enter`.
- Signalling between two members: `Signal::valid` and the Signal branch of `Channel::handle`.
- Bytes from a peer: `core/file_delivery.rs` `FileDelivery::chunk`; media in `native/media/incoming.rs`.
- Remote input: `core/input.rs`, `native/input/mod.rs`.
- Any web page calling the App: `server/app.rs` `access`, `upgrade`, `approve`.
- Saved state and imported backups: `DomainStateHeader::validate`, `RoomState::validate`, `RoomBackup::stage`.
- Operator configuration: `server/main.rs`.
- Addresses to watch: `validate_watch_url`.

Unreliable things: the site connection, every peer path, the tunnel, a storage write, a capture source, a writer's device leaving.

## 6. General recoveries that already exist

- **Site connection drops, Browser.** `client/session.ts` `ChannelSession.connect` reconnects with the same session; `beginRecovery` gives up live state when the window ends; the welcome branch of `receive` resyncs media, files, hosted rooms and watches.
- **Site connection drops, Native.** `native/session.rs` `Session::drive` reconnects in a loop and calls `Session::release` when the window ends.
- **The site's side of both.** `core/identity.rs` `Identity::admit` resumes a session inside `RECOVERY_MS`; `Authority::expire` retires it afterwards. `server/domain.rs` `session` pings and closes a silent socket.
- **A writer leaves and returns.** `RemoteRoom::pause` answers waiting requests as unknown; `Channel::register_host` with `RemoteRoom::bind` rebinds; `client/browser-hosting.ts` `BrowserHosting.restore` and `Session::apply_event` in Native reopen and register stored rooms.
- **A request fails or is lost.** A request with an id gets a reply; `Rollback::restore` in `core/lib.rs` undoes a change whose save failed; `ChannelSession.rejectRequests` fails the rest on disconnect; the person asks again. A resent chat message stays one message by `core/history.rs` `retry_key`.
- **A peer path fails or never forms.** `client/transport.ts` `ChannelTransport.fail`, with its preparation deadline, and `Driver::fail` in `native/peer.rs` report the pair failed; `TransportBook::retire` and `expire_discovery` drop it; `core/connectivity.rs` `repair_candidate` and `retry_candidate` choose the next pair; `RoomRuntime::failed_pair` and `reconcile_with_pairs` replan the trees.
- **A route change stalls.** `Channel::wake_hosts` wakes the writer at its deadline; `Publication::expire` ends the pending change; `Plan::retry_required` lets failed parents be tried again.
- **Negotiation falls out of step.** `ChannelTransport.signal`, `retryOffer` and `resync`.
- **A picture breaks.** `Video::request_keyframe` in `native/media/video.rs`.
- **A file source goes away.** `FileDelivery::peer_failed`, `request_failed` and `expire`; `ChannelAttachments.resume`.
- **A shared video fails.** `followWatchFailure` and `resumeWatches` in `client/session.ts`.
- **The App link drops.** The `onClose` handler in `ChannelSession.connectApp` clears it; the next action connects again.
- **The tunnel or the site process stops.** The tunnel program reconnects itself; if it exits, `run` in `server/app_domain.rs` reports the stop and the next `begin` starts afresh. `serve_server` in `server/lib.rs` exits on an unexpected stop, the supervisor restarts it (`deploy/container/compose.yaml`), and `Domain::open_with_options` reloads what was saved.

## 7. What the platforms already provide

- **WebRTC, in the Browser and in the Native library (str0m):** candidate gathering and connectivity checks, consent freshness, encryption, congestion control and bitrate adaptation, retransmission and keyframe requests, jitter buffering, simulcast layers, reliable ordered data channels with backpressure, offer and answer rules, statistics.
- **The Browser:** the capture picker and its permission prompts, the secure-context and autoplay rules, same-origin and private-network rules, WebSocket, IndexedDB transactions, media elements, WebAssembly, local storage.
- **Native libraries:** STUN and TURN clients, gateway port mapping, TLS, SQLite transactions, the system capture and encoder interfaces.
- **The operating system and tools:** sockets, file locks, timers, permission dialogs, process supervision and restart, and the tunnel program's own reconnection.
