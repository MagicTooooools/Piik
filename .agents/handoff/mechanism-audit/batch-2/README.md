# Mechanism audit, second batch

The first batch asked of twelve core mechanisms whether they were heavier
than their job. This batch asks the same of the rest of the product, and adds
a second question for every fixed number, queue, one-at-a-time rule and
timer: what forces it. Tree read: `32b69333`.

## What is here

| Directory | What it is |
| --- | --- |
| `readers/D.md`, `E.md`, `G.md` | Three areas read under both questions, with a proposed removal for each part judged unneeded. |
| `second/A.md` to `J.md` | A second, independent read of nine areas under the same two questions. It lists more numbers and proposes no removals. |
| `freeze.md` | Every check a receiving or reading side applies to what another build sends or stored, at `b2bd11b6`, with what forces each. After the first public release a reader's bound keeps its contract, so this is the list to settle before it. |

| Area | Mechanisms |
| --- | --- |
| A | Room hosting, storage, wire readers, attachments |
| B | Conversation features and the workspace |
| D | App launcher, Native windows, invitations and local HTTPS |
| E | UDP preparation, port prediction, NAT64, gateway mappings, TURN, site transit |
| F | Screen transport |
| G | Layered video, source selection, OBS input, voice, suppression |
| H | Remote control |
| I | Watch sources and players |
| J | The SDK, diagnostics, Windows and Linux capture |

Every row is a lead. A row that says "nothing found" asks the part's owner
for the reason, and a proposed removal is a proposal: none of these was
attacked by a second reader as the first batch was. The restriction ledger's
114 families were left out and are cited by id where they bear on a part.

## Three reads of the same three areas

Areas D, E and G were read three times without any read seeing another: by
the readers here, by the second read here, and on the maintainer's line
(`codex-independent-audit.md` there, against `52c7d22e`). The comparison
shows what each kind of read finds.

The nine findings of the third read, each checked on the code and each
true, against the other two:

| Finding | `readers/` | `second/` |
| --- | --- | --- |
| A1: an IPv6 address is dropped before the local HTTPS entry binds | not found | not found |
| A2: an unchanged invitation discards the rest of a launcher read | not found | the comparison is listed as repeated work, its consequence is not |
| A3: a log line over 64 KiB ends a working tunnel | found | found |
| N1: one address of each family is kept from a DNS answer | not found | found |
| N2: 128 TURN peer addresses ever asked for, never retired | the pending units only | found |
| N3: the NAT64 answer and prefix budgets can drop a translator | numbers listed as harmless | found |
| M1: a second waiter for the end of one OBS input | the delete path judged needed | not found |
| M2: a one-frame preview asks for a maximum of 15 fps | number listed, consequence not | number listed, consequence not |
| M3: 200 ms of new speech pass after the talk key is released | number listed, consequence not | number listed, consequence not |

In the other direction, for the same three areas:

- `readers/` proposes more than twenty removals and lists about fifty numbers with
  no reason found. The third read names one part that does work twice (M1) and leaves
  the numbers to the ledger.
- `second/` lists about seventy numbers with no reason found. Six of its claims that no
  other read made were checked on the code and held, among them: discovery
  keeps the first two STUN authorities that resolve, the launcher reads its
  whole state again every five seconds, the fourth argument of the voice
  `join` is passed by tests only, and a local room outlives its tunnel's
  exit since `60240463`, so R065.3 in the ledger describes an earlier tree.
- Neither read here asks its question of a recorded feature that a person
  may not need. Those are the owner's: NAT64 (`readers/E.md`), the share
  commentary microphone and its Native mixer (`readers/G.md`), the saved-file
  receipt and "show in folder" (`readers/D.md`).

What this says about the instrument. A read that asks "where does a person
meet a wrong outcome" finds faults in paths and data flow, and found three
that the two-question reads walked past. A read that asks "what forces
this" finds numbers and second copies, and found several dozen that the fault
read did not list. One does not replace the other. The request for the third
read was two sentences long and the other two had a page of instruction, so
the difference in what was listed may come from the request and not from
the reader.
