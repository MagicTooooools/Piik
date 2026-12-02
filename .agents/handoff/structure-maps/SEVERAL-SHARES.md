# Several shares from one person: the cut

A proposal from the review line, for the owner's decision that one person
may share several things in one room at once: a game window and a film, two
screens. The interface was decided with it: one press starts one share,
adding another is a second explicit act, and each share is a tile with its
own name and its own stop. [`shares.md`](./shares.md) lists every place
that holds a person to one share today, at `73b9b009`.

## What the map shows

Between parties a share already has its own name. A publication, a Watch
activity and a flow each carry an id, and a viewer's tiles are keyed by the
source's id and already show several. The App's capture leases and Native's
mixers are keyed by publication. No encoder slot is shared by the device.

What holds a person to one is about forty single slots, of five kinds:

- **The Core's room.** `publish` refuses a second screen publication of one
  session with `source_already_published`. A new Watch stops that session's
  previous one, whether or not the start names it.
- **The page.** A room has one stage slot: screen, window, camera, Native
  capture and OBS reuse one id, one selection and one action key
  `screen:<room>`. The personal controls take the first owned screen or
  Watch and have one stop.
- **The App.** One external-input permit for a control page and a room.
- **Native.** `check_local_preparation` refuses a second local publication
  in a room.
- **Sound.** A share's system sound is captured the same way for each share,
  so two shares with sound send the same sound twice.

So starting a share means replacing one today. A viewer of the old one is
carried to the new one by the predecessor hint.

## What others do

No product documents one participant holding several separately named
shares. Zoom, Meet and Slack let several people share one thing each, Zoom
packs several windows into one share, and Parsec shows several monitors of
one host. The models that allow it are in SDKs, and each leaves naming to
the application: Twilio requires a track name "unique among the
participant's published tracks", Agora sends a second screen through a
second connection, LiveKit's source is a five-value enum whose helper
"finds the first track that matches". So this goes past the products, and
the lookups that take "the first" are the known way it fails.

The platforms allow it. A page may call `getDisplayMedia` again, with a
fresh gesture and the picker each time and "at most one audio track".
Windows Graphics Capture documents "multiple simultaneous capture sessions"
with a border on each. WHIP carries one stream for each session
([RFC 9725](https://www.rfc-editor.org/rfc/rfc9725.html)), so an external
input is one session for each share. Hardware encoders are counted for the
machine and not for us: a consumer NVIDIA card allows eight sessions shared
with every other program.

## The model

1. **A share is an instance with its own id.** A person holds a set of them
   in a room. Nothing counts them. What bounds them is outside: an encoder
   session that does not open, and the sender's upstream, which the existing
   allocation already divides among flows.
2. **Starting adds. Switching replaces, and names what it replaces.** A
   start carries a new id and creates a share. A switch of source acts on
   one share: the same publication id for a capture, `replaceId` for a
   Watch, and the existing successor hints across kinds. The wire has all of
   these fields today.
3. **A share's life is its own.** Its selection, its preparation, its
   capture, its quality edit and its player belong to that instance and end
   with it. This is the instance the hub review asked for: on the page it is
   what the stage holds, in place of its one slot.
4. **A sound source is published once.** System sound is one source for a
   person, so one of their shares carries it. Sound that belongs to a tab or
   a window is that share's own.
5. **Every lookup of a share is by its id.** "The first owned screen", "the
   screen of this session" and a room-wide key do not survive.

## The cut, in order

Each step leaves one share behaving as today.

| Step | What changes | Where |
| --- | --- | --- |
| 1. The room | A screen publication is unique by its id and no longer by session and kind. Voice keeps one for a session. A Watch stops a previous one only when the start names it. A transfer lands beside the destination's other screens | `prototype/channel-core/src/room.rs` near 884 to 900, 1122 to 1142 and 1266 to 1269, and the successor checks in `host.rs` |
| 2. Native and the App | The driver's refusal of a second local publication in a room goes. The external-input permit is for a publication and not for a page and a room | `prototype/channel-native/src/peer.rs` near 1646, `prototype/channel-server/src/app.rs` near 1864 and 2242 |
| 3. The page's stage | The stage holds share instances. Actions are keyed by the share. The snapshot and recovery loops read each capture's own state | `src/client/channel/stage.ts`, and the capture and Watch parts of `session.ts` |
| 4. The interface | Below | `ChannelShareControl.tsx`, `ChannelPage.tsx` near 563, `presentation.ts` near 188, the connection selector, the locales |

Steps 1 and 2 cannot be reached by a person until 3 and 4 exist, so they can
land first.

## The interface, specified

It reuses what exists. `ChannelShareControl` already acts on one share when
it is given a publication or an activity id, and a tile already has its own
stop. The pattern for "several of mine" also exists: for voice in several
rooms the owner chose one row for each, each with its own controls, and a
"+N" that opens the list where there is no room for rows. Several shares
follow that pattern, with no new control.

**My controls, in the dock and the bar** (`ChannelPage.tsx`, the
`c3-living-actions` group, which holds one share control today):

| What I share in this room | What the group shows |
| --- | --- |
| Nothing | The control as it is today: "Start sharing", filled |
| One thing | The control as it is today for that share: its title, switch, settings and stop. After it, one entry: "Share another" |
| Two or more, where rows fit (the dock) | One row for each share, each the same control bound to its id. After the last row: "Share another" |
| Two or more, where rows do not fit (the bar, the rail, the minimal form, a phone) | One count of the shares, which opens every row as a list, and "Share another" beside it. No share is shown in place as the first: a row then never changes its parent when a sibling starts or stops, and the bar stays one line. This is the primary line's form, taken over the first specification's "first share and +N" |

- "Share another" opens the picker that "Start sharing" opens and starts a
  new share. It never replaces one.
- "Switch source" on a row changes that share and names it as the one it
  replaces. Nothing else on the page changes a share's source.
- "Stop" on a row stops that share. There is no control that stops all.
- A share that is being prepared is a row from the moment it is chosen, with
  the cancel the control has today.
- "Start sharing" is the filled control when nothing is shared, as the
  owner decided. With a share live, "Share another" takes the weight of a
  secondary action.
- A row's settings are that share's: its quality, its sound, its
  commentary, its direct limit.

**Names.** A tile's title is the share's title, else its source's name, else
the word for its kind, as today. When two shares of one person in one room
would show the same title, each takes a number, and the rows stand in the
order of the numbers: both come from one order of the shares' ids, which is
the only order every party has. The
dock's rows, the tiles, the stop's label "Stop sharing {title}", the ended
notice and the connection selector all use that one title.

**Sound, in the picker.**

| The source chosen | What the picker offers |
| --- | --- |
| A window, where the platform can scope sound to its application | "Share this application's sound" |
| A whole screen | "Share what this computer plays", unless another of my shares from this page or its App in this room carries it. Then one line says which share has it, and there is nothing to switch on |
| A browser tab | The tab's sound, as the browser's own picker offers it |
| An external input, a page player | Their own sound, as today |

The picker makes no claim about two scopes that overlap.

**Elsewhere.**

- The people list and the room list keep one mark for a person who shares,
  and the room list's count counts shares as it does now.
- "The first owned screen" goes from `ChannelPage.tsx` and from the stop
  fallback in `session.ts`: every action carries the share's id.
- A share that cannot start for want of an encoder says so on its own row,
  with the reason the control shows today. Nothing counts shares.

**What I check when it is rendered**, by the interface checks: every form
(full, rail, minimal, phone) reaches every row's switch, settings and stop;
a row keeps its place when another starts or stops; rows wrap as whole
rows; Tab follows what is seen; the list opened from "+N" stays inside the
window. With two shares and long titles, at 1680, 1360, 900, 720, 390, 360
and 320 wide, in both themes.

## Left out, and said

Two page players mounted in the App's main window at once: the window has
one mounted view today, and a second Watch from a page is a separate
question. Recording. A setting to turn several shares on or off.

## Who does what

The design and the interface are the review line's, and so is the review of
the rendered result at the widths the interface checks name. The code is
the primary line's. What I need from it before step 1: how the allocation
divides one sender's upstream among its own publications today, and any
place in route planning or helper selection that finds a screen by its
session.
