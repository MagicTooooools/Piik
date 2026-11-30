# Necessity audit, first batch

A reading of the whole repository for restrictions the project gave itself and
for defences without a purpose, done on 2026-12-01 at `9c34f466`. This directory
is on a side branch for reading. It is not a product document.

## Method

1. The business base logic was written first, from `docs/canon.md`, the README
   and the code's main flows: [essence](./essence.md). Standards, decision
   records and research documents were not sources. They were among the things
   read.
2. Every production file was read in 64 chunks. For every function, every guard
   and every piece of state the reader asked why it is there, what it is for and
   whether it needs to exist, and classed its lines.
3. What counts as evidence: facts verified in the code, primary sources
   (specifications, platform and library documentation), what mature projects
   do, recognised practice. That code exists, that a document says so or that a
   test pins it is a claim to check.
4. Restrictions were grouped into families, one rule wherever it appears. Each
   family got a dossier: where it is stated and enforced, when it arrived and
   with what reason, what it stops, what the outside says with the source
   quoted, the strongest case for keeping it as a traced failure, and what
   replaces it. A second reader judged it. For the first forty a third reader
   attacked the judge's action and looked for a traced failure it does not cover.

## Numbers

147026 production lines were read. By class: core 43.6%, boundary
9.3%, support 41.5%, defence without a purpose 1.2%,
self-imposed restriction 0.7%, redundant 1.7%, dead
1.7%, undecided 0.3%. An adversarial sample of thirty ranges for each
of the four removable classes confirmed 72%, 33%, 76% and 57% of the claimed
lines. A second, independent reading of 38 systematic windows found the same
order: 5.7% of lines, 2.3% without three features of taste.

So the finding is not volume. It is that a restriction is a constant or a
condition, small in lines and large in what it takes from a person, and that
removing one usually puts a general mechanism in its place.

114 families were judged: 103 to generalise, 4 to remove, 6 to keep, 1 to
measure first. Of the forty that were attacked, 17 held as proposed and 23 were
amended: in those read so far the restriction is still not required, and the
attack names what the change must carry so that nothing breaks. A verdict that
was not attacked is a claim.

## This batch

Each dossier ends with its Verdict and, where there is one, its Attack. Read the
Attack before the action.

| Family | Rule | Verdict | Attack | First taken by |
| --- | --- | --- | --- | --- |
| [R006](./R006.md) | File transfer is stop-and-wait, one 64 KiB range in flight | generalize | held | Core |
| [R016](./R016.md) | Enhanced noise suppression refused unless the context happens to be 48 kHz | generalize | held | page (Claude) |
| [R038](./R038.md) | Watch reads fail busy at a concurrency bound instead of waiting | generalize | held | Server and page |
| [R012](./R012.md) | Low-latency and unknown-tag HLS playlists are refused whole | generalize | held | Server (the App's reader) |
| [R030](./R030.md) | Embedded video sharing needs moveBefore, refusing Safari and iOS | generalize | held | page (Claude) |
| [R018](./R018.md) | Watch start refused when a CORS fetch probe cannot read the address | generalize | held | page (Claude) |
| [R020](./R020.md) | Predicted NAT candidates get one five-second window per pair | generalize | held | Native |
| [R011](./R011.md) | Browser screen sending waits for a loopback H.264 probe | generalize | held | page, with the codec operation (Claude) |
| [R003](./R003.md) | A stream's codec is bound for the life of its output | generalize | held | page and Native, with the codec operation |
| [R009](./R009.md) | Encoder execution is fixed for one capture and locked in the interface | generalize | held | page and Native, with the codec operation |
| [R040](./R040.md) | Software encoding is offered narrowly by platform and trigger | generalize | held | Native and page, with the codec operation |
| [R001](./R001.md) | Video codecs are a closed list of H264 and VP8 | generalize | amended | page and Native, with the codec operation |
| | *Amendment:* Offer only the floor, what a probe or a person chose, and the repair codecs: the answerer's order decides what a sender encodes, so listing every capability lets a viewer choose the sharer's encoder. Send the App a codec only when it supports it. | | | |
| [R004](./R004.md) | A direct path is tried once and a failed pair never retried | generalize | amended | Core |
| | *Amendment:* An explicit Failed on the shortcut leg must record a paced refusal too, or it re-arms at once; the record needs a release time. | | | |
| [R005](./R005.md) | Topology never improves once a working route exists | generalize | amended | Core |
| | *Amendment:* Keep the shortcut's refusal out of the general failed-parent set, which placement and repair also read and which has a longer life. | | | |
| [R007](./R007.md) | H.264 Level 5.2 budget caps every capture, whatever the codec | generalize | amended | page and Native |
| | *Amendment:* Native H.264 must first clamp its configured size and rate into the level where the encoder is configured, because a source can grow after the first-frame proof. With that clamp the page's table can go. | | | |
| [R008](./R008.md) | Site-wide connection attempts capped at four, two per endpoint, standby serial | generalize | amended | Core and Native |
| | *Amendment:* The per-endpoint bound moves to its owner in the same change: Native queues random preparations behind its two permits within the preparation deadline, or the site grants preparation on no more pending pairs than the endpoint can run. | | | |
| [R013](./R013.md) | File retention and backups capped at 256 files, 256 MiB | generalize | amended | page, Core and Native |
| | *Amendment:* Evicting on the cache's own quota error is not enough alone: three writers share one origin's quota, so the cache keeps under a share of the estimated quota. | | | |
| [R023](./R023.md) | A twenty-second site outage drops local capture and voice | generalize | amended | page (Claude) and Native |
| | *Amendment:* A refused Join while an old session id is kept needs an end: with the timer gone the page would keep the old id for good when the site is full. | | | |
| [R029](./R029.md) | Site capacity fixed at 128 sessions, 32 active rooms, 64 rooms | generalize | amended | Core and Server |
| | *Amendment:* The bound inside the writer's projection is a wire representation (endpoint indices are one byte) and a writer runs where the site's settings are not available: it stays with the wire, and the operator's capacity applies at admission. | | | |

The other families follow as each is read again.
