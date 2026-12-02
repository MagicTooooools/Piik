# When the site is lost: authority and the lives of activities

A design from the review line for the ledger's item: "Whole-site recovery.
Define the authority and activity lifetimes when the channel and all online
peer witnesses are lost together. Individual endpoint recovery and a full
site restart have different admission outcomes." [`site-loss.md`](./site-loss.md)
is the map of what the code does today in each kind of loss, at `63cfd6c7`.

## What the map shows

The code already follows the canon's sentence, "Identity, policy and
confirmed content are saved. Everything live is rebuilt from fresh sessions,
never restored."

- After a restart the site holds identities, the room directory with its
  creators and pending deletions, and nothing live. A room's writer holds
  its policy and its confirmed history. Sessions, witnesses, bindings,
  publications, Watch activities, voice, subscriptions, pairs and plans
  start empty.
- A returning endpoint presents its old session, the site does not know it,
  and it is admitted with a new one. This is the same outcome as a session
  that expired while the site stayed up.
- Nobody's account of what was live is asked for. A writer is appointed by
  the durable rule, the creator for a lightweight room and the designated
  service for a hosted one, the first to register holds the room, and its
  binding is new.
- What was revoked stays revoked where the revocation was saved: a private
  grant is removed in the saved policy before the operation ends, and a
  deletion leaves its record.

Three things are not yet one rule.

1. A page admitted with a new session closes its own captures, voice and
   players. A capture that still runs in the App does the opposite: it
   keeps its producer, enters the room again and publishes under a new id.
2. Endpoints that kept talking while the site could not see them, past the
   recovery period and with no witness online, come back to new sessions,
   and by 1 the page ends what never broke.
3. A capture kept by the App waits without an end when the room's writer is
   away, and still runs on the person's device meanwhile.

## What mature systems do

- **Hard state and soft state.** Clark, 1988: "it is acceptable to lose the
  state information associated with an entity if, at the same time, the
  entity itself is lost." SIP,
  [RFC 3261](https://www.rfc-editor.org/rfc/rfc3261.html) section 10:
  "Registrations are soft state and expire unless refreshed", and "Each UA
  is responsible for refreshing the bindings that it has previously
  established."
- **After a full reconnect each party announces its own again.** LiveKit: a
  full reconnect "is identical to having everyone leave the room, then
  coming back", and "Local tracks are republished". Discord's
  gateway answers a session it no longer holds with Invalid Session, and
  the client identifies anew and follows the connecting flow for voice.
- **A restart invalidates what came before it.** NFSv4,
  [RFC 7530](https://www.rfc-editor.org/rfc/rfc7530.html): the
  `NFS4ERR_STALE_CLIENTID` error "indicates a client ID invalidated by
  reboot or restart."
- **Existing links live through a blind authority, and nothing new starts.**
  Tailscale on its coordination server: "all your existing connections keep
  working", and "The only things that don't work when the bus is down are
  adding/removing/changing nodes and packet filters."
- **Reclaiming old state is the dangerous path.** NFSv4 allows a reclaim
  only in a grace period and still describes the case where a client
  reclaims what it had lost to another. Matrix named its own failure a
  "state reset", with "users being re-added into a room they have left" and
  "access control resetting to a previous state".

## The design

1. **Authority is the durable record and nothing else.** Identity, access,
   the room directory with creators and deletions, confirmed history. After
   a loss no claim about what was live is asked for or believed. This is
   the code today and it stays.
2. **A live activity is soft state, and its owner is the endpoint that runs
   it.** The room's record of a share, of voice or of a Watch lives while
   its owner's session lives. An endpoint admitted with a new session
   announces again what it is still running, as new requests with new ids,
   and the current durable authority judges them as it judges any request.
   The App's kept capture is this rule already. The page takes the same
   rule: its own captures, its voice and the Watch it owns outlive its
   session and are announced again.
   A viewer follows by its own memory and by nothing else. An id announced
   again is new, since a writer that stayed up can still hold the old
   record. So the owner's new share names the one it continues, in the
   `predecessor` the room already projects, and a viewer's page follows
   only where its own confirmed intent matches by kind, old id, room and
   author. That intent is kept through the interruption and retired by
   Unwatch, lost permission, leaving or a changed identity. The match comes
   first: today's page follows a projected predecessor on the writer's
   word, and an author's unchecked name must never ride that path. This
   part is the primary line's correction of the first form.
3. **What is never announced again.** The writer's place, which is appointed
   afresh. Another party's activity. What its owner stopped. What the
   durable record now refuses, which ends with that reason shown.
4. **One outcome, not two.** A session the site holds is resumed. A session
   it does not hold becomes a new one, whether it expired or the site
   restarted, and rule 2 follows. No site epoch, no grace period for
   reclaims and no round of testimony is added: a restarted site knows no
   earlier session, which is the invalidation a restart needs.
5. **Waiting is seen and is the person's to end.** A kept source that waits
   for its room shows that it waits, on its own row, and ends by the
   person's Stop or with its source. No clock is added.

## What it settles of the ledger's item

- *Authority when everything is lost together:* the durable record.
- *Activity lifetimes:* an activity lives as long as its owner runs it. Its
  record in the room lives as long as its owner's session, and returns by
  the owner's own announcement.
- *Different admission outcomes:* they are the two that exist, resumed and
  new, and a restart needs no third.

## Not to be added

A site epoch on the wire. A reclaim of earlier ids. A vote or a witness for
past activity. A rule that keeps sessions when every socket drops at once.
A clock on a waiting source. A restore of anything live from storage.

## Where it lands

The page's part is the hub cut under way: an owner whose instance is the
resource's own lifetime is what can announce itself to a new session. So
this is a property the Stage and the voice owner take as they are cut, and
not a mechanism beside them. The order is the primary line's.

## Recorded and not decided here

Restoring older durable data can bring back what was revoked after it was
saved. The deployment document says so and a domain restore closes every
client. Nothing more is proposed.
