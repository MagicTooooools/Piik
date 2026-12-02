# The byte window once the forwarding ceiling goes

An assessment from the review line, asked for when the ceiling of twenty on
forwarding settings was found to be an input policy. `MAX_RANGES` is that
ceiling times `READ_WINDOW`, 320, and `CONTROL_QUEUE` is four times it. With
the ceiling gone, what should bound the engine, counted in what, and from
what source? [`byte-bounds.md`](./byte-bounds.md) is the map of what each
bound counts and holds today, at `63cfd6c7`. Nothing here was measured.

## What the engine already is

It is the flow control HTTP/2 and QUIC use, and it has their two levels.

- **A download's window.** A reader keeps sixteen extents on request or
  received and not yet written, 1 MiB, and a slot comes back only when the
  sink has written. That is credit given by the receiver.
  [RFC 9113](https://www.rfc-editor.org/rfc/rfc9113.html), 5.2.1: "Receivers
  advertise how many octets they are prepared to receive on a stream and for
  the entire connection. This is a credit-based scheme."
- **A pair's window.** `MAX_RANGES` is tested twice, and the two tests are
  one window seen from its two ends. Toward one supplier an endpoint keeps
  at most 320 extents in flight, and the rest wait in the order they were
  opened. From one peer an endpoint accepts at most 320 open requests, and
  answers `busy` to the next.
- **Hop by hop.** A relay receives an extent whole and then sends it on, and
  each pair has its own count. The same section: "Flow control is specific
  to a connection. HTTP/2 flow control operates between the endpoints of a
  single hop and not over the entire end-to-end path."
- **Controls are outside it.** The pulls, cancels and errors travel on their
  own lane with their own queue. The same section: "only DATA frames are
  subject to flow control ... This ensures that important control frames are
  not blocked by flow control."

The reason for both levels is the one
[RFC 9000](https://www.rfc-editor.org/rfc/rfc9000.html) section 4 gives:
"Receivers need to limit the amount of data that they are required to
buffer, in order to prevent a fast sender from overwhelming them or a
malicious sender from consuming a large amount of memory. To enable a
receiver to limit memory commitments for a connection, streams are flow
controlled both individually and across a connection as a whole."

## What the ceiling of twenty gave it

A size and nothing else. 320 is twenty full windows, so a relay with twenty
children each on one download never waited toward its supplier. The ceiling
was never a bound on an endpoint's memory: with twenty children and an
upstream the map's envelope is already 20 MiB toward each child and 20 MiB
from the upstream, and no test or path relies on that sum.

So nothing breaks when the ceiling goes. What changes is what the number
means once more than twenty readers stand behind one pair: their extra
extents wait at the outgoing test, and the throughput of that pair is
shared. A download's own ceiling stays 1 MiB for each round trip.

## Three facts the map adds

1. **Between two endpoints that run this code, `busy` at the incoming test
   is not reached while their controls arrive.** The asking side holds
   itself to 320 toward one supplier first and lets the rest wait, and a
   supplier's count for a request ends no later than the asker's. The
   incoming test is for a peer that does not hold itself, which is the
   malicious sender of RFC 9000's sentence. Without it one peer can make a
   supplier hold an unbounded number of reply bodies. It stays.
2. **What reaches a reader as `busy` ends its file.** A file that receives
   `busy` ends, cancels its other reads and reports `file_transfer_busy`,
   and there is no retry in the Core. Given 1 that is the outcome of a
   stalled control lane (a pull that cannot be queued is answered `busy`
   locally) and of a peer that breaks the window. It is not the outcome of
   load.
3. **Nothing bounds an endpoint across its pairs, and nothing did.** Local
   origin reads share one bucket of 320, so what an origin reads at once is
   bounded whatever the number of peers. Replies queued toward N peers and
   partial replies from N suppliers are N times a pair's window.

## Assessment

- **The structure stays as it is.** Two levels, credit from the receiver,
  each hop its own. It is the mature form and it is already built.
- **`MAX_RANGES` keeps its value and stands on its own.** It is the pair's
  window: what one endpoint commits to one pair, 320 extents, 20 MiB. Its
  comment says that and gives RFC 9000's sentence as the reason a pair has a
  window at all. No evidence asks for another value: reaching it takes
  twenty distinct full windows on one pair, and past it work waits.
- **`CONTROL_QUEUE` keeps its relation to it,** four controls for each
  extent a pair can have in flight.
- **Nothing is added for the endpoint as a whole.** The number of pairs is
  the room's and the planner's to bound. If an endpoint's total ever needs a
  budget, the engine is its owner, since it "owns the extents in flight at
  one endpoint", and the form is a third level of the same scheme.

## Not to be added

A window that follows the forwarding setting. A window negotiated between
peers. A retry of `busy`. A budget for the whole endpoint without a case
that needs one.

## What others do, for the record

libtorrent bounds bytes where they are held and lets requests queue: a peer
may queue 2,000 block requests (`max_allowed_in_request_queue`), another
block is read from disk only while a peer's send buffer is under 500 KiB
(`send_buffer_watermark`), and one budget of 100 MiB for bytes waiting to be
written holds for the whole client (`max_queued_disk_bytes`). Chromium opens
at most 100 concurrent streams on an HTTP/2 session until the server says
otherwise, and RFC 9113 recommends that limit "be no smaller than 100".
The engine's pull by the reader gives the same effect as libtorrent's
watermark: an origin reads for a download only what that download's window
has asked for.

## Not established

Peak memory of a real process, which static reading cannot give. Whether a
hostile peer's 320 distinct replies, 20 MiB, is more than a phone's page can
afford: the map gives the envelope and no device figure.
