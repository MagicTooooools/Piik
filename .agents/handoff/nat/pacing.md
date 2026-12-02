# The preparation's packets and ICE's pacing

A research note from the review line, which holds the NAT work. The
question was open since the preparation was designed: does the pacing of
[RFC 8445](https://www.rfc-editor.org/rfc/rfc8445.html) section 14.2 apply
to the packets the preparation sends? It is answered from the texts and from
the code at `9ceead1e`. Nothing here was measured on a network.

## What the preparation sends

`prototype/channel-native/src/peer/preparation.rs`. Every packet is a STUN
Binding request with short-term integrity and a fingerprint.

| Case | Who | What goes out | Spacing |
| --- | --- | --- | --- |
| The pool | The side whose own mapping is irregular | 256 sockets are bound and each sends one request to the peer's one measured address: 256 new mappings on that side's NAT | `RANDOM_PACKET_INTERVAL`, 2 ms |
| The search | The side with a regular mapping, facing an irregular one | One socket sends to 1,024 distinct ports of the peer's address | 2 ms |
| Neither irregular | Both | Eight sockets, a round every 100 ms, up to 64 requests | None inside a round: its requests leave together |

The constant's comment says what kind of interval it is, a mean and not a
sleep for each packet. It gives no source for the value.

## What the texts say

**The rule.** RFC 8445, 14.1: "During the ICE gathering phase (Section
5.1.1) and while ICE is performing connectivity checks (Section 7), an ICE
agent triggers STUN and TURN transactions. These transactions are paced at a
rate indicated by Ta". And 14.2: "ICE agents SHOULD use a default Ta value,
50 ms", and "Regardless of the Ta value chosen for each agent, the
combination of all transactions from all agents (if a given implementation
runs several concurrent agents) MUST NOT be sent more often than once every
5 ms (as though there were one global Ta value for pacing all agents)."

**Its reason.** Appendix B.1: "Sending of these STUN requests will often
have the effect of creating bindings on NAT devices between the client and
the STUN servers. Experience has shown that many NAT devices have upper
limits on the rate at which they will create new bindings. Discussions in
the IETF ICE WG during the work on this specification concluded that once
every 5 ms is well supported. This is why Ta has a lower bound of 5 ms."

**What others send.** libwebrtc checks a pair that is not yet writable every
48 ms (`kWeakPingInterval`) and sets its default minimum check interval to
50 ms. Tailscale's account of the same search, "let's open, say, 256 ports
on the hard side", takes "a fairly modest probing rate of 100 ports/sec",
which is 10 ms.

**The NAT the pool stands behind.** It can be a carrier's. For those,
[RFC 6888](https://www.rfc-editor.org/rfc/rfc6888.html), requirement 4: "A
CGN MUST support limiting the number of external ports ... that are
assigned per subscriber", and it is recommended that it "rate-limit the
subscriber's creation of new mappings".
[RFC 4787](https://www.rfc-editor.org/rfc/rfc4787.html), requirement 5: "A
NAT UDP mapping timer MUST NOT expire in less than two minutes", with five
minutes or more recommended. Tailscale on smaller devices: "common office
routers ... have a surprisingly low limit on active sessions".

## What follows

1. **By its letter the rule is ICE's.** It binds the transactions an ICE
   agent starts in gathering and in its checks. The preparation runs beside
   the agent and hands it a pair.
2. **By its reason it reaches the packets that create mappings, which are
   the pool's first ones.** The reason is the rate at which a NAT will
   create mappings. The pool creates 256 of them, one every 2 ms, on the
   side whose mapping is irregular: two and a half times the rate the
   working group found well supported. A NAT that drops what it will not
   map says nothing: the pool is smaller than 256 and only the hit rate
   shows it.
3. **It does not reach the rest.** The search sends from one socket whose
   mapping is regular, so a new port at the peer is no new mapping at its
   own NAT. Replies, and requests repeated on a tuple that exists, create
   none either. Tailscale's 100 ports a second is a figure for a search and
   libwebrtc's 48 ms is an interval for a pair's checks: neither is a floor
   for priming a pool.
4. **The cost is on the pool alone.** At 5 ms it is ready after 1.28 s in
   place of 0.51 s. The search waits for the pool's readiness with no clock
   of its own, and its timing and its 1,024 ports are untouched.
5. **What a pool leaves on the NAT.** Its sockets close and its mappings
   stay for the NAT's timeout, two minutes at least where the NAT follows
   RFC 4787. From the primary line: one admitted pair lease starts one
   preparation and a replay opens no new pool; two permits bound the pools
   open at one moment; nothing bounds pools over a mapping's lifetime, and
   none is proposed.

## Proposed, and taken

The pool's priming is spaced at 5 ms, with RFC 8445's sentence as the
constant's source. The search, the replies and the regular case stay as
they are. The primary line took it in `e999917a` and went further: each
wait is counted from the send that completed, so the constant is a least
interval and no longer a mean.

On evidence. A count of external tuples on one NAT can show 2 ms losing
mappings there. It cannot show 2 ms safe on another NAT. The working group's
5 ms is a finding across devices, so it is the value to hold until counts
from several NATs argue for a faster one.

## Not established

- What limit on ports or on new mappings a given carrier applies. The texts
  require the limit to exist and name no value.
- Any of this on a real NAT. The field tool can count how many of a pool's
  256 mappings a peer sees at each spacing, and counts from several NATs are
  the measurement this note lacks.
