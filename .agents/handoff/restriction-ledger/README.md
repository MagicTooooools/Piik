# The audit's restrictions, as a ledger

The audit of 2026-12-01 listed 114 families of restrictions the project puts on itself. This table has
each with the audit's verdict, the result of the attack on that verdict where one was made, and its state
in the code at the merge of the primary line through `b2bd11b6`. A family is closed when it is fixed with
its commit named, or kept with the outside reason named where the limit lives. `untouched` means the
restriction stands as the audit found it and nobody has ruled on it since. An untouched family is not a
verdict that it must go: of forty verdicts that were attacked, twenty-three were refuted at least in part.

Places and values for each item are in the `facts-` files beside this one, read at `f55486e7`.

| id | restriction | audit | attack | state |
| --- | --- | --- | --- | --- |
| R001 | Video codecs are a closed list of H264 and VP8 | generalize | refuted | untouched |
| R002 | Forwarding capacity is a peer count capped at twenty, default two | generalize | refuted | partly: the watch bound tied to the cap is gone; cap 20 and default 2 stand |
| R003 | A stream's codec is bound for the life of its output | generalize | held | untouched |
| R004 | A direct path is tried once and a failed pair is never retried | generalize | refuted | partly: the media-layer latch released (`e4873f33`); the transport-layer one stands |
| R005 | Topology never improves once a working route exists | generalize | refuted | partly: as R004; the screen-only list and stage ladder stand |
| R006 | File transfer is stop-and-wait, one 64 KiB range in flight | generalize | held | closed: a window of extents (`da41ef7c`); the per-peer refusal went in `026bf66b`. `b3e15ffa` then removed the bound on one read's length, which is open in the mailbox |
| R007 | H.264 Level 5.2 budget caps every capture, whatever the codec | generalize | refuted | partly: the level table and one duplicate check are gone; integer frame rate stands |
| R008 | Site-wide connection attempts capped at four, two per endpoint, standby serial | generalize | refuted | partly: the site's four and serial standby are gone; two per endpoint goes with G011 |
| R009 | Encoder execution is fixed for one capture and locked in the interface | generalize | held | untouched |
| R010 | Native Auto codec is decided once by a four-second startup proof | generalize | refuted | untouched |
| R011 | Browser screen sending waits for a loopback H.264 probe | generalize | held | untouched |
| R012 | Low-latency and unknown-tag HLS playlists are refused whole | generalize | held | untouched |
| R013 | File retention and backups capped at 256 files, 256 MiB (and the 1000 file-registration cap) | generalize | refuted | untouched |
| R014 | Live DASH is refused for watching together | generalize | refuted | untouched |
| R015 | Embedded PeerTube and YouTube accept only a short host list | generalize | refuted | untouched |
| R016 | Enhanced noise suppression refused unless the context happens to be 48 kHz | generalize | held | closed: the context is created at the model's rate (`f3a2d672`) |
| R017 | Hard-NAT random port preparation limited to two per process | generalize | refuted | partly: a preparation waits for its budget, a pool has no clock and its ending has one owner (`claude/preparation`, `6fd9ec0b`); the two budgets' numbers are not derived, and the run between difficult NATs is open |
| R018 | Watch start refused when a CORS fetch probe cannot read the address | generalize | held | untouched |
| R019 | Remote control is turned off by source change or mode toggle | generalize | held | untouched |
| R020 | Predicted NAT candidates get one five-second window per pair | generalize | held | partly: the five-second window is gone; the cap of 16 stands |
| R021 | Non-Windows Native endpoints encode and derive H.264 only | generalize | refuted | untouched |
| R022 | Live HLS refused without program-date-time or under native playback | generalize | held | untouched |
| R023 | A twenty-second site outage drops local capture and voice | generalize | refuted | closed: the page's and Native's clocks are gone (`115d6c31`); the whole-site loss is separate |
| R024 | One failure latches a capability off until an unrelated event | generalize | refuted | partly: the updater's latch went with the updater; the room-data latches stand |
| R025 | Native H.264 output is fixed to Constrained Baseline | generalize | refuted | untouched |
| R026 | Only the sharer's session may control shared playback | generalize | refuted | kept by the owner: the sharer controls playback, as VideoTogether does |
| R027 | Pausing drops remote-control grants | generalize | held | untouched |
| R028 | One producer failure disables the Browser encoding pool for the share | generalize | refuted | untouched |
| R029 | Site capacity fixed at 128 sessions, 32 active rooms, 64 rooms | generalize | refuted | closed: the session, active-room and room counts are gone (`3cb386d4`, `7d842f88`) |
| R030 | Embedded video sharing needs moveBefore, refusing Safari and iOS | generalize | held | untouched |
| R031 | Capture and page operations refuse each other while one is pending | generalize | held | untouched |
| R032 | Capacity growth beyond the room number is held in the lab | generalize | refuted | untouched |
| R033 | H.264 above Level 5.2 is refused on input | remove | refuted | untouched |
| R034 | Shortcut keys are a closed list with required modifiers | generalize | refuted | untouched |
| R035 | Background voice shortcuts are Windows only, one page at a time, need a live connection, have a 1 s freshness window, and push to talk needs page focus | generalize | refuted | untouched |
| R036 | WHIP input accepts only local, sendonly, non-simulcast H264 on one SSRC | generalize | held | untouched |
| R037 | A route change ends remote-control consent | generalize | refuted | untouched |
| R038 | Watch reads fail busy at a concurrency bound instead of waiting | generalize | held | closed: reads wait (`d73db598`, the delivery work); the duplicate-id and slot refusals were judged to stay |
| R039 | Capabilities held behind undefined acceptance or unmade measurements | generalize | held | partly: three of six deferring statements are gone or reworded |
| R040 | Software encoding is offered narrowly by platform and trigger | generalize | held | untouched |
| R041 | Native and App failures are swallowed or replaced by a default | generalize | not attacked | untouched |
| R042 | A manual or unappliable codec preference refuses video instead of negotiating | generalize | not attacked | untouched |
| R043 | A session publishes one screen, one watch and one external input | generalize | not attacked | decided by the owner: several shares for one person in a room. The site's allowance for publications is gone (`3be77f5c`); one Watch for each owner still stands in the same validation; the page, Core and Native parts are not built |
| R044 | Reactions are a closed list of sixteen names | generalize | not attacked | untouched |
| R045 | Page failures are swallowed in catch-all handlers | generalize | not attacked | untouched |
| R046 | DASH manifests are admitted only as a narrow subset | generalize | not attacked | untouched |
| R047 | Audio paths latch off after one failed start | generalize | not attacked | untouched |
| R048 | Bookmarks need the site online and refuse tunnel addresses | generalize | not attacked | untouched |
| R049 | Watch reader pins origin and final URL across redirects | generalize | not attacked | untouched |
| R050 | Typed text and control are limited to one source and one grant | generalize | not attacked | untouched |
| R051 | Remote control narrowed by platform grant and device conditions | generalize | not attacked | untouched |
| R052 | Transit peers without conversion accept only baseline H264 | keep | not attacked | untouched |
| R053 | A watch's timeline, source and routes are fixed for the join | generalize | not attacked | untouched |
| R054 | Full or closing queues tear down the lane instead of waiting | generalize | not attacked | untouched |
| R055 | Windows-only App features gated by platform or build number | generalize | not attacked | partly: the updater's part went; the overlay and audio floor stand |
| R056 | Opus send rate capped at 320 kbps and forced constant | generalize | not attacked | untouched |
| R057 | Requests are refused or dropped rather than queued | generalize | not attacked | untouched |
| R058 | One room restore or copy at a time, within one eighth of free disk | generalize | not attacked | untouched |
| R059 | Rooms and backups cannot cross kinds or writers | generalize | not attacked | untouched |
| R060 | Audio trouble ends or refuses the whole capture | generalize | not attacked | untouched |
| R061 | 2 KiB text, 20 controllers, 4 pads | generalize | not attacked | untouched |
| R062 | Stores, archives and local messages reject any unknown field | generalize | not attacked | untouched |
| R063 | Local encoded frames above 4 MiB fail the encoder | generalize | not attacked | untouched |
| R064 | History access limited to what is loaded and connected | generalize | not attacked | untouched |
| R065 | Site startup and publication are fixed once or stop together | generalize | not attacked | partly: a local room outlives its tunnel's exit since `60240463` (item 3); the rest stands |
| R066 | Reactions limited to one per 800 ms, enforced twice | generalize | not attacked | untouched |
| R067 | Receiver quality may not be reported live to the writer | generalize | not attacked | untouched |
| R068 | One room export at a time, and a busy database fails it | generalize | not attacked | untouched |
| R069 | Live HLS playlists over 64 KiB are refused | generalize | not attacked | closed: a playlist is read whole as one snapshot (`21799786`); what bounds its size is open in the mailbox |
| R070 | Browser pooling needs a legacy API, two codecs and two fixed layers | keep | not attacked | untouched |
| R071 | Browser relays must decode and re-encode | measure_first | not attacked | untouched |
| R072 | Watch reader and page bounds refuse legitimate media | generalize | not attacked | partly: the Core's media-type limit and the page's count gates are gone (`129111f3`); the popup-view and message-size bounds stand, which a website outside the room reaches |
| R073 | Controls disabled or closed by unrelated state | generalize | not attacked | untouched |
| R074 | A client is tied to one room or one site at a time | generalize | not attacked | untouched |
| R075 | Excluded-app audio ends all source audio when that app exits | keep | not attacked | untouched |
| R076 | Server forwarding for unreachable viewers is off by default | generalize | not attacked | untouched |
| R077 | A room writer refuses requests once 64 replies are outstanding | generalize | not attacked | untouched |
| R078 | Custom feedback sounds limited to three seconds | remove | not attacked | untouched |
| R079 | Route changes and relay trials run one at a time | generalize | not attacked | untouched |
| R080 | Fixed unmeasured deadlines turn slow success into failure | generalize | not attacked | partly: the tunnel's 30 s and the updater's clocks are gone; four clocks stand |
| R081 | Room access rules hide or refuse more than their purpose needs | generalize | not attacked | untouched |
| R082 | Chat content and overlay limits without a stated basis | generalize | not attacked | untouched |
| R083 | One pair attempt is governed by three 20-second clocks | generalize | not attacked | closed: the three twenty-second cutoffs are gone (`9f6d05da`) |
| R084 | NAT prediction budgets and scope fixed pending surveys | keep | not attacked | untouched |
| R085 | App link requests use single slots and fixed deadlines | generalize | not attacked | partly: the eight-second cutoffs and the hello's five seconds are gone (`80084291`, `75e34678`, `d3e206a4`, `6676dbf5`); the single slots stand |
| R086 | Remote keyboard uses closed key-code tables | generalize | not attacked | untouched |
| R087 | App website windows deny popups, userinfo links and all permissions | generalize | not attacked | untouched |
| R088 | No cloud checks run on branches or pull requests | generalize | not attacked | untouched |
| R089 | Password checks that bound nothing or block the wrong person | generalize | not attacked | untouched |
| R090 | Per-endpoint degree limit of 64 below the session limit | remove | not attacked | closed: the pair degree limit and its standby eviction are gone (`9f6d05da`) |
| G001 | Receiving an attachment needs OPFS createWritable plus Web Locks | keep | not attacked | untouched |
| G002 | A viewer cannot stop watching while the Watch request or a picture retry is in flight | generalize | not attacked | untouched |
| G003 | Chat sends one message at a time per room | generalize | not attacked | untouched |
| G004 | Pull requests get no build or test run; the full check runs only after merge to main | remove | not attacked | untouched |
| G005 | The default of 2 direct recipients per sender, capped at 20 | generalize | not attacked | untouched |
| G006 | A failed shortcut to the source is never tried again for that publication and session | generalize | not attacked | partly: the shortcut latch releases on a changed incumbent (`e4873f33`) |
| G007 | Hardware or software encoding is fixed for a whole share, yet the program switches it by itself after a failure | generalize | not attacked | untouched |
| G008 | One screen publication per session per room | generalize | not attacked | untouched |
| G009 | The nginx example caps request bodies at 1 MB, so restoring a backup through it fails | generalize | not attacked | untouched |
| G010 | Android ships only arm64-v8a and x86_64 while declaring a TV launcher entry | generalize | not attacked | untouched |
| G011 | Site-wide cap of 4 concurrent connection attempts and 2 per endpoint | generalize | not attacked | partly: the site's four is gone (`c508659b`); Native waits for its budget on `claude/preparation` (`6fd9ec0b`); the Core's two per endpoint goes when that is taken |
| G012 | A stored room password hash must carry exactly the argon2 crate's default costs | generalize | not attacked | untouched |
| G013 | The Browser room store refuses every older IndexedDB version, and its stated recovery cannot be done | generalize | not attacked | untouched |
| G014 | Backup archives are readable only by the exact format version that wrote them | generalize | not attacked | untouched |
| G015 | Remote control is refused on any non-HTTPS page | keep | not attacked | untouched |
| G016 | Enhanced noise suppression is refused whenever the microphone AudioContext is not at 48 kHz | generalize | not attacked | closed: same as R016 (`f3a2d672`) |
| G017 | A failed source-audio mixer refuses the Browser share, and the fallback lasts for the whole share | generalize | not attacked | untouched |
| G018 | Push to talk works only while the Piik page has focus | generalize | not attacked | untouched |
| G019 | Android cannot receive remote control, stated as a platform fact | generalize | not attacked | untouched |
| G020 | Leave and Stop on a watch-together tile are dead while the video is joining or switching | generalize | not attacked | untouched |
| G021 | While one share setting is being applied, the whole share settings pan | generalize | not attacked | untouched |
| G022 | Hardware or software encoding is fixed for the whole share | generalize | not attacked | untouched |
| G023 | Forwarding counts are capped at 20 (MAX_RELAY_CAPACITY) | generalize | not attacked | untouched |
| G024 | No restore of a deleted (not listed) room from its backup | generalize | not attacked | untouched |

Counts: 9 closed, 2 ruled by the owner, 16 partly changed, 87 untouched, of 114.
