# `ChannelRoomPage` responsibility map

## 1. Size

**863 physical production lines. Inline test module: found none, 0 lines.** `ChannelRoomPage` occupies 762 lines, from its declaration through its closing brace. Its production caller supplies the channel session, navigation, layout and App control. A second caller supplies a preview controller. ChannelPage.tsx:102 · ChannelPage.tsx:96 · ChannelRoomPreview.tsx:681

The size table assigns each physical line once. A line serving several controls is counted with its enclosing block. Section 5 records the crossings. Bare line numbers after a filename refer to that file throughout the map.

| Job | Lines | Source allocation, inclusive |
|---|---:|---|
| Supply the live page | 18 | ChannelPage.tsx:82–99 |
| Browse, select and order rooms | 101 | ChannelPage.tsx:121–125, 144, 165, 228–256, 330–334, 442–445, 656–668, 672–699, 739–744, 755–761, 767–768 |
| Arrange the workspace, drawers and room tool | 166 | ChannelPage.tsx:68–80, 150–164, 169–172, 266–270, 328–329, 344–405, 446–458, 531–558, 587, 639–642, 765–766, 769, 821–823, 829–836, 859–863 |
| Create, manage and remove rooms | 43 | ChannelPage.tsx:145–149, 166–168, 257–264, 618–638, 669–671, 762–764 |
| Start sharing from the site overview | 46 | ChannelPage.tsx:120, 135, 143, 272–304, 745–754 |
| Choose and start a source | 50 | ChannelPage.tsx:112–119, 126–134, 136–142, 467–468, 563–567, 584–586, 592–604, 770–772 |
| View, control and stop pictures and watches | 224 | ChannelPage.tsx:173–224, 305–327, 335–343, 408–409, 459–466, 469–521, 710–738, 773–820 |
| Join, hear and browse voice | 38 | ChannelPage.tsx:225–227, 410–416, 419–436, 583, 824–828, 855–858 |
| Use site, identity, personal and status controls | 87 | ChannelPage.tsx:102–111, 265, 271, 417–418, 437–441, 522–530, 559–562, 568–582, 588–591, 605–617, 643–655, 700–709 |
| See room presence, enter and converse | 20 | ChannelPage.tsx:406–407, 837–854 |
| Imports, separators and component comment | 70 | ChannelPage.tsx:1–67, 81, 100–101 |

Function spans include nested functions, JSX and the signature. Anonymous callbacks count. The tenth position is tied, with the earlier declaration listed first.

| Rank | Function | Lines | Location |
|---:|---|---:|---|
| 1 | `ChannelRoomPage` | 762 | ChannelPage.tsx:102–863 |
| 2 | Publication → screen stage descriptor | 43 | ChannelPage.tsx:773–815 |
| 3 | Activity → watch stage descriptor | 38 | ChannelPage.tsx:484–521 |
| 4 | `prepareShare` | 24 | ChannelPage.tsx:281–304 |
| 5 | Other-room source → activity row | 21 | ChannelPage.tsx:717–737 |
| 6 | `ChannelPage` | 18 | ChannelPage.tsx:82–99 |
| 7 | Quick-start creation work passed to `run` | 13 | ChannelPage.tsx:290–302 |
| 8 | Drawer focus effect | 13 | ChannelPage.tsx:446–458 |
| 9 | Availability group → heading and room rows | 13 | ChannelPage.tsx:677–689 |
| 10 | `workspaceLayout` | 11 | ChannelPage.tsx:70–80. Settings `onDelete` also spans 11 at 624–634. |

## 2. State

**Reading the tables.** Creation is at the cited declaration. React retires each hook slot when its component unmounts. The writer column also identifies earlier replacement, clearing or detachment. `R` counts distinct functions in the component that directly read the named binding, including render, dependency expressions and JSX handoffs. It excludes type references, setter calls, initializer writes and indirect reads through derived values. Reads of a functional updater’s `previous` argument are identified separately. `SHARED` marks writes originating in multiple jobs, including callbacks handed to another control.

| Hook state or ref | Fact held | Writers and earlier retirement | R | Declaration |
|---|---|---|---:|---|
| `lastAppPort` | Last defined App port used by diagnostics | Render replaces on a changed, defined port at 111. Disconnect retains it. | 1 | ChannelPage.tsx:110 |
| `pickerRoom` **SHARED** | Room whose share picker should open | `selectRoom` clears 123, mismatch effect clears 136, `prepareShare` and its creation work set 286/295, picker acknowledgement clears 586, interrupted-create `onCreated` sets 638 | 2 | ChannelPage.tsx:112 |
| `appWatchId` **SHARED** | Activity selected for an App watch dialog | Tile `onAppWatch` sets 499, dialog close clears 604. An absent activity suppresses the dialog at 603 without clearing the ID. | 1 | ChannelPage.tsx:113 |
| `watchSource` | Dialog target `roomId`, optional `replacingActivityId`, optional `onOtherSources` continuation | `openWatchSource` writes all three 117–119, window `open` writes the IDs 127–130, mismatch effect and dialog close clear 140/602 | 1 | ChannelPage.tsx:114 |
| `preparingShare` **SHARED** | Identity of the quick-start creation in flight | `prepareShare` installs/clears 289/303, `selectRoom` clears 123, selection effect clears 135, unmount cleanup clears 143 | 2 | ChannelPage.tsx:120 |
| `removalRoom` | `{id,name}` captured for a deletion and its error label | `onDelete` sets 625–626, success clears 631. Failure retains it. | 1 | ChannelPage.tsx:146 |
| `roomListFolded` | User’s saved fold preference | Preference initializer, `toggleRoomList` updates and saves 356–358 | 2 | ChannelPage.tsx:161 |
| `companionChoice` **SHARED** | Explicit `chat`, `people`, `none`, or initially unspecified | `openRoomChat` selects chat 333, pane effect transfers/clears choice 363/367, `toggleCompanion` toggles 391/393 | 2 | ChannelPage.tsx:162 |
| `toolTriggerHome`, `stageLayoutHome` | Mounted desktop trigger and stage-layout host nodes | React uses their setters as callback refs at 536/552, passing null on detach | 1 each | ChannelPage.tsx:163–164 |
| `siteHome` | Site overview button available for focus restoration | React attaches/detaches at 646, management effect reads `.current` at 261 | 2 | ChannelPage.tsx:165 |
| `managedRoomId` **SHARED** | Room requested for settings | Invitation 549 and directory/overview `onManage` 688/758 set it. `closeRoomSettings` 168, lost-access effect 260 and matching delete success 632 clear it. | 4 | ChannelPage.tsx:166 |
| `newRoom` **SHARED** | Closed, initial room name, or interrupted creation | Quick-start catch 300, create controls 671/764, dialog close 638 | 2 | ChannelPage.tsx:167 |
| `previousDrawer` | Prior `mobilePane`, initially `room` | Focus effect reads old value before replacing it at 447–448 | 1 | ChannelPage.tsx:169 |
| `toolSurface` | `open`, owning `document`, optional `mode` | Site/session layout effect resets 171. `ChannelRoomTool` receives setter 834 and reports mode/open/document. | 2 | ChannelPage.tsx:170 · ChannelRoomTool.tsx:12,38,97 |
| `couchSlot`, `voiceSlot` | Home DOM nodes for movable couch and voice content | React attaches/detaches at 859/583. Both ref objects go to the room tool at 836. | 1 each | ChannelPage.tsx:172 |
| `conversationSlot` | Currently applicable home DOM node for conversation | `mainConversationHome` and `sideConversationHome` assign node or null according to `chatInPanel`, 406–407, 821/830 | 1 | ChannelPage.tsx:172 |
| `sourceView` | Previous source facts, focus and waiting tiles. Fields below. | Render writes at 180/222, `setSourceView` updates focus 181, `closeWaiting` filters waiting 185 | 4 direct, plus 2 updater callbacks | ChannelPage.tsx:173–185 |
| `previousOwnedScreens` | Prior owned IDs. Initially screen IDs, subsequently screens **and watches**. | Owned-source effect tests the old set at 340, replaces it at 341 | 1 | ChannelPage.tsx:224 |
| `voiceFocus` | Room directed to the voice dock | Join success sets 416, dock browse sets 858. Initial empty string. | 1 | ChannelPage.tsx:225 |
| `orderingRooms` | Directory edit mode | Site/user effect resets 236, edit/done click toggles 668 | 3 | ChannelPage.tsx:233 |
| `draggedRoom` | Drag origin `{id,available}` | Row drag sets 685. Site/user change, invalid origin, mode toggle, drag end and drop clear at 236/238/668/685/686. | 3 | ChannelPage.tsx:234 |
| `orderAnnouncement` | Accessible text for the last successful move | `reorderRoom` sets 242, site/user and mode changes clear 236/668 | 1 | ChannelPage.tsx:235 |
| `knownSelection` | Previously listed `{siteId,roomId}`, or null | Selection effect reads previous, then replaces or clears 253–255 | 1 | ChannelPage.tsx:250 |
| `chatPanel` | Chat-panel DOM node | React attaches/detaches at 830, layout effect reads it at 380 | 2 | ChannelPage.tsx:378 |
| `voiceRendering` | Publication ID → `{stream,state}` | `reportVoiceRendering` updater sets or deletes the matching entry 421–430. `ChannelAudio` sends the undefined-state signal. | 1 direct, plus 1 updater | ChannelPage.tsx:420 · ChannelMedia.tsx:808,818 |
| `voiceContext` | Shared `VoicePlaybackContext` object for the room page’s audio outputs | Lazy initializer only. Each audio child receives it at 826. Its internal context, output count and detach handle belong to the class. | 1 | ChannelPage.tsx:436 · viewer-audio.ts:12–32 |
| Unnamed `useReducer` value | Revision used to rerender after an HLS capability result | Starts at 0, reducer increments on `refreshPeerSupport` at 481. Render discards the value. | 0 direct, 1 reducer input | ChannelPage.tsx:478 |

| `sourceView` field | Fact, writes and retirement | Direct field readers |
|---|---|---|
| `focus.{roomId,focusedId}` | Initially null. Cleared for a different selected room, replaced by `setSourceView`, carried or retargeted to successor at 222. `focusedId` itself may be null. | 1, render. ChannelPage.tsx:174,180–181,220–222,327 |
| `snapshot`, `sessionId` | Snapshot reference and session used for comparison with current props. Initialized together and advanced together. | 1 each, render. ChannelPage.tsx:175,179,187–193,222 |
| `ownedPreviews` | Prior owned screen publications, including previously owned entries still present in the same session. Recomputed and replaced. | 3, render and filters at 190/207. ChannelPage.tsx:176,190–193,207,222 |
| `waitingWatches` | Prior `waitingWatchPages` reference. Initialized from channel and replaced when reconciliation runs. | 2, render and old-watch filter. ChannelPage.tsx:177,192,208,222 |
| `waiting` | Retained tiles. Each stores `kind`, `id`, `userId`, `roomId`, `roomName`, `name`, `title`, `avatar`. Reconciliation filters, appends, or resets on session change. `closeWaiting` removes by ID. `hidden` and `onClose` are added for rendering. | 1 direct render and 1 updater reading `previous.waiting`. ChannelPage.tsx:178,185,202–222,323,815 |

| Other state boundary | Fields, owner, writers and readers |
|---|---|
| Component inputs | `channel` 49 direct readers, `selected` 5, `onSelect` 3, `restoreRoom` 1, `layout` 2, `offerLayout` 1, `onLayoutChange` 2, `appControl` 1, `previewOptions` 1. Callers supply and replace props. `ChannelController` combines `ChannelView` and `ChannelActions`. ChannelPage.tsx:96–107 · ChannelRoomPreview.tsx:681 · types.ts:293 |
| Outer component | `selected` starts from `selectedRoom`, written by hash `restore` and the setter passed twice to the child. `layout` starts from preferences, written and saved by `changeLayout`. Both bindings have one direct reader, outer render. ChannelPage.tsx:82–98 |
| Hook-owned view state | `mobilePane` is read by 4 functions. Writers via `setMobilePane` are `selectRoom`, `showSource`, `toggleRoomList`, pane synchronization and `toggleCompanion`. `theaterMode` is read by 2 and handed to the stage. `openRoomChat` turns it off. `workspace` contains `phone`, `chatInBar`, `roomListFits`, `picturesFitWithChat`, `picturesFitWithRoomList`, produced by `workspaceLayout` from observed width. `rooms`/`moveRoom` come from `useRoomOrder`, `voiceStreams` from `useVoicePlayback`. ChannelPage.tsx:70–79,121–125,151,228–242,328–369,390–395,419,773 |
| Hook-owned action state | `roomRemoval` 2 direct readers, `quickStart` 2, `voiceJoin` 2, `shareStart` 3, `sourceAction` 9, `stopped` 4. The first four expose `error/run/clearError`. The last two expose `errors/run/clearError`, with `{code,label?,retry}` per failure. The hook writes results and retires them by owner or row. ChannelPage.tsx:145,280,413,460–476 · use-settings-action.ts:15–35,38–77 |
| Locals across iterations | Reconciliation’s `waiting` array accumulates across `for (const source of viewed)` and enters state at 222. `viewed`, `old`, `state`, `sameSession`, `sessionId` and `successorOf` remain fixed for that pass. `renderingBySpeaker` accumulates across `for (const publication of voiceStreams)` and goes to the dock at 858. `voiceStreams`, `streams` and `voiceRendering` supply that pass. Both loops are synchronous. ChannelPage.tsx:187–222,431–435,858 |
| Locals across awaits | `operation` identifies one quick start across both awaits. Its callback retains `simpleShareKey`, `creationPolicy`, `channel`, `t` and the selection/setter callbacks. `deleting.{id,name}` and `deleteData` are captured for deletion, `signal` goes to the request, `result.dataRemoved` is read after it. `current` in the success updater is the then-current managed ID. ChannelPage.tsx:289–303,624–633 |

**Effects.** Each row is one effect instance per mounted owner. React replaces it on a listed dependency change and retires it on unmount. “Found none” means there is no returned cleanup.

| Effect | What it synchronizes | Declared dependencies | Cleanup |
|---|---|---|---|
| ChannelPage.tsx:90–94 | Browser hash → outer selection | `[]` | Remove `hashchange` listener |
| ChannelPage.tsx:126–134 | Window picker event → room selection then replacement dialog | `selectRoom` | Remove `piik-watch-source-picker` listener |
| ChannelPage.tsx:135 | Selected room → invalidate quick-start token | `selected` | found none |
| ChannelPage.tsx:136 | Picker target → clear if different from selection | `selected,pickerRoom` | found none |
| ChannelPage.tsx:137–142 | Room change → cancel an uncommitted watch selection and close dialog | `selected,watchRoomId,watchCommitting,channel.cancelScreenSelection` | found none |
| ChannelPage.tsx:143 | Mount lifetime → invalidate quick-start token on exit | `[]` | Clear ref |
| ChannelPage.tsx:153–158 | Surface document → `data-living-room` root attribute | `ownerDocument` | Remove attribute from captured root |
| ChannelPage.tsx:171 | Site/session → closed room-tool surface | `state?.channel.id,sessionId` | found none |
| ChannelPage.tsx:236 | Site/user → reset directory edit state | `state?.channel.id,self?.id` | found none |
| ChannelPage.tsx:238 | Invalidated drag origin → clear drag | `activeDrag,draggedRoom` | found none |
| ChannelPage.tsx:251–256 | Listed selection disappearing on same site → overview | Site ID, room ID, `selected,selectRoom` | found none |
| ChannelPage.tsx:258–264 | Managed room/access disappearing → close settings and conditionally focus home | Site ID, `managedRoomId`, managed room ID | found none |
| ChannelPage.tsx:338–343 | Newly owned source in this room → stage focus | `roomId`, comma-joined mine IDs, comma-joined watch IDs | found none |
| ChannelPage.tsx:360–369 | Width and picture changes → reconcile mobile pane and desktop companion | `roomListForced,phone,mobilePane,companionChoice,chatHasToggle,setMobilePane` | found none |
| ChannelPage.tsx:379–388 | Phone chat height → panel CSS property | `phone,chatAside` | Disconnect observer. Explicit property removal: found none. |
| ChannelPage.tsx:400–404 | Visible detached conversation → controller’s room/document registration | `roomId,conversationHidden,roomToolOpen,toolSurface.document,setConversationPopout` | Register null for captured room |
| ChannelPage.tsx:442–445 | Selected room/readability/availability → controller browse | Site ID, `roomId`, `can(room,"read")`, `room?.available` | found none |
| ChannelPage.tsx:446–458 | Pane transition → drawer target or restored trigger focus | `mobilePane` | found none |
| ChannelPage.tsx:480–482 | Need for peer HLS probe → rerender on success | `inspectHls` | found none |

## 3. Jobs

The ranges in section 1 include the inline predicates, mapping callbacks and JSX handlers for each job. The table names the operations, waits and external handoffs. Explicit `await` occurs at only three sites, 290, 292 and 628. Channel receives, timer waits and polling loops in this file: found none.

| What the person or caller gets | Functions and controls | State owned and touched | Waits and calls outside the file |
|---|---|---|---|
| Live page with App connection | `ChannelPage`, `changeLayout`, `restore`, `onConnected` | Owns outer selection/layout, passes them to room page | Hash event, `selectedRoom`, preferences, `useClientNavigationTarget`, `useChannel`, `AppConnectionButton`, `channel.activateApp`. ChannelPage.tsx:82–98 |
| Directory, overview and room navigation | `selectRoom`, `reorderRoom`, `openRoomChat`, browse/selection/drag effects, grouped row `onDrag/onEnd/onDrop/onMove/onSelect/onManage`, overview and unlisted entry | Owns known selection, edit/drag/announcement, site-home ref. Touches quick-start token, picker, focus, theater, companion, mobile pane and managed room. | `useRoomOrder`, `roomAvailabilityGroups`, `moveRoom`, `composeDocumentTitle/usePageTitle`, `channel.browse`, `roomHasUnread`, site and room entry/list components. Drag/drop, keyboard moves and selection are event-driven. ChannelPage.tsx:121–125,228–256,330–334,442–445,656–695,739–758 |
| Responsive room, drawer and detached-tool controls | `workspaceLayout`, `chooseInitialLayout`, `roomListTrigger`, `toggleRoomList`, `toggleCompanion`, `rememberHeight`, pane/focus/popout effects. Heading, navigation toggles, people pane, tool and slot hosts. | Owns fold, companion, previous drawer, surface, host nodes and chat panel. Consumes selection, pictures, room access, voice and conversation content. | Width hook, preferences, `useRoomPane`, `useTheaterMode`, DOM focus, one animation frame, `ResizeObserver`, `setConversationPopout`, `ChannelRoomTool`, `ChannelPeople`, interface controls. ChannelPage.tsx:70–79,150–172,266–270,344–405,446–458,531–558,830–836 |
| Create, invite, configure and delete a room | `closeRoomSettings`, lost-room focus effect, invitation/manage callbacks, create and settings dialogs, `onDelete`, success and `onCreated` | Owns managed ID, create dialog, deletion snapshot/action. Uses home focus, selected room, quick-share key and picker. | Permission/policy helpers, dialogs, `roomRemoval.run`, `await channel.deleteRoom(...,signal)`, `rememberSimpleShareRoom`. ChannelPage.tsx:145–149,166–168,257–264,549,618–638,669–671,762–764 |
| One-click sharing from the overview | `prepareShare` and its async `quickStart.run` callback, quick-start button/status | Owns operation token and quick-start error. Reads remembered room and existing shares. Writes selection, picker or interrupted-create dialog. | `readSimpleShareRoom`, `simpleShareRoom`, `roomDraft/roomSettings`, `await channel.createRoom`, `rememberSimpleShareRoom`, `await quickStart.run`. ChannelPage.tsx:272–304,745–754 |
| Choose a screen/watch source, replace it, or preview an embed | `openWatchSource`, window `open`, mismatch effects, `stopOwnShare`, dialog close/cancel callbacks and split share control | Owns picker request, watch dialogs, share-start result. Uses stage ownership/actions, selection, connection and availability. | Window event, `sourceSelectionCommitting`, `cancelScreenSelection`, `watchEmbedPreparation`, `cancelWatchPage`, `ChannelShareControl`, `WatchSourceDialog`, `WatchEmbedPreview`. ChannelPage.tsx:112–142,467–468,563–586,592–604 |
| Watch, focus, adjust, leave or stop ongoing sources | `setSourceView`, `closeWaiting`, `successorOf`/`names`, `ownsWatch`, `sharesIn`, `showSource`, `watchTitle`, `watchAction`, `attemptPicture`, `stopScreen/stopWatch`, screen/watch/waiting descriptor builders and other-room rows | Owns source history, previous ownership, keyed results and HLS revision. Reads rooms, permissions, theater/layout, profile names and picker actions. Writes App dialog ID. | `ChannelStage`, presentation/audience/URL helpers, HLS probe promise, channel receive-stage, watch/join/leave/resume/playback/focus/stop/retry/pause, buffer, source audio/microphone, presentation and input-policy/decision/simultaneous/shortcut actions. ChannelPage.tsx:173–224,305–343,459–521,710–738,773–820 |
| Join voice, hear speakers and browse their room | `onJoin`, join success, `reportVoiceRendering`, speaker loop, `ChannelAudio` mapping, dock `onBrowse` | Owns voice focus, join result, stream/rendering map, shared playback-context object. Uses layout density, selected room and room navigation. | `resolveVoiceDockControls`, `useVoicePlayback`, `voiceJoin.run(channel.joinVoice)`, `ChannelJoinVoice`, `ChannelAudio`, `ChannelVoiceDock`. Playback reports arrive by callback. ChannelPage.tsx:225–227,410–436,824–828,855–858 |
| Identity, personal settings, diagnostics and failure notices | `busy`, `nameOfRoom`, `nameOfUser`, profile save, maintenance renderer, retry/dismiss and reconnect controls | Owns last App port. Reads controller pending/errors, stop/removal outcomes, selected room, directory compactness and App control. | Copy/name/diagnosis helpers, profile editor, playback-device, feedback and forwarding settings, header/diagnostics, host cleanup, site settings/entry, `updateProfile`, `clearError`, `reconnect`. ChannelPage.tsx:109–111,271,417–418,437–441,522–530,559–577,605–621,643–652,703–709 |
| Room presence, admission, chat and history | `mainConversationHome`, `sideConversationHome`, edit-message adapter, couch, room entry and conversation | Writes conversation home. Reads tool surface, layout visibility, room authorization, history, profiles and interaction session. | `roomPeople`, `ChannelCouch`, `ChannelRoomEntry`, `ChannelConversation`, profile queries, load history/latest/message, find unread, mark read, edit/delete/send/discard send. Child receives busy/history and capability facts. ChannelPage.tsx:398–407,821,830,836–854 |

## 4. Lifetimes

`not found` denotes a release path absent from the inspected owner. The effect table above supplies dependency-change and unmount behavior for each registration.

| Acquired resource and holder | Normal release | Error | Cancellation | Owner drop |
|---|---|---|---|---|
| Hash listener in `ChannelPage`, picker listener in room page | Effect cleanup 93/133 | not found | Remove on effect cleanup | Same cleanup. ChannelPage.tsx:90–94,126–134 |
| Root attribute on captured `root` | Remove 157 | not found | Dependency cleanup | Remove. ChannelPage.tsx:153–158 |
| Next-frame focus callback, handle discarded | Browser runs callback 268–269 | not found | not found | not found. ChannelPage.tsx:266–270 |
| Chat `ResizeObserver` over captured `panel` | Disconnect 387 | not found | Dependency cleanup | Disconnect. CSS value stays on the node. ChannelPage.tsx:379–388 |
| Conversation-popout registration `(roomId,document)` | Register null 403 | not found | Dependency cleanup for old room/document | Register null. ChannelPage.tsx:399–404 |
| Quick-start token, `preparingShare.current` | Selection or final identity check clears 295/303 | After handled/reported error, final check 303 | Selection invalidates 123/135. Create call receives no abort signal at 292. | Clear 143. ChannelPage.tsx:120–143,281–304 |
| Four ordinary action lifetimes, `roomRemoval`, `quickStart`, `voiceJoin`, `shareStart` | Work settles. Hook keeps its controller for subsequent actions. | Hook records current failure | Hook aborts signal on owner change. Delete forwards it at 628. Quick create and voice join ignore the argument here. | Hook aborts. ChannelPage.tsx:145,280,413–416,468,627–632 · use-settings-action.ts:18–33 |
| Two keyed action lifetimes, `sourceAction`, `stopped` | Work settles, next attempt or dismissal clears its error | Current failure retains code, label and retry closure | Owner change invalidates token. Source-row removal prunes errors. Underlying work abort: not found. | Token invalidated. ChannelPage.tsx:460–476,608–613 · use-settings-action.ts:44–75 |
| Source selection and pending embed, held by controller, referenced by dialog state | Picker acknowledgement 586, close 602/604, preview cancel 595–597 | Cancellation rejection discarded 139 | Mismatch calls `cancelScreenSelection` unless committing 137–142 | Controller cancellation by page unmount: not found. ChannelPage.tsx:116,137–143,584–604 |
| Picture/watch subscription or pending join, held by controller | Leave/unwatch via tile, row or waiting close. Owner stop via keyed action. | Action error retained or receive/playback failure exposed | `closeWaiting` leaves player/waiting page or unwatches pending subscribed-screen request, then removes local tile | Explicit page-wide unsubscribe: not found. ChannelPage.tsx:182–185,464–476,509–519,730–735,814–820 |
| Peer HLS probe promise, module holds `probingHls` | Module `finally` clears promise, page dispatches revision | Same `finally`, empty rejection handler in page | not found | Page cleanup: not found. ChannelPage.tsx:478–482 · watch-media.ts:351–357 |
| Voice join and audio outputs | Join belongs to session. Audio elements keyed by session disappear when removed from `voiceStreams`. Rendering callback removes matching map entry. | Join result shown 413–416, blocked playback reported by child | Child reports undefined on cleanup. Page-level leave-on-cancel: not found. | Children unmount. Shared audio context closes on last graph release. ChannelPage.tsx:413–436,824–828 · ChannelMedia.tsx:795–818 · viewer-audio.ts:27–32,235–246 |
| DOM homes, room tool and dialogs | React detaches refs or unmounts conditionally/keyed children, including create/settings, picker, activity preview and tool | Managed room/access loss closes settings and can restore focus | Close handlers clear state, tool scope changes reset/rekey it | React detaches nodes and children. ChannelPage.tsx:163–172,258–264,536–552,592–604,622–638,830–859 |
| Delegated workspace, theater, voice-listener and navigation resources | Width hook observes workspace, theater hook registers open layer/body class, voice hook listens to stream/track changes, pane hook coordinates browser history | Page release on error: not found | Dependency/element changes belong to those hooks | Cleanup belongs to hooks. ChannelPage.tsx:121,151,328,419 · use-element-width.ts:25–38 · use-theater-mode.ts:5–13 · use-voice-playback.ts:54–64 · use-room-pane.ts:27–41 |
| Directly acquired socket, task handle, channel endpoint, timer, permit, capture or lease | found none | not found | not found | not found. Streams, input channels, remote controls and native shares arrive from `channel`. ChannelPage.tsx:144,308–315,793–813,824–827 |

## 5. Joints

| Where jobs meet | Observable dependency or ordering |
|---|---|
| Live page → navigation/layout/site controls | Read incoming target before `useChannel`; hash restores selection. Saved layout decides `full` fallback and whether to offer the initial choice. Connected App activation is handed back to the session. ChannelPage.tsx:83–98 |
| Directory, stage and picker → navigation | `selectRoom` invalidates quick start and picker before selecting, clearing stage focus and moving pane. `showSource` calls `onSelect`, sets a specific focus and moves pane. `openRoomChat` calls `selectRoom`, exits theater and selects chat. ChannelPage.tsx:122–125,330–337 |
| Session event → directory → picker | Event callback selects the room **before** setting replacement activity. Mismatch effect reads commit state before cancelling. Producer dispatches both IDs. ChannelPage.tsx:126–142 · session.ts:3595 |
| Quick start → directory, stage and create dialog | Reuse consults `sharesIn` before opening picker. New creation remembers the room before token recheck. After success or failure it rereads `.current` at 294/298, then again after `run` at 303. Navigation and unmount can invalidate it. Interrupted-dialog completion selects, remembers and requests the picker. ChannelPage.tsx:281–304,322,638 |
| Directory → management → notices | Invitation and both room lists open the same managed ID. Delete captures ID/name before awaiting. Success compares **current** managed ID before closing. Error placement compares deletion target with the currently managed room. Lost room returns focus through the site-home ref. ChannelPage.tsx:257–264,549,618–635,646,688,758 |
| Directory facts → other jobs | Ordered rooms and selection determine room title, browse, room name, access, availability, voice-room label, stage admission and settings eligibility. An absent formerly listed room can select overview; a different unknown ID gets unlisted entry. ChannelPage.tsx:227–257,417,442–445,490–492,739–741,774–792 |
| Session snapshot → stage history → controls | Compare prior/current site and session, retain prior owned previews, derive waiting rows from departed subscriptions, follow predecessor IDs, then commit focus and snapshot together. New ownership compares against the old ref **before** replacing it. Waiting close uses controller state before removing its row. ChannelPage.tsx:180–222,338–343 |
| Stage ↔ picker and error notices | Owned stage tiles and split dock share `shareStart`, `openWatchSource` and stop handlers. App-watch selects/focuses before opening its dialog. Stop failures surface outside the tile, while picture/watch/mic failures are looked up by action-prefixed ID. ChannelPage.tsx:460–476,497–519,563–586,603–613,723–735,780–807 |
| Stage → layout → conversation | Visible source count and focused ID drive theater, room-list forcing, default chat and couch compactness. Tool/pane/access combine into `conversationHidden`, DOM inertness and popout registration. Stage receives companion, theater and desktop layout node. ChannelPage.tsx:323–329,344–375,396–407,701,769–773,830–843 |
| Layout ↔ directory, tool and personal controls | Folded/forced/open are distinct. Forced mode writes pane history, voluntary fold persists a preference. The same room-list/chat controls move between header, sidebar and bar. Tool receives trigger and three home refs. `chatInPanel` selects which conversation ref callback can write. ChannelPage.tsx:346–369,405–407,531–559,580–589,662–665,821,830–836 |
| Voice ↔ navigation, tool and playback | Join success sets dock focus even if membership already moved the control. Dock browse sets voice focus before opening room chat. Speaker results are keyed by publication, validated against the current stream, then keyed by session for the dock. All outputs receive one context. ChannelPage.tsx:410–436,824–828,833–836,855–858 |
| Shared site and session services → controls | `busy` checks global and entity keys. `nameOfRoom`/`nameOfUser`, connection, `can`, session identity and profiles feed the directory, stage, personal controls, voice and conversation. Site/session/room/connection keys determine which action results survive each change. ChannelPage.tsx:144–149,265–271,413–419,460–476,568–586,839–854 |

## 6. Repeated shapes

A search for six consecutive physical lines identical after normalizing names, literals and whitespace **found none**. The following blocks repeat a control or data-flow shape with different fields or intervening branches.

| Locations | Repeated shape and differences |
|---|---|
| ChannelPage.tsx:484–520,773–815 | Map a room activity into a stage descriptor with identity, admission, title, room, owner, audience, visibility, pending/error facts and actions. Watch adds player/timeline/mode. Screen adds delivery, stream, audio, mic and input. |
| ChannelPage.tsx:608–613,614–620 | Notice carries an alert glyph, failure content and dismissal. Stop failures iterate keys and add retry. Channel failure optionally prepends a room name. Deletion failure uses captured room name and separate action state. |
| ChannelPage.tsx:677–689,690–695 | Directory group heading with compact-state class, translated name, count and mapped rows. Availability groups carry selection/order handlers. Removable rooms have a separate row type. |
| ChannelPage.tsx:681–688,755–764 | Room collection maps to selectable/manageable controls. Sidebar adds drag and compact state. Overview adds source count, unread state and an empty-directory branch. |
| ChannelPage.tsx:710–716,717–736 | Activity rows show source identity, room and an action. Retained native share offers stop. Other-room source adds viewing state, failure, return and a type-dependent exit action. |
| ChannelPage.tsx:797–808 | Two adjacent immediately invoked builders read a publication-specific audio control, build busy/availability facts and return a write callback. Sound writes level/mute. Microphone writes enabled and exposes keyed errors. The microphone builder spans seven lines, the sound builder five. |

## 7. Guards, fallbacks and numbers

| Kind | Count and counting rule |
|---|---|
| Early returns | **11** direct `if (…) return` sites. Nine omit work or preserve previous state, one supplies a missing title, one omits an unprepared preview. Four further branch-ending returns finish handled alternatives at 287, 354, 454 and 594 if counting the preview here instead of among guards; 594 is one physical return. Two loop `continue` guards at 211/213. No assertion marks any condition impossible. ChannelPage.tsx:154,211–213,252,259,282–298,354,381,424,443–454,483,594 |
| Caught and ignored errors | **2** empty rejection handlers, cancellation and HLS probe. The creation catch inspects, records, rethrows or presents the interruption. ChannelPage.tsx:139,296–300,481 |
| Retries | **3** user-facing retry/reconnect bindings, **0** automatic retry loops. Sending and discarding a message retry are delegated separately. ChannelPage.tsx:610–611,704,817,854 |
| Timers and deadlines | **0** timers, **0** deadlines, **1** next-frame focus request. ChannelPage.tsx:266–270 |
| Queue/count limits | Enforced queue capacities or maximum item counts: **0**. Count-based UI tests include group size `>1`, one visible source for default phone chat and `>=2` for compact couch. Five width thresholds are 370, 600, 900, 1080 and 1560. ChannelPage.tsx:70–79,232,371,683,837 |
| Missing-value defaults | **54** `??` operators file-wide, **53** in `ChannelRoomPage`. Additionally one defaulted prop at 105 and explicit conditional defaults such as creation policy, empty audiences and generic watch title. The `??` count includes chained candidates and `?? undefined`. ChannelPage.tsx:96,105,148,151,191–217,483,502–504,778,833–853 |

Thirty consequential cases follow. A producer is a concrete initializer, transition, callback or external definition that can supply the case. “Found none” means no producer was established within the inspected scope.

| # | Guard, fallback or number | Producer |
|---:|---|---|
| 1 | ChannelPage.tsx:96 — missing layout selects `full` and offers a choice | Preference read at ChannelPage.tsx:86 · room-preferences.ts:89–91 |
| 2 | ChannelPage.tsx:111 — absent port retains last defined diagnostics port | Initial/updated controller value at ChannelPage.tsx:110–111. Transition clearing a previously defined port: found none. |
| 3 | ChannelPage.tsx:136 — picker targets another room | Quick-start writes target at ChannelPage.tsx:286/295, hash restore changes selection at 91 |
| 4 | ChannelPage.tsx:138–140 — off-room watch selection cancels only outside commit | Dialog target at ChannelPage.tsx:117–130, selection at 91/124, commit query at 116 |
| 5 | ChannelPage.tsx:139 — cancellation rejection discarded | Called operation is `session.ts:2638`. Concrete rejecting path: found none. |
| 6 | ChannelPage.tsx:148 — absent snapshot or self yields `owner_only` | Session initializes both null at session.ts:262 |
| 7 | ChannelPage.tsx:151–154 — absent surface document yields width 640 and skips root marking | `useSurfaceDocument` can return null at panel-window.ts:7 |
| 8 | ChannelPage.tsx:180 — focus from another room clears | `showSource` records a room at ChannelPage.tsx:335–337, hash restore can change selection at 91 |
| 9 | ChannelPage.tsx:188–205 — different site/session discards carried waiting rows | Snapshot/session initialized at ChannelPage.tsx:179 and compared to controller props at 144/188. Session clears both at session.ts:4223. |
| 10 | ChannelPage.tsx:190–193 — subscribed publication can outlive its owned-preview entry | Previous owned list saved at ChannelPage.tsx:222. Concrete external retirement transition: found none. |
| 11 | ChannelPage.tsx:196–200 — successor may name the prior predecessor | Prior snapshot at ChannelPage.tsx:187 and predecessor-bearing stage inputs at 492/774. Writer of that predecessor relationship: found none. |
| 12 | ChannelPage.tsx:211–214 — skip still-live, self-owned, inaccessible or already rejoined source before appending waiting tile | Old viewed set and current room/successor lookups at ChannelPage.tsx:202–212 |
| 13 | ChannelPage.tsx:236–238 — changed site/user or invalid drag origin clears ordering state | Drag starts with `{id,available}` at ChannelPage.tsx:685, current rooms come from 228 |
| 14 | ChannelPage.tsx:251–255 — formerly listed selection disappears on same site | Prior room recorded at ChannelPage.tsx:254, delete action at 627–632 |
| 15 | ChannelPage.tsx:257–263 — vanished or inaccessible managed room closes dialog, conditionally restores focus | Manage callbacks at ChannelPage.tsx:549/688/758, eligibility filter at 257, deletion at 628 |
| 16 | ChannelPage.tsx:268–269 — initial action absent, focus first-room heading instead | First-room heading renders at ChannelPage.tsx:760, action requires create permission at 762 |
| 17 | ChannelPage.tsx:282 — ineligible, duplicate or already-pending quick start exits | `quickShare` derived at ChannelPage.tsx:273–276, operation token installed at 289, create request at 292 |
| 18 | ChannelPage.tsx:284–287 — remembered room reused, picker requires available room with no owned share | `rememberSimpleShareRoom` at ChannelPage.tsx:293/297/638, ownership derived at 307/320–322 |
| 19 | ChannelPage.tsx:294,298,303 — obsolete async result cannot select a room or clear another token | `selectRoom`, selected-room effect and unmount cleanup clear token at ChannelPage.tsx:123/135/143 |
| 20 | ChannelPage.tsx:296–300 — committed interrupted creation remembers ID, preserves interruption for dialog | `RoomCreationInterrupted` thrown with committed room ID at session.ts:1782,1797 |
| 21 | ChannelPage.tsx:346–358 — width/pictures force drawer behavior and bypass saved fold write | `workspaceLayout` at ChannelPage.tsx:70–79, visible source list at 325, fold preference at 161 |
| 22 | ChannelPage.tsx:360–371 — incompatible pane returns to room or transfers between mobile and desktop; one phone picture permits default chat | Pane changes at ChannelPage.tsx:353/390–395, picture count at 325, width at 151 |
| 23 | ChannelPage.tsx:381 — observe height only for mounted phone chat aside | Panel ref at ChannelPage.tsx:830, `chatAside` at 377, phone threshold at 71 |
| 24 | ChannelPage.tsx:424–427 — stale stream removal or identical rendering report preserves map | Playback/blocked/undefined reports at ChannelMedia.tsx:795,803,808,818,824,830 |
| 25 | ChannelPage.tsx:443 — skip browse until snapshot exists | Initial null and closed-session reset at session.ts:262,4223 |
| 26 | ChannelPage.tsx:479–482 — probe only peer formats needing it, ignore rejection | `needsPeerWatchProbe` at watch-media.ts:370, dynamic module load at watch-media.ts:351–357 |
| 27 | ChannelPage.tsx:504 — missing player mode falls through to subscription mode, then `direct` | Optional player/subscription lookups at ChannelPage.tsx:485/489 allow a newly offered watch to have neither |
| 28 | ChannelPage.tsx:594 — missing prepared media yields no embed-preview dialog | Controller lookup at ChannelPage.tsx:593, cancel action at 595. Specific absent-value writer: found none. |
| 29 | ChannelPage.tsx:629 — requested data removal without confirmation becomes `room_data_removal_unconfirmed` | Session returns event’s `dataRemoved` at session.ts:2396,2410. Preview explicitly produces false for this case at ChannelRoomPreview.tsx:588. |
| 30 | ChannelPage.tsx:826–827 — absent user volume uses 1, absent room voice membership defaults deafened, absent user mute defaults false | Voice memberships derive from session-filtered list at ChannelPage.tsx:410, per-user values from map lookups at 826–827 |

**What I could not establish.** The file gives the page’s registrations, callbacks and identity checks. It does not establish runtime ordering between React commits, controller updates and browser events, whether a particular cancellation rejection occurs, or whether delegated media/network operations have finished when the page unmounts. The line allocation is by enclosing block, and the reader counts are lexical counts within this component. ChannelPage.tsx:137–143,188–222,289–303,400–404,460–482,824–858