# Maps of the six largest files

[DESIGN.md](./DESIGN.md) is the proposal these maps support, and
[SEVERAL-SHARES.md](./SEVERAL-SHARES.md) the cut for several shares from one
person, with [shares.md](./shares.md) as its map of the single slots. [tests/](./tests/)
holds ten inventories of what the tests state, by share: `tests-1` and
`tests-2` are the page session's test file, `tests-3` and `tests-4` the other
web tests, `tests-5` to `tests-8` the separate Rust test files of the Core,
the App and Native, `tests-9` and `tests-10` the inline test modules.

Each file here is a map of one source file at `690a874d`: its state and who
writes it, the jobs it does, the lifetimes it holds, the joints between its
jobs, its repeated shapes, and its guards, fallbacks and numbers. They are
facts for a design decision and carry no recommendation. A row is a lead:
check it on the code before acting on it.

| Map | File | Production lines | Jobs | Largest function | Read with it |
| --- | --- | --- | --- | --- | --- |
| `page-session.md` | `src/client/channel/session.ts` | 4,217 | 12 | `applyState`, 196 | One `view` whose contents all twelve jobs supply; 102 early returns, 97 caught errors of which 40 are empty, 76 defaults. Its test file is 20,060 lines. |
| `app.md` | `prototype/channel-server/src/app.rs` | 3,106 | 9 | `connection`, 1,202 | Thirteen pieces of state written by more than one job; 32 deadlines of one five-second constant; eight kinds of work held to one at a time. 2,384 lines of tests inline. |
| `native-session.md` | `prototype/channel-native/src/session.rs` | 3,793 | 8 | `apply_event`, 459 | 78 discarded results, 75 of them a reply that nobody may be waiting for. |
| `native-peer.md` | `prototype/channel-native/src/peer.rs` | 3,754 | 8 | `Driver::track`, 328 | Capture and page control, 768 lines, live in the peer's driver beside received media and forwarding, 793. |
| `native-transport.md` | `prototype/channel-native/src/peer/transport.rs` | 2,686 | 8 | `Engine::event`, 351 | |
| `room.md` | `prototype/channel-core/src/room.rs` | 1,727 | 9 | `reconcile_with_pairs`, 235 | The production part is divided by function already. Its inline test module is 3,995 lines. |

Four more maps, at `d7e141c2`, of the next longest functions. What the
review line proposes for each is in [DESIGN.md](./DESIGN.md#beyond-the-hubs-the-next-longest-functions).

| Map | Function | Lines | Read with it |
| --- | --- | --- | --- |
| `app-window.md` | `run_window` in `prototype/channel-server/src/app_windows.rs` | 566 | A native message loop with no await; its windows, page players and tray are types, and the prompt with its queue of permission requests is not. |
| `conversation.md` | `ChannelConversation` | 664 | Seven jobs and 22 effects in one function. |
| `tooltip.md` | `Tooltip` | 590 | Six jobs over one block of state; its own placement beside the shared one. |
| `room-page.md` | `ChannelRoomPage` | 762 | The page's assembly: markup and derived values, and state that is mostly one switch each. |

[BYTE-WINDOW.md](./BYTE-WINDOW.md) assesses what bounds byte delivery once
the forwarding ceiling goes, with [`byte-bounds.md`](./byte-bounds.md) as
its map of what each bound counts and holds, at `63cfd6c7`.

[SITE-RECOVERY.md](./SITE-RECOVERY.md) is a design for the loss of the site
with every witness, with [`site-loss.md`](./site-loss.md) as its map of what
the code does in each kind of loss, at `63cfd6c7`.

[CODEC-OPERATION.md](./CODEC-OPERATION.md) is a design for moving a running
share to another format and for the numbers that bound a picture's size,
with [`codec-path.md`](./codec-path.md) as its map, at `90f9a7dc`.

## What the six have in common

Five of them are one object or one loop for each connection that holds the
state of every feature using that connection. `ChannelSession` is the case
[ADR-0015](../../../docs/adr/0015-browser-session-lifetime-owners.md) decided
on 2026-11-24, and its three findings read the same in the maps of the App's
`connection`, Native's `Session` and Native's `Driver`:

- lifetimes share fields, each with several writers;
- currency after an await is proved again at each site, with another
  predicate each time;
- what is published is read back as an input.

What follows from that shape is what the audits have been listing item by
item. A feature added inside a loop that every other feature shares can only
be made safe by a slot that admits one at a time, a deadline on each send so
the loop stays live, and a check after each await that the world is still
the one it started in. And a test of one feature has to build the whole
object, so the tests of a hub are several times its size.

The page's decision is partly carried out: voice, the room reader, the
stage and Browser hosting are owners, while shared video (823 lines), screen
capture and publication (731), archive and restore (371) and the App link
(274) are still in the session. The three Rust hubs have no such decision
written.
