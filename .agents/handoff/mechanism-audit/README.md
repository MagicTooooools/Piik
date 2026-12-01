# Mechanism audit, first batch

The audit that read every function asked whether a line was dead, repeated
or an unneeded defence. It could not see a mechanism heavier than its job,
because each line of such a mechanism supports the mechanism. This audit asks
that question of twelve core mechanisms, at `e758724a`.

## Method

For each mechanism a reader stated the job as what a person gets, described
the simplest form that does it, and listed what the built form adds. An added
part is **needed** when a real party needs it, nothing else on the path
serves the need, and a person meets the consequence without it. It is
**plan** when a record names it. Otherwise it is a **defence**, a case nobody
has **observed**, or work done **twice**.

Every group with removals was then attacked by a second reader, who checked
each claim on the code and gave each part one verdict: holds, holds with an
amendment, or refuted with the trace. Dossiers are `M1.md` to `M6.md`, and
attacks are `A1.md`, `A2.md`, `A4.md`, `A5.md` and `A6.md`. The encoder
group, `M3.md`, was not attacked: read its parts as proposals. `M5.md` and
`A5.md`, on the room writer and history, were kept back at first because
they touch room access. Nothing required that, and it kept one finding from
the one who can fix it: `A5.md`, M5-02.3, on the spacing of password
retries.

## Result

| Mechanism | Readers' verdict | After the attack |
| --- | --- | --- |
| Connection pool and leases, Core | over-built, about a third | 80 lines go now; 280 depend on one Native change |
| Standby discovery and warm-up | over-built, about an eighth | conditional on the same change; warm-up is a product choice |
| Route planning and budgets | about 7% | the larger search pass is needed; the smaller parts go |
| Repair and proved handoff | about 7% | the reduction operation can go, with five amendments |
| Native encoder reuse, per-flow bandwidth, Browser pool | as needed | not attacked |
| File transfer | about 6% | mostly holds, with amendments |
| Watch byte delivery | a second copy of the file engine | holds, with eight amendments and about half the saving |
| Room writer and admission | as needed | one proposed removal refuted |
| Conversation and history | one layer too many | the packet signature can go |
| Site and session life | as needed | small parts hold |
| Synchronized viewing | successor handoff over-built | about half the saving, two traced failures to keep |

By the readers' count about 2,500 of 24,000 judged lines could go. After the
attack about 1,600 can go as described, and 280 more once Native waits for a
preparation permit.

## Rulings

### Needed, and why

- **The Core's limit of two pending UDP preparations per endpoint.** Native's
  own semaphore does not wait: without a permit it drops preparation for that
  pair and never restarts it, so the pair goes on with ordinary ICE, and
  between difficult NATs it fails and stays on a relay. The Core's limit
  queues the third pair and keeps that from happening. The ranking,
  reclaiming, protected prefixes and the second crossing search are reachable
  only through this limit and the degree limit. The root is Native's
  semaphore: when a preparation waits for a permit inside its own window, the
  Core's limit and what serves only it can go. That change is the reviewer's,
  in the NAT work, and needs a run between difficult NATs.
- **The shared-relay pass of `extend_confirmed`.** In a room of four where one
  receiver can pair only with the source, placement in request order gives
  the source's slots to receivers that had alternatives and leaves that one
  without a picture. The pass serves all three. It does not close the class:
  the same receiver arriving last is still shut out, because incumbents are
  not moved. That is an open defect in route planning, recorded here.
- **The cap of 64 unanswered replies.** It is the only flow control on room
  commands. Without it requests overflow the writer's event queue and the
  writer's socket closes.
- **The refusal of unknown fields in a store.** It is the standard's rule for
  an older build opening a newer store.

### Go now, inside the program

- The degree limit of 64 and what exists only for it (`A1.md`).
- The interior-first pass and `bound_screen_preparation` (`A2.md`).
- The capacity-reduction operation, with the five amendments of `A2.md`. A
  viewer moved by a lowered limit sees a short gap where the move is seamless
  today, a viewer with no other path starts looking at once where it holds
  twenty seconds today, and other placements on that publication no longer
  wait behind the reduction.
- The site's pruning of room facts the writer prunes, the identity switch
  inside one session object, `peer_transport_withdrawn` (`A6.md`).
- In the room writer and history: the reader's second scope check, the site's
  second read check on relayed conversation with its floor, the field list of
  `pause` (keeping `known_sessions` cleared for the creation policy), the
  edit rule written twice.
- The smaller delivery parts that hold in `A4.md`.

### On the wire: before the first public contract or not at all

- **The signature on each conversation packet.** Every verifier takes the
  key from the site, the room records none, and nothing stores or checks a
  signature later. Authorship rests on the site's authentication of a
  session, with the signature or without it. It can go, with the Join's wait
  for the runtime kept and the records that mention it corrected.
- **Two fields of the room summary** read with defaults for rooms saved
  before they existed become required.
- **Byte delivery.** One engine with two thin readers does both jobs. The
  merge is design work: the range cache must not serve a live playlist,
  demand is per request, a failure belongs to one read, replies can be short
  or empty, the source's identity is part of the delivery's, and a waiting
  read needs an end. It also changes two outcomes for the better: a route
  repair pauses playback where a read fails for good today, and viewers
  through one relay share one upstream copy. The smallest change that fixes
  the wire's form before the freeze is one request and one reply shape for
  both kinds (an offset and a length, an optional media type and total size,
  an end mark, one set of errors), with the engines merged afterwards.
- **The successor handoff** stays as it is: the saving is small and two
  traced failures depend on its present form.

### The owner's product choices

- Warm-up, building pairs before anyone asks. The canon allows it, and one
  cold-against-warm comparison measured it. If it goes, keeping a proved pair
  for the next activity needs its own rule, since that rides on standby today.
- The Browser encoding pool against its own record's test: processor time was
  no lower, and the delivery gain is one run. The matched comparison is open
  in the ledger.
