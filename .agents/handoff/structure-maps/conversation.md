## 1. Size

ChannelConversation.tsx has **807 production lines and 0 inline test lines**. `ChannelConversation` occupies 664 lines. Two private memoized components render the history and its rows. The production page mounts the pane at `ChannelPage.tsx:840`. The guide preview also mounts it at `ChannelGuidePreview.tsx:335`.

`CC:n` below means `src/client/channel/components/ChannelConversation.tsx:n`. Ranges are inclusive physical lines, including signatures, JSX, comments and blanks. The job table assigns each physical line once. A line serving several jobs is charged to one job and its other uses appear under **Joints**.

| Job | Lines | Source |
|---|---:|---|
| Imports, shared types and initial draft | 32 | CC:1–32 |
| Display the conversation and its messages | 204 | CC:33–84,153–170,524,531–533,558–569,590–591,692–807 |
| Keep the reader’s place and page through history | 92 | CC:125–126,138–152,370–411,538–544,546–557,576–589 |
| Find unread or referenced messages and report reading | 130 | CC:94–114,127–137,263–354,534–537,545,575 |
| Compose text, mentions and replies | 137 | CC:86,88–93,123,177–225,242–262,507,509–513,626,632–647,651–655,657–687 |
| Select and validate attached files | 57 | CC:116–118,124,226–228,355–364,412–425,503–506,508,525–530,592–596,619,621–625,648–650,656 |
| Send, cancel preparation, retry or discard | 97 | CC:115,119–122,229–241,365–369,454–502,597–618,620,690–691 |
| Edit and delete existing messages | 58 | CC:85,87,171–176,426–453,514–523,570–574,627–631,688–689 |

| Longest functions, including anonymous callbacks | Lines | Source |
|---|---:|---|
| `ChannelConversation` | 664 | CC:33–696 |
| `MessageRow` | 60 | CC:748–807 |
| `MessageHistory` | 47 | CC:698–744 |
| `submitDraft` | 39 | CC:464–502 |
| `messages.map` callback in `MessageHistory` | 27 | CC:717–743 |
| Restore reading anchor or scroll position, layout effect | 24 | CC:376–399 |
| Synchronize calendar, effect | 23 | CC:62–84 |
| `jumpToUnread` | 21 | CC:322–342 |
| Textarea `onKeyDown` | 18 | CC:670–687 |
| Animate arrivals, layout effect | 17 | CC:154–170 |

The read-visibility layout effect also spans 17 lines and ties for tenth. Nested function lengths overlap their enclosing function. `CC:272–288`

## 2. State

There are **19 `useState` calls, 16 pane refs, one row ref and 22 effects**. In the state table, reader counts are per enclosing component, named operation or top-level effect. Inline JSX handlers, state updaters and completion callbacks count under their enclosing operation. Counts include reads of the previous value in an updater. Dependency arrays, JSX ref attachment and passing a setter do not count as value reads. `SHARED` includes writes through a helper when callers in different jobs supply the new value. All hook slots retire on component unmount. The table gives earlier replacement or clearing points.

| State and fields | Created | Writers and earlier retirement | Readers |
|---|---|---|---|
| Calendar `today`, `timeZone` | CC:59–61, local date and resolved zone | `refresh` replaces both on a day or zone change at CC:66–74 | 2, calendar updater and pane |
| `deleteTarget.message`, `.trigger`, selected message and button | CC:85, null | Row delete through supplied setter CC:567,798–803. Scope/binding/visibility/permission reset CC:87, removal effect CC:175, `closeDeleteDialog` CC:515 | 3, pane, removal effect, close |
| `drafts[conversationScope]` **SHARED**, normal draft per domain/user/room | CC:86–88, `{}` | `clearReply` CC:189, `updateDraft` CC:242. Update callers at CC:246,424,459,489,505,511,636,639. Send replaces entry with `emptyDraft`. Key deletion found none | 4, pane, mirror effect, clear, update |
| `input`, textarea | CC:89, null | React attaches/detaches at CC:651 | 7, select mention, begin/cancel edit, send, reply, pane handlers and deferred caret callback folded into select mention gives **6 distinct owners plus the pane’s ref binding if counted**. Direct readers under the stated convention are **6** at CC:250,430,440,458,512,639 |
| `composer`, form | CC:90, null | React attaches/detaches at CC:626 | 1 pane handoff to suggestions at CC:642. Direct `.current` readers in file **0** |
| `selection.start`, `.end`, textarea selection **SHARED** | CC:91, null | `selectMention` CC:259, scope reset CC:300, begin/cancel/save edit CC:429,435,446, send CC:460, change/select/blur/composition/key handlers CC:657–672 | 1, pane query derivation |
| `mentionIndex`, highlighted suggestion | CC:92, zero | Search effect CC:209, suggestions’ `onActiveIndex`, more, change and key handlers CC:642–645,657,677–678 | 1, pane clamps at CC:222 |
| `jump.scope`, `.seq`, optional `.id`, requested destination | CC:94, null | Target effect CC:297, scope reset CC:300, `cancelUnreadLookup` CC:306, `showMessage` CC:315,320, `jumpToUnread` CC:327,336 | 4, `readVisible`, target effect, cancellation updater, restore effect |
| `jumpRequest.current`, identity of last ordinary jump | CC:95, null | Scope reset CC:300, `showMessage` CC:315, unread seek CC:327. Success clears `jump` only | 1, `showMessage` catch CC:320 |
| `jumpFailed`, ordinary destination unavailable | CC:96, false | Scope reset CC:300, `showMessage` CC:313,320, unread seek CC:327 | 1, pane CC:575 |
| `unreadLookup.current`, active lookup controller | CC:97, null | Cancel aborts and clears CC:301–303, seek installs and conditionally clears CC:328,341, effect cleanup aborts CC:351 | 5, `readVisible`, cancel, seek, visibility cleanup, restore effect |
| `unreadLookupBusy`, lookup in flight | CC:98, false | Cancel CC:304, seek CC:329,341 | 2, pane and `readVisible` |
| `unreadLookupError`, lookup failure text | CC:99, null | Cancel clears CC:305, seek catch sets CC:339 | 1, pane CC:537 |
| `unreadBoundary.scope`, `.bindingId`, `.after`, cursor at visit boundary | CC:100, current props | Boundary effect preserves or replaces CC:111–114 | 2, pane and boundary updater |
| `unreadLookupResult.through`, optional `.target`, extent searched and returned ID | CC:101, null | Seek CC:333, boundary effect clears CC:354 | 1, pane CC:104–109 |
| `failedByRoom[scope]`, failed submission | CC:115, `{}` | `setFailedSend` replaces/deletes key CC:233–241, identity effect clears whole map CC:367 | 2, pane and setter updater |
| `limits`, attachment limits, pending `undefined` or failed `null` | CC:116 | Limits effect resets, converts rejection to `null`, commits live response CC:355–363 | 2, pane and `addFiles` |
| `limitsRetry`, request generation | CC:117, zero | Retry click increments CC:625 | 1, pane updater. Effect dependency CC:364 |
| `draftErrors[scope]`, file validation text **SHARED** | CC:118, `{}` | `setFileError` CC:228 via add, send and remove CC:415,419,422,461,504. Empty string clears display. Key deletion found none | 2, pane and `setFileError` updater |
| `preparations[scope].percent`, `.cancel`, preparation status and cancel action | CC:119, `{}` | `submitDraft.progress` sets and conditionally deletes CC:471–478,500 | 2, pane and progress updater |
| `identityLifetime.current`, domain/user send controller | CC:122, null | Identity effect installs and aborts captured instance CC:365–369. Ref clearing found none | 1, `submitDraft` CC:468 |
| `composing.current`, IME active **SHARED** | CC:123, false | Scope reset CC:300, blur/start/end CC:660–667 | 5, pane, begin edit, save edit, send, submit failure |
| `chooser`, file input | CC:124, null | React attaches/detaches scope-keyed input CC:648 | 1, pane click CC:650 |
| `log`, scroll and focus root | CC:125, null | React attaches/detaches CC:538 | 8, divider, arrival, `readVisible`, jump, restore, resize, close-delete, pane paging |
| `latestAction`, latest-button container | CC:126, null | React attaches/detaches conditional wrapper CC:576 | 1, pane latest click CC:581 |
| `offscreenUnread`, ID of unread divider outside viewport | CC:127, undefined | Divider effect resets, observer sets ID or clears CC:128–136 | 1, pane CC:534 |
| `content`, message-list element | CC:138, null | React attaches/detaches CC:547 | 1, resize effect CC:409 |
| `reading.position`, scroll offset **SHARED** | CC:139, zero | Jump effect CC:295, scope reset CC:372, anchor restore CC:386, scroll/latest handlers CC:544,586 | 2, restore effect and pane scroll |
| `reading.following`, live follow flag **SHARED** | CC:139, true | `setFollowing` CC:141–145 via jump/seek, scope/latest, send and scroll/paging CC:296,313,335,373,375,466,542,553,588 | 5, setter, arrival, restore, resize, pane scroll |
| `followingLatest`, render copy of follow flag **SHARED** | CC:140, true | `setFollowing` CC:144 through the same callers | 1, pane CC:576 |
| `readingAnchor.scope`, `.message`, `.offset`, row and pixel displacement **SHARED** | CC:146, null | `rememberReadingAnchor` CC:147–152, show/seek CC:313,335, scope reset CC:371, restore CC:387, earlier rejection/latest click CC:555,579 | 2, restore effect and pane paging |
| `lastArrival.scope`, `.seq`, `.ready`, previous committed window | CC:153, null | Arrival effect overwrites before testing old snapshot CC:155–161 | 1, arrival effect |
| `edit.message`, `.trigger`, `.draft`, optional `.saving`, `.failed` **SHARED** | CC:171, null | Scope/binding/capability reset CC:172, removal CC:174, `updateComposer` CC:247, begin/cancel/save CC:428,434,445,449,451 | 7, pane, removal, update, begin, cancel, save, send |
| `editingDrafts.current`, committed draft map | CC:180, current `drafts` | Mirror effect CC:182 | 1, submission catch CC:487 |
| `editingScope.current`, committed conversation key | CC:181, current scope | Mirror effect CC:182 | 1, submission catch CC:488 |
| `committedMessages.current`, committed history window | CC:309, current messages | Mirror effect CC:310 | 1, ordinary jump without loader CC:318 |
| `row`, article element | CC:764, null | React attaches/detaches keyed article CC:733,772 | 1, `effectAnchor` CC:765–766 |

**Record fields, render inputs and locals that cross iterations or asynchronous boundaries**

| Record or binding | Facts, producers, consumers and retirement | Source |
|---|---|---|
| `Draft.text`, `.mentions` | Text and marks. `emptyDraft` initializes both. Begin edit copies message fields. Text change edits marks, selection inserts and sorts a mark. Pane, select-mention updater, save and submit consume text or marks. Draft replacement ends that version | CC:28–29,199–204,249–257,428,448,459,480–483,657 |
| `Draft.files` and `DraftFile.id`, `.file` | File array, locally generated UUID and browser `File`. `addFiles` appends, `removeFile` filters, send snapshots and clears. Pane, add, remove, send and submit read files. Failed-send and restored-draft paths can retain the same `File` | CC:28–29,412–425,457–462,469–495,503–505,592–595. `attachments.ts:15` |
| `Draft.reply.seq`, `.messageId`, `.notify`, `.name`, `.text` | Row creates all five. `replyToMessage` stores them. Pane resolves seq/ID, projects text and displays name/notify. Toggle writes notify. Submit passes seq/ID/notify. Clear, cancel, send and unavailable-target handling remove the reference | CC:28,183–197,481–495,509–513,632–640,791–795 |
| `FailedSend.bindingId`, `.draft`, `.reason` | Submit catch creates each variant. Pane reads binding for discard, draft for summary/retry, reason for status. Retry, discard or identity replacement retires it | CC:30,233–241,367,467,491–497,606–616 |
| Scope and access props | `domainId`, `selfUserId`, `roomId`, `bindingId` identify the pane, visit or delivery binding. `authorized`, `canSend`, `sending`, `available`, `hidden`, `floating`, `attachmentsAvailable`, `canModerate`, `pending` control distinct operations. Parent supplies replacements on render. Local writers found none | CC:33–52,86,100–114,185–188,230–232,399–413,563–577. `ChannelPage.tsx:840–854` |
| Display and service props | `roomName`, `roomIcon`, `roomPicture`, `entry`, `messages`, `users`, `profiles`, `queryProfiles`, `attachments`, `interaction` supply heading, rows, suggestions and services. `history`, `loadingHistory`, `historyChanges`, `unreadAfter`, `lastMessageSeq` supply window/cursor evidence. `lastMessageSeq` appears only as an effect dependency after destructuring | CC:33–53,103–114,173–176,205–221,288,532–567 |
| Action props | `onBack`, `onHistory`, `onLatest`, `onMessage`, `findUnreadMessage`, `onRead`, `onSend`, `onDiscardSend`, `onEditMessage`, `onDeleteMessage` are supplied by callers. Their call sites are in Jobs. Local writers found none | CC:33–54. `ChannelPage.tsx:845–854`, `ChannelGuidePreview.tsx:335–339` |
| Stable IDs, memos and directory | React allocates `mentionId`, `preparationProgressId`, `textErrorId`. `percentFormat`, `search`, `candidates`, `formats`, `displayUsers` are memoized on their listed dependencies. `mentionPage` supplies `ids`, `next`, `loading`, `failed`, `load`. `noMentionUsers` is module-lived | CC:93,120–121,206–225,597–602,642–654,712–714,746–753. `use-channel.ts:12,37` |
| History iteration | `authorMessageId` starts empty, updates on an ungrouped row and identifies the avatar for following grouped rows. `previousDate` starts undefined and updates for every row. One map callback reads/writes each. Both expire when `MessageHistory` returns | CC:715–725,733–742 |
| Arrival loop | `previous`, `latest`, `duration` are fixed for the scan. The effect creates and consumes each once per invocation, with repeated reads inside the loop. `row` is iteration-local | CC:154–170 |
| Async operation locals | `showMessage.request` survives loading. `jumpToUnread.controller`, captured `lastSeq` and scope survive lookup. `saveEdit.saving` survives save. `submitDraft` retains submission, scope, binding, identity `request`, file `controller`, `cancel` and `progress` across send. Each operation and its closures release their local references on settlement unless a state entry still holds them | CC:311–341,442–452,464–501 |
| Deferred DOM and request locals | Calendar `view`, `timer`, `refresh` survive timer/listener callbacks. Read/restore effects retain document, view, frame and node. Earlier click captures `anchor` across rejection. Delete close captures `trigger` across a frame. Mention selection captures `caret` across a frame | CC:63–83,258–261,272–287,379–398,516–522,549–556 |

**All effects.** `scope` means `conversationScope`, and `doc` means `surfaceDocument`. “Found none” in the cleanup column means the effect returns no cleanup function.

| Source | Synchronizes | Declared dependencies | Cleanup |
|---|---|---|---|
| CC:62–84 | Calendar day and zone with midnight, focus and visibility | doc, hidden | Clear timeout, remove two listeners |
| CC:87 | Delete target with current usable dialog context | scope, bindingId, hidden, boolean onDeleteMessage | found none |
| CC:111–114 | Visit divider with cursor sampled on scope/binding/visibility transition | scope, bindingId, hidden | found none |
| CC:128–137 | Unread action with divider intersection | scope, unreadMessage, hidden, doc | Disconnect `IntersectionObserver` |
| CC:154–170 | Arrival baseline and row animation with current window | messages, scope, hidden, loadingHistory, history?.atLatest | found none |
| CC:172 | Edit target with editable binding | scope, bindingId, boolean onEditMessage | found none |
| CC:173–176 | Edit and delete targets with removed sequences | historyChanges | found none |
| CC:182 | Committed draft map and scope with render | drafts, scope | found none |
| CC:196–198 | Stored reply with target availability | quoteUnavailable, quote, clearReply | found none |
| CC:208–211 | Suggestion index and first page with search | search | found none |
| CC:272–288 | Read reporting with painted window and activity events | scope, messages, hidden, available, loadingHistory, history?.atLatest, history?.emptyThrough, lastMessageSeq, unreadLookupBusy, jump?.id, doc, onRead | Cancel frame, remove five listeners |
| CC:289–299 | Pending jump with actually rendered row | jump, scope, hidden, loadingHistory, messages, setFollowing | found none |
| CC:300 | Selection, composition, jump token, target and failure with scope | scope | found none |
| CC:310 | Committed message window with render | messages | found none |
| CC:343–353 | Lookup with visit, availability and document visibility | scope, hidden, available, unreadBoundary, findUnreadMessage, doc | Remove listener, abort current lookup |
| CC:354 | Cached lookup result with boundary | unreadBoundary | found none |
| CC:355–364 | Attachment limits with service and retry | attachments, attachmentsAvailable, hasRoom, limitsRetry | Abort request |
| CC:365–369 | Send lifetime and retry map with identity | domainId, selfUserId | Abort captured identity controller |
| CC:370–374 | Scroll anchor, offset and follow mode with scope | scope, setFollowing | found none |
| CC:375 | Follow mode with latest-window transition | history?.atLatest, setFollowing | found none |
| CC:376–399 | Prepend anchor or stored offset with layout | scope, messages.length, hidden, loadingHistory, history?.atLatest, floating, doc | Cancel scheduled restore frame |
| CC:400–411 | Bottom-following with log/content resize | scope, hidden, floating, doc | Disconnect `ResizeObserver` |

## 3. Jobs

| What the person or caller gets | Functions, effects and handlers | Own state and state touched elsewhere | Waits and external calls |
|---|---|---|---|
| A dated conversation with identified authors, grouped rows, attachments, replies and reactions | `ChannelConversation` render, calendar `refresh`, arrival effect, `MessageHistory`, row mapper, `MessageRow`, `effectAnchor`, row actions | Owns calendar, arrival baseline, row ref and grouping locals. Reads follow mode, unread target, action permissions, edit state and callbacks | Midnight, visibility, focus. Calls copy/date/author/avatar/color helpers, `motionDuration`, DOM animation, `BackButton`, `ChannelRoomStart`, `PawnSvg`, `Glyph`, `ChannelMessageContent`, `ChannelAttachment`, `ChannelContentReactions`, `Tooltip`, `ChannelAction`, `onBack`. CC:56–84,154–170,532–567,698–807 |
| Earlier/latest history without losing the current reading position | `setFollowing`, `rememberReadingAnchor`, scope/latest/restore/resize effects, scroll, earlier and latest clicks | Owns log/content/latest refs, position, follow state and anchor. Reads jump and unread request, calls cancellation and read reporting | Layout frame, resize, `onHistory` rejection, `onLatest` rejection. Calls DOM focus, geometry and scrolling. CC:138–152,370–411,538–556,576–589 |
| A visit divider, a reachable unread/original message and a read receipt | `readVisible`, `cancelUnreadLookup`, `showMessage`, `jumpToUnread`, boundary/intersection/read/jump/reset/mirror/cancel effects | Owns boundary, lookup, result, busy/error, offscreen ID and jump state. Reads log/follow state, changes anchor, position and follow mode, clears composer state on scope change | Awaits `onMessage`, local `showMessage` or `findUnreadMessage`. Uses `firstUnreadMessageId`, `isDocumentActive`, observer, frame, five document/window events, DOM focus/scroll/animation, `onRead`, `ChannelSettingsError`. CC:94–114,127–137,263–354,534–537 |
| An editable draft with mentions and a quoted reply | `clearReply`, `updateDraft`, `updateComposer`, `selectMention`, `replyToMessage`, search/candidate memos, mirror/clear/load effects, textarea and suggestion handlers | Owns scoped draft, input/form, selection, index, composing flag and mirrors. Reads or changes edit draft, reads lookup/access state, cancels lookup | Profile page `load()` on search/navigation, caret frame, textarea/IME events. Calls `mentionQuery`, `matchingMentionUsers`, `memberName`, `editMentions`, `useProfileDirectory`, `messageRemoved`, suggestions component and form `requestSubmit`. CC:177–225,242–262,509–513,626–687 |
| Files selected by picker, drop or paste, with size/count feedback | Limits effect, `setFileError`, `addFiles`, `removeFile`, retry and input handlers | Owns limits, retry counter, chooser and file-error map. Reads/writes draft files, checks edit and send access | `attachments.limits(signal)` promise, browser input/clipboard/drop. Calls `crypto.randomUUID`, `fileSize`, translation and action components. CC:116–118,226–228,355–364,412–425,503–508,525–530,592–596,619–625,648–656 |
| Submission, preparation progress, cancellation, recovery and discard | `send`, `submitDraft`, nested `cancel`/`progress`, `setFailedSend`, identity effect, retry/discard buttons | Owns failed snapshots, preparation map and identity controller. Reads draft, edit, IME and mirrors. Clears/restores draft and selection, clears file error, cancels unread seek, enables follow | Awaits `onSend`; calls `onDiscardSend`, abort, DOM focus or local `saveEdit`. CC:115–122,229–241,365–369,454–502,597–618,688–691 |
| Edit an authored message or confirm an allowed delete, with focus recovery | `beginEdit`, `cancelEdit`, `saveEdit`, `closeDeleteDialog`, context/removal effects, confirm handler | Owns edit and delete snapshots and triggers. Shares composer draft/selection, reads IME, input and log | Awaits `onEditMessage`; confirm returns `onDeleteMessage` promise to `ChannelConfirmDialog`. Delete close schedules a frame. Calls `messageRemoved`, DOM connectivity/focus. CC:85–87,171–176,426–453,514–523,570–574,737–739,796–803 |

## 4. Lifetimes

| Resource and holder | Normal completion | Error | Cancellation or supersession | Owner drop |
|---|---|---|---|---|
| Calendar timeout and two listeners, effect-local view and timer | Timeout fires and `refresh` replaces it | not found | Refresh clears prior timeout; dependency cleanup removes listeners | Same cleanup CC:62–84 |
| Divider intersection subscription, local observer | Observes while divider is mounted | not found | Effect disconnect | Disconnect CC:128–137 |
| Arrival and target-highlight animations, returned handles unretained | Browser animations have finite durations | not found | not found | Explicit cancellation not found CC:162–168,292–295 |
| Read frame and five event subscriptions, local frame/doc/view | Frame fires once; listeners remain for effect lifetime | not found | Cancel frame, unsubscribe with matching capture options | Same cleanup CC:272–288 |
| Unread visibility listener and lookup controller | Listener lives to cleanup. Matching lookup clears controller and busy in `finally` | Same `finally` after publishing error | `cancelUnreadLookup` aborts, clears state and ID jump. Hidden document invokes it | Cleanup removes listener and aborts current controller CC:301–307,322–353 |
| Ordinary jump request and token | Loader settles; layout clears displayed target when found. Token stays in ref | Matching catch clears target and reports failure | Scope reset, unread seek or next ordinary jump replaces token. Loader abort not found | Explicit abort not found CC:289–300,309–341 |
| Restore frame and resize subscription | Frame fires once. Resize subscription follows dimensions | not found | Cancel frame or disconnect observer | Same cleanups CC:392–411 |
| Attachment limits request and local controller | Promise stores limits if live | Rejection becomes `null` if live | Effect aborts request and suppresses late result | Same cleanup CC:355–364 |
| Identity controller and send promise | Identity controller spans sends. Submitted promise settles | Catch records failure or restores/discards as applicable | Identity change aborts signal passed to `onSend` | Abort identity controller CC:365–369,464–501 |
| File preparation controller, cancel closure and progress entry | `finally` removes matching progress entry | Same `finally` | Button aborts file controller; entry removal follows settlement | Identity signal aborts. Direct abort of file controller on drop not found CC:468–483,499–501,597–604 |
| Selected `File` references in draft, submission and retry | Remove filters file. Send clears composer; successful settlement releases submission’s local references | Failed snapshot or restored draft retains files | Discard deletes retry; identity reset clears failures. Draft map has no scope eviction | Pane-owned references retire with hook state, subject to pending closures CC:88,233–243,367,423–424,459–500,503–505,612–616 |
| Profile-directory load, owned by hook | Hook exposes page/result state | Hook exposes `failed` and `load` | Local cancellation not found | Local release not found CC:206–221,642–646,674–678. `use-channel.ts:12,37` |
| Earlier/latest page requests | Supplied promises settle; captured earlier anchor is consumed by layout | Earlier clears only its matching anchor; latest catch is empty | Loader cancellation not found | not found CC:376–388,548–556,576–588 |
| Edit promise and delete confirmation promise | Matching edit success clears edit. Delete promise handed to dialog | Matching edit retains failed draft. Local delete rejection handler not found | Reset/removal can clear local target. Request abort not found | Request abort not found CC:172–176,442–452,570–574 |
| Deferred caret and delete-focus frames | Each frame fires once | not found | not found | not found CC:258–262,514–523 |
| DOM refs and saved button references | React attaches elements. Edit/delete state captures triggers for restoration | Disconnected trigger uses textarea or log | React detaches replaced elements; reset/drop clears target records | React detaches refs CC:85–90,124–126,138,171,432–441,514–523,626–651,764–772 |

Sockets, channels, permits, captures, leases and independently spawned worker tasks acquired in this file: **found none**. The attachment client and interaction session enter as props. `CC:40,53,742,783–788`

## 5. Joints

| Jobs meeting | Call, shared value or ordering |
|---|---|
| Display ↔ viewport ↔ unread | Rows publish message ID/sequence and the divider class. Anchoring queries ID, jumps query sequence and optionally verify ID, observer queries divider, arrival animation queries sequence. The log is the common root. CC:130–135,147–151,164–167,289–296,379–387,770–773 |
| Unread → read reporting | Boundary samples the personal cursor before `onRead` advances it. An identified unread jump, a controller or busy state suppresses reads. Divider selection can use a verified ID only while that ID is in the current messages. CC:100–114,263–269,328–341 |
| Viewport ↔ unread | Scroll updates follow and offset before `readVisible`. Earlier cancels lookup and captures anchor before paging. Its catch re-reads the anchor after the promise. Latest cancels lookup and clears anchor before loading or scrolling. CC:539–555,577–588 |
| Unread → viewport | Ordinary jump clears anchor and disables follow before loading. Lookup does so after finding a target. Target effect writes actual offset, turns off follow and clears jump. Restore avoids taking an anchor during lookup or jump. CC:289–297,311–336,376–388 |
| Display ↔ composer/edit/delete | History enables callbacks according to edit/load state. Rows further filter authorship/moderation and construct reply, mention, edit or delete arguments. Grouped-row effects locate the author through `authorMessageId`. CC:563–567,723–742,765–766,787–803 |
| Composer ↔ edit | Same textarea and mention replacement write either normal draft or unsaved edit. Edit mode suppresses file/reply UI, changes submit operation and handles Escape. Removal clears edit/delete together. CC:173–179,245–257,426–456,592,626–656,670–691 |
| Files ↔ composer ↔ send | File input/drop/paste mutate normal draft. Send snapshots it, clears text/files/selection/errors, then submits. While preparing or holding a failure, normal send is blocked. Retry uses its stored draft. CC:226–232,412–425,454–478,592–618,648–656 |
| Composer ↔ display ↔ delivery | Reply has both seq and ID. Projection checks authorization, removals and ID mismatch and can update preview text. Submit passes only reference fields. Unavailable reply failure discards prior retry and stores a draft without reply. CC:183–198,459–462,480–497,632–640,791–795 |
| Delivery → unread/viewport | Starting or retrying a submission cancels lookup and enables follow. Choosing reply also cancels lookup. CC:464–467,509–512,612 |
| Async completions ↔ later user actions | Ordinary jump catch rechecks token. Unread lookup rechecks abort and controller identity. Limits completion rechecks signal. Edit completion compares exact `saving` object. Send catch rereads identity/file signals, committed draft/scope and live IME. Final progress cleanup compares cancel closure. CC:320,331–341,360–361,448–451,471–475,484–500 |
| Deferred DOM callbacks ↔ later layout | Caret frame rereads `input.current`; scroll restore rereads `reading.current`; resize rereads follow; delete close checks saved trigger connectivity and rereads log fallback. CC:258–261,392–406,516–522 |
| Scope changes across jobs | Drafts/errors/preparations/failures are keyed by domain/user/room. Binding also resets edit/delete and unread boundary. Identity changes clear all failed sends and abort their identity signal. A room change by itself does neither. CC:86–88,100–119,172,182,300,365–374 |

## 6. Repeated shapes

| Locations | Common block and difference |
|---|---|
| CC:233–240 and CC:471–477 | Functional map update stores by scope or copies map, deletes key and returns copy. Failure removal checks presence. Preparation removal checks callback identity and insertion checks abort |
| CC:432–441 and CC:514–523 | Clear target, recover saved trigger, check connection, focus article then button, otherwise focus fallback. Edit runs immediately and falls back to input. Delete schedules a frame and falls back to log |
| CC:128–137 and CC:400–411 | Get DOM root, guard availability, create observer, observe, return disconnect. Intersection watches divider and writes state. Resize watches log/content and writes scroll |
| CC:76–83, CC:274–287 and CC:343–352 | Register surface events and remove matching listeners in effect cleanup. Calendar also clears timeout, read reporting cancels frame, unread cleanup aborts lookup |
| CC:289–298 and CC:379–388 | Resolve saved scoped target against rendered DOM, reposition log, store resulting offset, clear pending record. Jump centers/focuses/highlights. Anchor restoration applies a measured pixel delta |
| CC:312–320 and CC:326–341 | Clear previous navigation state, install request identity, await loader, condition later writes on request state. Ordinary jump uses object equality on error. Unread seek uses abort signal and controller equality |
| CC:412–420 and CC:442–451,454–462 | User operation checks capability/current content before mutating composer state or dispatching. File validation emits a specific error. Save records a pending edit. Send clears and snapshots the draft |
| CC:548–557 and CC:576–589 | History action checks availability, cancels lookup, changes anchor/follow state and can call a parent loader. Earlier preserves row position. Latest clears anchor and may scroll locally |

## 7. Guards, fallbacks and numbers

| Kind | Count and basis |
|---|---|
| Early exits | **35** bare `return` statements across the file. **28** are guard/validation exits counting ordinary non-Enter at CC:682; seven finish a handled branch at CC:324,388,456,672,673,679,681. Assertions declaring a state impossible: **found none**. Value-returning updater guards are separate, e.g. CC:192,236,473 |
| Caught and ignored errors | **1** unconditional empty catch, latest-history load CC:583. **4** other catch sites conditionally publish no failure for a stale/aborted request or replaced anchor CC:320,338–339,485,554–555. Limits rejection becomes state CC:360–361; failed edit uses a guarded updater CC:450–451 |
| Retries | **0** automatic retry loops. **3** explicit retry operations: submit stored draft, reload limits, reload mention directory. Directory reload has pointer and keyboard entry points CC:611–612,625,642–645,674–677 |
| Timers and deadlines | **1** rescheduling timeout, next local midnight CC:73–74. **4** frame requests CC:261,274,397,517. **2** finite animation sites CC:166–167,294. Request deadlines: **found none** |
| Queue and count limits | Queue capacity: **found none**. **4** input ceilings: mentions, text code points, attachments per message, bytes per file CC:201,223–224,414–419. Candidate-index bounds and row-grouping/scroll thresholds serve separate purposes CC:222,267,543,724 |
| Missing-value defaults | **20** `??` sites CC:103,106,108,157,177,179,188,206,227,243,252,268,428,487,559,648,729,734,766,779. **3** defaulted parameters CC:33,748. Additional explicit empty-text/name alternatives at CC:610,780,794; type-dependent error fallback at CC:339 |

| # | Site and case | Producer or source of the case |
|---:|---|---|
| 1 | CC:64–74. Hidden pane/document suspends midnight scheduling; focus/visibility refreshes the day/zone | Pane visibility `ChannelPage.tsx:398,854`; browser visibility/focus CC:77–78 |
| 2 | CC:102–109. Mismatched visit has no `after`; empty window uses seq zero; incomplete history may require lookup | Boundary CC:100,111–114; parent supplies empty window, history and finder `ChannelPage.tsx:840,844–847` |
| 3 | CC:111–114. Preserve divider while hidden in same scope/binding | `onRead` can advance cursor CC:268–269; parent returns cursor `ChannelPage.tsx:847` |
| 4 | CC:131–136. Missing/offscreen divider changes eligibility of unread action | Conditional divider CC:771, log and observer CC:130–135 |
| 5 | CC:160–167. Animate only new sequences after a ready, followed latest window and nonzero duration | Previous baseline CC:155–158, paging/follow changes CC:542–553, duration helper CC:162 |
| 6 | CC:173–176. Message removal retires open edit/delete | History projection `session.ts:1263–1272`; removal predicate `types.ts:137` |
| 7 | CC:185–197. Drop reply for denied read, removed sequence or another ID at that sequence | Permission `ChannelPage.tsx:842`; changes `session.ts:1270`; quoted ID CC:793–795. Concrete producer of same-seq/different-ID pair: found none |
| 8 | CC:201–204. Suppress mention query at **64** marks, inside an existing mark, while saving or composing | Inserted marks CC:256–257, saving CC:444–445, IME CC:663; `core-limits.ts:22` |
| 9 | CC:213–222. Missing search yields no candidates; mismatched versions clear avatar; active index is clamped | Search gate CC:202–207, directory IDs `use-channel.ts:37`, local users/profiles CC:214–219 |
| 10 | CC:223–224. Text over **2,000 Unicode code points** blocks normal send and edit | Textarea CC:657, mention insertion CC:254–257, existing message CC:428; `core-limits.ts:20` |
| 11 | CC:265–269. Report read only at active, visible, latest, unobscured log within **4 px** of bottom | Scroll CC:539–545, modal CC:570–574, loader/availability `ChannelPage.tsx:843–844`, document events CC:275–279 |
| 12 | CC:268–269. Empty latest window uses `history.emptyThrough`; absent sequence suppresses acknowledgment | Empty messages and history inputs `ChannelPage.tsx:840,844`; local creator of `emptyThrough`: found none |
| 13 | CC:290–297. Jump waits for visible, matching rendered target; ID-bearing jump also checks ID | Ordinary request CC:314–315, verified request CC:333–336, row attributes CC:772 |
| 14 | CC:317–320. Without loader, missing committed seq throws; superseded failure cannot clear newer jump | Message mirror CC:309–310, request replacement CC:300,315,327; preview omits loader `ChannelGuidePreview.tsx:335–339` |
| 15 | CC:323–332. Local unread target bypasses finder; missing finder/cursor, hidden/unavailable or aborted seek stops work | Conditional finder `ChannelPage.tsx:846`, cursor CC:100–102, abort CC:302,351 |
| 16 | CC:333–341. Cache search extent, publish live errors only, release only matching controller | Controller install CC:328 and cancellation CC:301–306. Concrete non-`Error` rejection producer for `"operation_failed"`: found none |
| 17 | CC:355–364. No room skips limits; disabled attachments skip request; failed limits yield retry UI | Capability `ChannelPage.tsx:843`, module/schema read `attachments.ts:131–132`, retry CC:621–625 |
| 18 | CC:377–398. Pending history retains anchor; missing row leaves offset unadjusted; otherwise restore followed bottom or saved offset | Earlier click CC:549–554, scope reset CC:370–374, rendered row IDs CC:772 |
| 19 | CC:413–417. Reject selection without capability/limits/send access or above attachment-count maximum | Caller access `ChannelPage.tsx:842–843`, picker/drop/paste CC:526–529,648,656, limits `attachments.ts:13,132` |
| 20 | CC:418–421. Any oversized file rejects the whole incoming batch | Browser `File` inputs CC:529,648,656; maximum `attachments.ts:13,132` |
| 21 | CC:427–451. Guard edit against save/IME, unavailable service, long or empty content; settle only matching edit | Begin/save CC:428,444–445, replacement/reset CC:172–175, textarea CC:657,663 |
| 22 | CC:456–462. Route edit submit separately; block empty, overlong, unauthorized, busy, failed or composing normal send | Working/failure CC:229–232, draft CC:177–179, IME CC:663, access `ChannelPage.tsx:842` |
| 23 | CC:469–478. Only files receive a preparation controller; obsolete progress cannot delete a newer entry | `addFiles` CC:423–424, per-submission cancel closure CC:469–471, progress supplied CC:483 |
| 24 | CC:485–492. Identity abort suppresses failure; cancelled preparation restores only into an empty draft outside active composition for that scope | Identity cleanup CC:368, cancel CC:470,604, mirrors CC:182, typing/IME CC:657–667 |
| 25 | CC:493–497. Unavailable reply drops its reference for retry; other failure retains submitted draft | Reply creation CC:791–795. `message_unavailable` exists at `session.ts:1697,1733`; propagation from those throws through this `onSend` call: found none |
| 26 | CC:542–545. Stay following during content growth or within **60 px** of bottom | Browser scroll handler stores actual offset CC:539–545; resize following writes scroll CC:405–409 |
| 27 | CC:558–561. Empty settled room shows room start; empty loading room shows loading; absent entry defaults to `{kind:"entry"}` for no room | Parent defaults messages and supplies loading `ChannelPage.tsx:840,844`; optional entry CC:36 |
| 28 | CC:666–685. Ignore late IME end, composing/default-prevented key and legacy code **229**; touch keyboard changes plain Enter behavior | Blur/start/end CC:659–669; browser event and media-query values CC:670–685 |
| 29 | CC:720–725. Group only consecutive same-author rows on same day, outside unread/reply boundary, with elapsed time **≥0 and <120,000 ms** | Previous/current messages in map CC:717–724, unread ID CC:105–106, reply reference CC:791–795 |
| 30 | CC:726–739,777–795. Archived authors lose live mention lookup; absent reply name/text gets user/attachment copy; deleted reply gets separate rendering; actions depend on authorship/moderation | Message schema `protocol.ts:257`, row policy CC:726–739, caller capabilities `ChannelPage.tsx:848–850`. Local archived-message producer: found none |

**Could not establish.** The file does not show when parent requests settle, whether loaders without a signal are cancelled on drop, or a terminal path for a successful ordinary jump whose row never appears. It also does not establish browser event ordering during detached-window closure or whether an unretained animation or focus frame completes after removal. These are source-level limits of the map. `CC:289–321,514–522,548–556,664–668`