# Hubs and owners: a design for the connection hubs

A proposal from the review line. It extends
[ADR-0015](../../../docs/adr/0015-browser-session-lifetime-owners.md) from
the page's session to the App's and Native's, and fixes the shape of the seam
that the ADR left open. The maps beside this file are its evidence.

## The problem, in facts

Five of the six largest files are one object or one loop for each connection
that holds the state of every feature using it (the table in the
[index](./README.md)). ADR-0015 named what follows from that shape on the
page, and the maps show the same three things in the App's `connection`
(one function of 1,202 lines, thirteen pieces of state written by more than
one job), Native's `Session` and Native's `Driver`:

- lifetimes share fields with several writers;
- currency after an await is proved again at each site (102 early returns
  and 97 caught errors in the page's session, a flag checked on each
  completion in the App's loop);
- a feature added inside the shared loop is made safe by a slot that admits
  one at a time and a deadline on each send (32 uses of one five-second
  constant in `app.rs`).

The tests show the same shape from the other side. They repeat little: of
about 135,000 lines the same-shape remainder is under a thousand. Their
weight is construction, three quarters and more of their lines where it was
counted, because a test of one feature builds the whole hub. The session's
test file is 20,060 lines for 4,217 of source
([inventories](./tests/)).

One owner that the ADR already separated shows what was left open.
`VoiceParticipation` is built from sixteen members of the session, fifteen of
them callbacks, among them one that reads the published view and three that
write it. The code moved
and the coupling stayed.

## What mature projects do with this shape

- **The unit is one owner for each feature for each connection-like
  instance.** A Phoenix channel is "one channel server lightweight process
  ... per client, per topic". Firefox has "only one pair per actor type, per
  frame". Chromium attaches a `DocumentService` or a `DocumentUserData` to a
  document for each feature. mediasoup has a Producer or a Consumer for each
  stream.
- **The owner's life is the instance's life, so staleness is structural.**
  Chromium's `DocumentService` is deleted when its frame is deleted or
  "commits a cross-document navigation", and exists because an
  implementation once "performed a permission check using the wrong origin".
  Trio: "the nursery block doesn't exit until all the tasks inside it have
  exited." Tokio's `JoinMap`: a replaced task is cancelled and "a subsequent
  call to `join_next` will not return a cancelled `JoinError` for that
  task."
- **The hub and an owner meet on a narrow, named surface, and the move comes
  before the narrowing.** libwebrtc split `PeerConnection` into an offer and
  answer handler, a transmission manager, a data channel controller and a
  transport controller. Its `PeerConnectionSdpMethods` "defines the functions
  that are needed for SdpOfferAnswerHandler to access PeerConnection internal
  state"; an earlier revision passed the whole `PeerConnection`. VS Code:
  "a contribution should never reach into the internals of another
  contribution."
- **Callbacks across a connection are what the sans-I/O projects left.**
  str0m is "just an enormous state machine that is driven forward by
  different kinds of input", with no callbacks and no channels. webrtc-rs
  moved to that form after callbacks that "live forever" leaked and
  deadlocked.
- **They differ on one point.** Erlang, Phoenix and Tokio actors give an
  owner its own process or task. Chromium, libwebrtc and VS Code keep owners
  as plain objects on one thread and tie their lives by ownership and
  disposal.

On the criterion and the method, the texts agree. Parnas: "it is almost
always incorrect to begin the decomposition of a system into modules on the
basis of a flowchart", begin instead with "design decisions which are likely
to change", and "modules will not correspond to steps in the processing".
Ousterhout: a module is deep when a simple interface hides much, and
"classitis" is the mistake that "classes are good, so more classes are
better". Beck: "make the change easy, then make the easy change", and never
structure and behaviour in one commit. Feathers: tests that pin what the code does today come first.

The limits come from the same people. Carmack inlines long functions because
"the real enemy addressed by inlining is unexpected dependency and mutation
of state", which is the enemy here too, and he breaks at "heavyweight
objects". Metz: "duplication is far cheaper than the wrong abstraction."
Beck tidies only when it makes the next change cheaper.

## The decision proposed

1. **An owner for each feature lifetime, for each connection instance, and
   few of them.** An owner hides a decision that can change and holds a
   lifetime a person starts and ends. A job with neither stays where its
   information is. The cut follows what each part hides, never the order in
   which a message is handled.
2. **An owner is a plain object in the hub's own task or thread.** It is not
   a task of its own. The features of one connection share that connection's
   order, and a task for each would add a queue with a capacity, an order
   that is no longer fixed, and a shutdown sequence, which are the kinds of
   thing this work removes. This is the family of libwebrtc, Chromium and
   str0m. Slow work that an owner starts runs as tasks the owner holds.
3. **The seam is the same for every owner.**
   - It receives a handle on the connection, which sends a command and
     awaits a reply and is already bound to the owner's life, and typed
     inputs that the hub passes in: the authoritative state it needs and the
     events addressed to it.
   - It exposes its operations, which are what a person can do, and its
     slice of what is published, as a projection of its own state.
   - It never reads what is published, never writes another owner's state,
     and takes no callback into the hub besides that handle. A fact it needs
     from another owner is passed in by the hub, which is where the order
     between owners is written.
4. **Work belongs to the instance it serves.** A capture, a watch, a permit
   or a pending request holds its own in-flight work. Retiring the instance
   ends the work, and no completion for a retired instance is delivered. A
   check after an await that the world is still the same is then written
   once, where finished work meets its instance, and not at each site. In
   Rust this is the keyed ownership `JoinMap` documents. On the page it is
   one `AbortSignal` for each owner and each instance.
5. **What is published is derived.** As ADR-0015 decided: the view is output
   only, each owner contributes its slice, and nothing prunes another
   owner's part.
6. **A failure belongs to the caller of the operation.** The owner reports
   it there. It adds no retry, slot or clock of its own to survive it.

Rejected: a task and a mailbox for each owner, for the reason in 2. A trait
or an interface for each owner: one is added where two implementations
exist. Splitting a flat translation such as the transport's `Engine::event`,
or the Core's room, which is one state machine divided by function already.

## The cut the maps suggest

These are the maps' jobs grouped by what each hides. The exact lines are the
implementer's to draw.

| Hub | Stays | Owners |
| --- | --- | --- |
| The page's `ChannelSession` | The connection, the request correlator, the raw snapshots, the order in which owners are updated | Finish ADR-0015: the stage takes screen capture and publication (731 lines) and shared video (823); one screen-viewing owner; the room reader takes what is left of reading (398). Add the App link (274) and archive and restore (371), which the ADR gives to `useChannel` |
| The App's `connection` | The control socket: hello, revocation, the order of closing, routing a request to its owner, writing replies | Captures, which is how a publication gets, keeps and loses its source (878); external input, which is the protocol by which an outside producer becomes a source, and which hands Captures a prepared source (370); page control (156); catalogs and preview (148) |
| Native's `Driver` | Pairs: admission, SDP and ICE, lanes, received media and forwarding | Capture and page control (768), which serve local sources and not a peer |
| Native's `Session` | The signalling session and its reconnection; `apply_event` as a dispatcher | Room hosting (346), screen source operations (555), backup and restore (402), the file catalog (178) |

## How it is moved

One owner at a time, and one kind of change in a commit, in this order:

1. **The oracle.** The hub's existing tests stand for its behaviour and stay
   unchanged through steps 2 and 3. A test that reaches a private field is
   first re-pointed at a public surface, in a commit of its own.
2. **Move.** The owner's state and functions go into its type and the hub
   delegates. Nothing else changes.
3. **Narrow.** The seam of decision 3 replaces whatever the move left: a bag
   of callbacks, a shared map, a read of the view.
4. **Tie the lifetimes.** Work goes to its instances. Each check, slot and
   deadline that existed only because the hub was shared is removed, each
   with the three questions answered.
5. **The tests.** The feature's tests construct the owner alone. The hub's
   tests that covered the same rules, and those that reached private state,
   are removed.

A step that cannot proceed without changing behaviour stops there and is
reported with what it needs.

## Tests

- **The Core.** One world builder that every scenario test uses, in the form
  of quinn-proto's `Pair`, so that a scenario is a few lines. Then
  invariants checked after every step of generated sequences of commands and
  failures: a subscription has a path or a reported failure, forwarding has
  no cycle, a capacity is respected, repair ends. Firezone does this for a
  sans-I/O connection library: "deterministically sample and execute
  thousands of scenarios on every CI run". Hand-written scenarios stay for
  the rules a person must be able to read and for each sequence a failure
  shrank to.
- **Native and the App.** A few tests of the wiring, on a paused clock. No
  simulator: its cost is high and the logic belongs in the Core.
- **The page.** Each owner through its operations and its slice.
- **A test is cheap to write and blind to structure**, in Beck's words
  "cheap to write relative to the cost of the code being tested" and
  unchanged "if the structure of the code changes". A test adds no world of
  its own where the builder can make it.

## Order

The owner has decided that one person may share several things in a room.
That needs a publication's source to be an instance and not a slot, in the
App's captures, in Native's and in the page's stage. So those owners come
first: this is the easy change being made easy.

1. In the App, catalogs first, as the smallest owner with the fewest joints,
   to settle the form in Rust. Then captures and external input.
2. On the page, narrow `VoiceParticipation` to the seam first, to settle the
   form there. Then the stage takes capture and shared video.
3. In Native, capture leaves the `Driver`, then `Session` delegates.
4. The Core's world builder and its invariants, which touch other files and
   can go beside any of these.

## Done, for one owner

- Its state is declared in one type and written only by that type.
- The hub's function has no local that belongs to it.
- It was built from a connection handle and typed inputs, and reads nothing
  that is published.
- No check after an await compares an identity outside the one place where
  finished work meets its instance.
- Its tests construct it without the hub.
- Measured before and after: the hub's lines and its tests' lines went down,
  and production and test lines are counted apart.

## Sources

Parnas, [On the Criteria To Be Used in Decomposing Systems into Modules](https://teaching.csse.uwa.edu.au/units/CITS4401/readings/parnasmodules.htm), 1972.
Ousterhout, A Philosophy of Software Design, and his [exchange with Martin](https://github.com/johnousterhout/aposd-vs-clean-code).
Beck, Tidy First?, and [Test Desiderata](https://testdesiderata.com/).
Fowler, [preparatory refactoring](https://martinfowler.com/articles/preparatory-refactoring-example.html) and [Branch by Abstraction](https://martinfowler.com/bliki/BranchByAbstraction.html).
Feathers, Working Effectively with Legacy Code.
Smith, [Notes on structured concurrency](https://vorpus.org/blog/notes-on-structured-concurrency-or-go-statement-considered-harmful/).
Carmack, [on inlined code](http://number-none.com/blow/john_carmack_on_inlined_code.html).
Metz, [The Wrong Abstraction](https://sandimetz.com/blog/2016/1/20/the-wrong-abstraction).
Chromium, [`DocumentService`](https://chromium.googlesource.com/chromium/src/+/HEAD/content/public/browser/document_service.h).
libwebrtc, [`peer_connection_internal.h`](https://webrtc.googlesource.com/src/+/main/pc/peer_connection_internal.h).
Firefox, [JSActors](https://firefox-source-docs.mozilla.org/dom/ipc/jsactors.html).
Phoenix, [Channels](https://phoenix.hexdocs.pm/channels.html).
VS Code, [source organization](https://github.com/microsoft/vscode/wiki/Source-Code-Organization).
str0m, [README](https://github.com/algesten/str0m).
Tokio, [`JoinMap`](https://docs.rs/tokio-util/latest/tokio_util/task/struct.JoinMap.html) and [`select!`](https://docs.rs/tokio/latest/tokio/macro.select.html).
Eizinger, [sans-IO](https://www.firezone.dev/blog/sans-io), 2024.
