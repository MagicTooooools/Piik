# The codec operation, and the size of a picture

A design from the review line for two things the primary line left with it:
moving a running share to another format, and the numbers that bound a
picture's size, 8192 among them. [`codec-path.md`](./codec-path.md) is the
map of what the code does today, at `90f9a7dc`. Nothing here was measured.

## Decided before this note

By the owner. The rule that a codec is fixed while sharing was a fence and
is retired. Auto starts on a format everyone takes and upgrades by itself,
and an upgrade stays only while the sender still delivers its source's
cadence: one rule, judged by process and result, with no rule for a vendor.
A capability is found by trying it and never by a version.

By the primary line's experiments. Chrome moved one sender between H.264
and AV1 and back with no new offer by setting the encoding's codec, the
same picture presenting, the longest gap 292 ms on one machine. The pool copies encoded
frames without parsing them, and a member whose codec changes leaves it.

## What the map shows

- **The offer is the lock.** `setCodecPreferences` receives the chosen
  family alone, with VP8 beside H.264 only where Auto chose H.264. A pair
  that negotiated one family has nowhere to move, whatever the control
  allows.
- **Nothing sets an encoding's codec.** `setParameters` writes rates,
  scale, activity and the keyframe option.
- **The control is disabled while sharing,** with the copy "Fixed while
  sharing. Stop sharing to change it." Size and rate beside it are live.
- **Auto's proof is one frame.** A temporary pair inside four seconds, and
  one encoded H.264 frame chooses H.264 for the share's life. The research
  record has an AMD encoder delivering 12.5 of 30 frames a second, and one
  frame is all this proof asks.
- **The measure a rule needs exists and drives nothing.** The page's
  statistics hold the source's frames and the sender's encoded frames for
  every sender. The pool already compares a new producer's size and rounded
  cadence with the incumbent's before members move to it, and the viewer's
  candidate probe compares two routes over overlapping windows.
- **Native fixes the family for a share,** and its outputs already take the
  packetizer from each access unit's own representation.

## The operation

1. **A pair negotiates what its sender can send.** The offer lists every
   family the product sends and the sender can encode, today H.264 in
   packetization mode 1 and VP8. The mode chooses which one is in use and
   no longer which ones exist.
2. **One operation moves a flow.** On the transport, in each sender's
   queue: set the encoding's codec to one the sender's own parameters list.
   It answers with what became of each sender: moved, not negotiated by
   this pair, or refused by the user agent. In the last two the sender goes
   on as it was. A user agent that cannot change in place is found by its
   refusal.
3. **The control is live.** VP8, Auto and H264 act on the running share
   like size and rate do, and show the format in use. The lock and its copy
   go.
4. **The pool follows what is sent.** A member leaves its producer before
   the move and is grouped again by the codec its own output reports. The
   family list in the pool's admission is the product's one list, read
   from one place.
5. **Native takes the same operation second.** A change of family is a
   replacement of the encoding worker, as a change of quality is, on the
   platforms that have two families. Its outputs and its ingress already
   follow a representation's codec.

## Auto, as the second step

After the manual move is proved on real senders, as the ledger says.

- **Start on the floor.** The share begins at once on the format that
  needs no proof on this sender. The pre-share pair and its four seconds
  go.
- **One trial upward.** With the floor flowing, the sender moves to its
  next format once.
- **One rule keeps it.** The upgrade stays while it delivers no less of
  the source's cadence than the floor did, measured on the same sender over
  a stable window of the statistics that exist. Otherwise the sender
  returns to the floor and tries again only on new evidence: another
  source, another size, a new share.
- **Nothing names a vendor or a family.** The AMD encoder at 12.5 frames
  and a weak processor on a costlier format are the same case. A later
  format joins the list and is judged the same way.

The comparison is relative, floor against upgrade on one sender, so a
network that limits both does not condemn either.

## The size of a picture

| Number | Where | Verdict |
| --- | --- | --- |
| 8192 for one coded axis | Native's H.264 fit and its decoder's check | It goes. The level the code already names gives the axis: `floor(sqrt(8 * MaxFS)) * 16`, 8688 for Level 5.2's 36,864 macroblocks, beside the frame and the throughput the code takes from the same row. libwebrtc derives it so: "Max width/height in macroblocks = Sqrt(MaxFS * 8) = 543" |
| 4 to 8192 for one axis, and 67,108,864 pixels | The page's request | They go. They state no capability of any codec and stop nothing: a capture's request is a maximum that the source's own size already caps, and Native fits a request to its level. Positive and even stay, which the picture's layout needs |
| 1 to 240 frames a second | The page's request | Stays, with the reason its history gives, a finite scheduling budget |
| 100,000 to 240,000,000 bits a second | The page's request | Not judged here. No source is given for either end |
| The standard's paragraph on discovery | `docs/standards/media-quality.md` | It describes limits reported by the App and intersected by the controls. The code does neither. With the two bounds above gone there is nothing to intersect, and the applied profile the stage already keeps beside the requested one is what a person got. The paragraph goes |

Whether a device's encoder or decoder takes a picture at the level's edge
is found where it is created, and its refusal is that share's failure.

## Not to be added

A probe before sharing. A report from the viewer for each move. A table of
which machine encodes what. A second measure of cadence beside the one the
statistics give. A limit advertised by the App. A lock of any kind.

## Order

The operation and the live control on the page. Then Native's half. Then
Auto's rule, after the manual move has been compared on real senders. The
size verdicts are independent of all three.

## Done, for the first step

Two formats negotiated on a share's pairs. The control moves a running
share between them with no new offer and shows what is in use. A user
agent that refuses leaves its pair as it was and the control says so. A
pooled member is in a producer of the format it sends. The lock's copy is
gone from every locale.

## Not established

Which user agents beside Chrome accept the encoding's codec: found by
their refusal, and not known here. What a viewer's page shows at the
moment of an in-place change on engines other than Chrome. Whether a
hardware H.264 decoder on any device takes more than 8192 on an axis.
