# Hubs and owners: a design for the connection hubs

From the review line. It extends
[ADR-0015](../../../docs/adr/0015-browser-session-lifetime-owners.md) from
the page's session to the App's and Native's. The six decisions below are in
the form both lines agreed; the two sections after "Order" are the review
line's reading of the next maps and are proposals. The maps beside this file
are the evidence.

## The problem, in facts

Five of the six largest files are one object or one loop for each connection
that holds the state of every feature using it (the table in the
[index](./README.md)). ADR-0015 named what follows from that shape on the
page, and the maps show the same three things in the App's `connection`
(one function of 1,196 lines at `d7e141c2`, thirteen pieces of state written
by more than one job), Native's `Session` and Native's `Driver`:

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
write it. The code moved and the coupling stayed.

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
structure and behaviour in one commit.

The limits come from the same people. Carmack inlines long functions because
"the real enemy addressed by inlining is unexpected dependency and mutation
of state", which is the enemy here too, and he breaks at "heavyweight
objects". Metz: "duplication is far cheaper than the wrong abstraction."
Beck tidies only when it makes the next change cheaper.

## The decisions, as agreed

1. **An owner for each feature lifetime, and the instance is the actual
   resource's lifetime.** An owner hides a decision that can change and
   holds a lifetime that begins and ends with a resource: a capture, a
   request on one socket, a preview's worker. Discovery shared across
   connections, a request that belongs to one socket and a preview that
   belongs to its worker are three lifetimes and so three owners, however
   close their code sits. A job with no lifetime of its own stays where its
   information is. The cut follows what each part hides, never the order in
   which a message is handled.
2. **An owner is a plain object in the hub's own task or thread.** It is not
   a task of its own. The features of one connection share that connection's
   order, and a task for each would add a queue with a capacity, an order
   that is no longer fixed, and a shutdown sequence, which are the kinds of
   thing this work removes. Slow work that an owner starts runs as tasks the
   owner holds.
3. **An ownership rule, not one seam.** No single handle or interface is
   prescribed for every owner. What holds for each: its inputs are typed
   values, its dependencies are few and named, and what it publishes is a
   projection that is output only. It writes no other owner's state. A fact
   it needs from another owner is passed in by the hub, which is where the
   order between owners is written.
4. **Three checks that are not one.** Whether finished work still belongs to
   this instance is settled by who holds the work: retiring the instance
   ends it, and no completion for a retired instance is delivered. A fact
   that changes while one instance lives is read where it is used. And an
   instance has retired when its resource is released, not when it was told
   to stop.
5. **What is published is derived.** As ADR-0015 decided: the view is output
   only, each owner contributes its slice, and nothing prunes another
   owner's part.
6. **A failure belongs to the caller of the operation, or to the owner of
   the resource.** A microphone that fails after the join is not an
   operation's failure: its owner reports it. Neither adds a retry, a slot
   or a clock of its own to survive it.

Rejected: a task and a mailbox for each owner, for the reason in 2. A trait
or an interface for each owner: one is added where two implementations
exist. Splitting a flat translation such as the transport's `Engine::event`,
or the Core's room, which is one state machine divided by function already.

## The cut the maps suggest

These are the maps' jobs grouped by what each hides. The exact lines are the
implementer's to draw.

| Hub | Stays | Owners |
| --- | --- | --- |
| The page's `ChannelSession` | The connection, the request correlator, the raw snapshots, the order in which owners are updated | Finish ADR-0015: the stage takes screen capture and publication (731 lines) and shared video (823), each share an instance; one screen-viewing owner; the room reader takes what is left of reading (398). Add the App link (274) and archive and restore (371), which the ADR gives to `useChannel` |
| The App's `connection` | The control socket: hello, revocation, the order of closing, routing a request to its owner, writing replies | Captures, which is how a publication gets, keeps and loses its source (878); external input, which is the protocol by which an outside producer becomes a source, and which hands Captures a prepared source (370); page control (156); and, as three owners by decision 1, discovery, a catalog request and a preview (148 together) |
| Native's `Driver` | Pairs: admission, SDP and ICE, lanes, received media and forwarding | Capture and page control (768), which serve local sources and not a peer |
| Native's `Session` | The signalling session and its reconnection; `apply_event` as a dispatcher | Room hosting (346), screen source operations (555), backup and restore (402), the file catalog (178) |

## How it is moved

One owner at a time, and each cut keeps behaviour. No sequence of commits
is fixed in advance and no line count is the measure. The wiring checks of a
hub stay. A step that cannot proceed without changing behaviour stops there
and is reported with what it needs.

## Tests

A cut owner's tests reach it through its operations and its projection. As
a hub's test file is touched by a cut, each touched case stays only if it
protects behaviour that no other case protects or is a readable contract; a
case that reaches private state is not carried over. No general world
builder and no generated sequences are added. One measurement stays open
beside this: about three quarters of the tests' lines build the scene, and
when an owner is cut its tests are counted before and after.

## Order

1. The page's stage, which is in progress with several shares from one
   person: a share's source is an instance and not a slot.
2. The App's `connection`: captures and external input first, since several
   shares made a publication's source an instance there too.
3. Native: capture leaves the `Driver`, then `Session` delegates.

## Done, for one owner

- Its state is declared in one type and written only by that type.
- The hub's function has no local that belongs to it.
- Its inputs are typed values, and it reads nothing that is published.
- No check after an await compares an identity outside the one place where
  finished work meets its instance.
- Its tests construct it without the hub.
- The picture of who writes which state is drawn again after the cut: the
  owner's columns have one writer.

## Beyond the hubs: the next longest functions

Proposals of the review line, from four more maps at `d7e141c2`
(`app-window.md`, `room-page.md`, `conversation.md`, `tooltip.md`) and, for
the page's components, a count of which effects and handlers read and write
which state.

| Function | Lines | What the map shows | Proposed |
| --- | --- | --- | --- |
| `run_window`, the App's windows | 566 | A native message loop with no await. Its windows, page players, tray and navigation policy are types already. One owner is missing: the one prompt that reveal confirmations and media permissions share, the queue of waiting permission requests and the permission profile are locals of the loop, written from its load, close, decision and stop arms, with two flags that carry a fact across one dispatch | One owner to cut: prompts and permission requests. The loop stays a dispatcher |
| `ChannelConversation` | 664 | Seven jobs and 22 effects in one function. Its state falls into three blocks that meet in two or three places: the reading position with unread and jump, the composer with files, submission and editing, and the rows. Five effects reset state when the conversation changes | Joins the plan, below |
| `Tooltip` | 590 | One block: no piece of its state separates the rest. About 180 lines place the panel and its caret, while `useAnchoredPopover` (151 lines) places every other popover | No split. One placement owner for both; each job weighed against what the supported browsers do |
| `ChannelRoomPage` | 762 | Twenty pieces of state, nearly each written by one to three functions of a few lines. 306 lines are markup and 208 derive values, 61 of 104 from inputs alone | Not a hub: it assembles the page. No cut |
| `accept_host`, the Core | 562 | One validation in sequence | Stays |
| `ChannelRoomPreview` | 622 | The fixture for rendered review | Stays |

**The conversation.** React's own rule is the direction: "If there is no
external system involved (for example, if you want to update a component's
state when some props or state change), you shouldn't need an Effect", and
for state that resets with a prop, "Split your component in two and pass a
`key` attribute from the outer component to the inner one." So: a log and a
composer, each a component that lives for one conversation and is keyed by
it, with what must outlive a visit (the drafts, the failed sends) held above
them. The effects that reset state on a change of conversation then have
nothing to do. What crosses between the two is small and is named: reply to
a row, edit a row, and follow the latest after a send.

**The tooltip and the browsers.** The page is written for current browsers
with one check at the door and no second path for an older one. The code
already stands there: it calls `AbortSignal.any()` in 31 places with no
fallback (Chrome 116, Firefox 124, Safari 17.4), while the popover polyfill
serves browsers without `popover` (before Chrome 114, Firefox 125, Safari
17), so the one browser the polyfill makes whole is Firefox 124. Proposed:
what the page needs is tested once before it loads, a browser that fails
meets the startup failure screen, and the polyfill and the fallback without
`requestVideoFrameCallback` go. For the tooltip that leaves one question:
two implementations of placing a popover beside its anchor inside the
surface are one function with the tooltip's caret and its neighbours as
inputs, or the reason they are two is written. CSS anchor positioning,
which places beside an anchor, flips on overflow and hides with a clipped
anchor, would replace both whole when every current engine has it; by the
accounts read that is Safari from 26 and Firefox from 147.

## What the seams keep for extension

The canon: "A small core, open to extension. The core does a few things and
does them well. The rest is added through an API, bots and plugins, which
use the same actions and the same authority as a person." The cuts above
are judged by that sentence too, and nothing is built for it now.

**What exists.** The surface an outside program stands on is the room's
wire: the commands a session sends and the events it receives. It has two
clients today, the page's session and the Node text participant that the
example bot runs on. An external input is a second surface, a standard one:
WHIP.

**What mature projects share.** Their own features go through the surface
an outsider would use. VS Code: "many core features of VS Code are built as
extensions and use the same Extension API." Kubernetes: "Built-in
controllers manage state by interacting with the cluster API server", and
"You can run your own controller as a set of Pods, or externally to
Kubernetes." The Language Server Protocol is a protocol and no plugin
framework. Where a framework was built on top of the protocol, it is the
part being taken out again. A Neovim issue of 2024-03-20 on its remote
plugins: "too complex, and 99% of the complexity provides very little
benefit", and "Eliminate the 'host' / 'client' distinction. The client is
the host (it can handle requests from Nvim)." Where plugins run inside the
program they inherit all of it. Obsidian: "plugins will inherit Obsidian's
access levels."

**What follows for the cuts.**

1. An owner cut from the page's hub states its operations in the wire's
   commands and adds no private door beside them.
2. What stays in the page's hub (the connection, the welcome, matching a
   reply to its command, the snapshots) is a client of the wire with no
   interface in it. The text participant, 430 lines, holds its own socket,
   welcome and pending map today. Once the hub is cut there are two consumers
   for one module, which is this design's condition for adding one. Proposed:
   the participant runs on the page's session core.
3. Between owners, typed values, as decision 3 says.
4. Nothing is published. Fowler: "the distinction between published and
   public is actually more important than that between public and private."
   Private 3.0 carries no compatibility, so a seam stays free to change
   until an outside client depends on it.

**Not built.** A loader, a registry, a manifest, a sandbox, a permission
interface, a plugin that runs inside the page or the App. An outside
participant that speaks the wire is isolated by being a separate process.

**Recorded and not decided now.** The chat platforms read each give a bot
something a person does not have: Matrix its application services with
namespaces, Slack its bot tokens with scopes, Discord its rate limits and
privileged intents, XMPP its trusted components. In a room whose authority
is its writer's, a bot that needs more than a person's actions would be
given it by a person, with a scope. Nothing asks for that today.

## Sources

Parnas, [On the Criteria To Be Used in Decomposing Systems into Modules](https://teaching.csse.uwa.edu.au/units/CITS4401/readings/parnasmodules.htm), 1972.
Ousterhout, A Philosophy of Software Design, and his [exchange with Martin](https://github.com/johnousterhout/aposd-vs-clean-code).
Beck, Tidy First?, and [Test Desiderata](https://testdesiderata.com/).
Fowler, [preparatory refactoring](https://martinfowler.com/articles/preparatory-refactoring-example.html), [Branch by Abstraction](https://martinfowler.com/bliki/BranchByAbstraction.html) and [PublishedInterface](https://martinfowler.com/bliki/PublishedInterface.html), 2003-12-26.
Smith, [Notes on structured concurrency](https://vorpus.org/blog/notes-on-structured-concurrency-or-go-statement-considered-harmful/).
Carmack, [on inlined code](http://number-none.com/blow/john_carmack_on_inlined_code.html).
Metz, [The Wrong Abstraction](https://sandimetz.com/blog/2016/1/20/the-wrong-abstraction).
Chromium, [`DocumentService`](https://chromium.googlesource.com/chromium/src/+/HEAD/content/public/browser/document_service.h).
libwebrtc, [`peer_connection_internal.h`](https://webrtc.googlesource.com/src/+/main/pc/peer_connection_internal.h).
Firefox, [JSActors](https://firefox-source-docs.mozilla.org/dom/ipc/jsactors.html).
Phoenix, [Channels](https://phoenix.hexdocs.pm/channels.html).
VS Code, [source organization](https://github.com/microsoft/vscode/wiki/Source-Code-Organization) and the [Extension API](https://code.visualstudio.com/api).
str0m, [README](https://github.com/algesten/str0m).
Tokio, [`JoinMap`](https://docs.rs/tokio-util/latest/tokio_util/task/struct.JoinMap.html) and [`select!`](https://docs.rs/tokio/latest/tokio/macro.select.html).
Eizinger, [sans-IO](https://www.firezone.dev/blog/sans-io), 2024.
React, [You Might Not Need an Effect](https://react.dev/learn/you-might-not-need-an-effect).
Kubernetes, [Controllers](https://kubernetes.io/docs/concepts/architecture/controller/).
Neovim, [issue 27949](https://github.com/neovim/neovim/issues/27949), 2024-03-20.
Obsidian, [Plugin security](https://obsidian.md/help/plugin-security).
MDN, [Popover API](https://developer.mozilla.org/en-US/docs/Web/API/Popover_API) and [CSS anchor positioning](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_anchor_positioning).
Vite, [Building for Production](https://vite.dev/guide/build).
