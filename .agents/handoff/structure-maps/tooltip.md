## 1. Size

Tooltip.tsx has **647 production lines and 0 inline test lines**. The count includes comments, imports and blank lines. The outer `Tooltip` function occupies 590 lines. Its largest nested function is `pickAlign`, at 128 lines.

| Job | Physical lines | Inclusive source ranges |
|---|---:|---|
| Shared file description and imports | 38 | `Tooltip.tsx:1–38` |
| Render guidance and its accessible relationship to the trigger | 99 | `Tooltip.tsx:49–93,108–131,479–487,626–632,634–647` |
| Detect whether a literal value is clipped | 40 | `Tooltip.tsx:103,132–170` |
| Position guidance and keep it attached | 193 | `Tooltip.tsx:42–44,46–48,104,194–331,370–417` |
| Recognize input and request guidance | 164 | `Tooltip.tsx:39–41,45,94–96,98–101,105–107,332–337,456–461,488–625` |
| Mount, show, animate and retire panel content | 57 | `Tooltip.tsx:97,102,182–193,338–354,418–443` |
| Dismiss guidance and coordinate with the enclosing surface | 56 | `Tooltip.tsx:171–181,355–369,444–455,462–478,633` |

The allocation above counts each line once. The function lengths below include nested callbacks and therefore overlap. Anonymous functions use their handler or effect name. Equal lengths are ordered by source location.

| Rank | Function | Lines | Source |
|---:|---|---:|---|
| 1 | `Tooltip` | 590 | `Tooltip.tsx:58–647` |
| 2 | `pickAlign` | 128 | `Tooltip.tsx:198–325` |
| 3 | Open-panel geometry tracking effect | 47 | `Tooltip.tsx:370–416` |
| 4 | Overflow measurement layout effect | 38 | `Tooltip.tsx:132–169` |
| 5 | `onPointerDown` | 24 | `Tooltip.tsx:530–553` |
| 6 | `measure` | 19 | `Tooltip.tsx:140–158` |
| 7 | Show/hide popover layout effect | 17 | `Tooltip.tsx:338–354` |
| 8 | `onClickCapture` | 17 | `Tooltip.tsx:592–608` |
| 9 | Fullscreen layout effect | 15 | `Tooltip.tsx:355–369` |
| 10 | `onPointerEnter` | 15 | `Tooltip.tsx:488–502` |

`onContextMenu` also occupies 15 lines and ties at the cutoff. `Tooltip.tsx:577–591`

## 2. State

Reader counts are distinct in-file functions that directly read the value. `Tooltip` counts once for render expressions and effect dependency arrays. Nested callbacks count separately. Assignments, setter calls and passing a ref to React do not count as reads of its contents. Writer lists give direct writers. `SHARED` marks writers in different jobs, excluding initial hook allocation.

| State and initial value | Fact and retirement | Direct writers after creation | Readers | Source |
|---|---|---|---:|---|
| `wrapRef = null` | Interaction wrapper. React detaches the ref on removal. | React commit via `ref={wrapRef}` | 5 | `Tooltip.tsx:92,133,199,361,380,448,482` |
| `tipRef = null` | Popover span. It stays attached when only its content unmounts. React detaches it with the component. | React commit via `ref={tipRef}` | 11 | `Tooltip.tsx:93,189,209,339,358,388,419,472,532,572,598,610,632–643` |
| `hideTimer = null` **SHARED** | Touch-release hide timeout. Cleared on firing, dismissal, panel press or cancellation. | `dismissPanel`, pointer-down, pointer-up, hide callback, pointer-cancel | 5 | `Tooltip.tsx:95,435,465–466,541–542,557–562,568–571` |
| `hoverTimer = null` | Pending hover entry **or** exit. Replaced by the next hover operation and nulled on firing or cancellation. | `cancelHover`, pointer-enter, enter callback, pointer-leave, leave callback | 2 | `Tooltip.tsx:96,436,456–460,496–501,510–513` |
| `panelUnmountTimer = null` | Pending retirement of exiting content. Cleared on firing, reopening or exit-effect cleanup. | `mountPanel`, exit effect, exit callback, exit cleanup | 3 | `Tooltip.tsx:97,183–186,421–429,437–438` |
| `longPressed = false` | Whether the completed hold's click should be consumed. Reset by a new down, hide timeout, cancellation or consumption. | Pointer-down, hold callback, hide callback, pointer-cancel, click-capture | 2 | `Tooltip.tsx:98,537,548,556,560,567,594–595` |
| `hoverOpen = false` **SHARED** | Hover channel. Retired by exit timeout or dismissal. | Pointer-enter, enter callback, leave callback, `dismissPanel` | 2 | `Tooltip.tsx:99,110,467,483,492,500,506,512` |
| `focusOpen = false` **SHARED** | Keyboard-focus channel. Retired on focus leaving the wrapper or dismissal. | Focus, blur, key-down, `dismissPanel` | 1 | `Tooltip.tsx:100,110,469,483,521,526,623` |
| `pressOpen = false` **SHARED** | Hold, help-click or automatic guidance. Retired by dismissal, help blur, hide timeout or eligible pointer cancellation. | Auto-open effect, blur, hold callback, hide callback, pointer-cancel, click, `dismissPanel` | 4 | `Tooltip.tsx:101,110,336,468,477–478,527,551,561,572,611–616,633` |
| `panelMounted = false` **SHARED** | Whether the inner content exists. Reset on document setup/change or exit timeout. | Document layout effect, `mountPanel`, exit callback | 7 | `Tooltip.tsx:102,174,189–191,224,340,356,372,420–423,638` |
| `overflowing = false` | Selected label is shortened or clipped. Replaced by the next measurement or missing-target reset. | Overflow layout effect and `measure` | 1 | `Tooltip.tsx:103,108–109,130,136,146,152,157` |
| `position` | `left`, `top`, `caret` start at zero. `placement` starts at `place`. Each solution replaces all four together. Last solution survives closing. | `pickAlign` | 1 per field | `Tooltip.tsx:104,318–324,479,635–636` |
| `touchGesture = false` | Last pointer-down type recorded outside the panel. A later qualifying down overwrites it. Pointer-up and dismissal leave it intact. | Pointer-down | 1 | `Tooltip.tsx:107,539–546,582` |
| `pickAlignRef = pickAlign` | Current render's placement function for deferred callbacks. Replaced each render and retired on unmount. | `Tooltip` | 5 | `Tooltip.tsx:330–335,348,365,376,498` |
| `tooltipId` | React-generated identity for the panel and trigger relationships. Lives with the component. | React `useId` | 1 | `Tooltip.tsx:91,487,628–632` |
| `hold` | Render's `start`, `move`, `cancel` functions. Hook-owned pending state holds origin `clientX`, `clientY` and `timer`. | No in-file assignment after binding. Hook `start`, timeout callback and `cancel` write `pending.current`. | 5 in-file functions use `hold` | `Tooltip.tsx:94,464,538,547,555,566,575`; `use-touch-hold.ts:6–29` |

**Input fields.** These are caller-supplied render values. The caller creates or replaces them, and React retires that render's bindings. In-file writers after binding for all fields below: found none.

| Field | Fact held | Direct readers | Source |
|---|---|---:|---|
| `kind`, `text` | Optional comic identity and caption. The content union admits comic, text, or overflow alone. | 1 each | `Tooltip.tsx:53–60,88,108–109,337,636–642`; `visual-kinds.ts:3,153` |
| `overflow`, `overflow.selector`, `overflow.text` | Target descriptor, visible-node selector, complete literal value. | 3 functions use the descriptor, 2 the selector, 2 the text | `Tooltip.tsx:52–56,109,133–157,169,486` |
| `tone`, `motion`, `className`, `children` | Comic presentation overrides, wrapper class, wrapped content. | 1 each | `Tooltip.tsx:61–63,70–85,89–90,119,483,627–641`; `comic-presentation.ts:6–7` |
| `place`, `align` | Preferred vertical side and horizontal alignment. | 2 each, including the alignment filter callback | `Tooltip.tsx:64–65,104,232–239,265–268` |
| `toggleOnClick`, `autoOpen`, `disabled` | Help-toggle behavior, automatic opening, suppression by caller. | 5, 2, 1 respectively | `Tooltip.tsx:66–68,108,333–337,477–478,527,532,605–609,629–630` |
| Child `disabled`, `aria-label`, `label`, `title`, `aria-describedby`, `aria-expanded`, `aria-controls` | Disabled status, accessible name candidates, existing description and disclosure relationships. `label` and `title` also admit an object with a `text` field. | 1 each | `Tooltip.tsx:111–130,486–487,627–631` |

**Effect state and locals retained across callbacks.** React installs **11 effects**, six layout and five passive. Dependencies and release sites appear below. Counts for asynchronous locals include the setup function when it reads the local. All hook storage above retires with `Tooltip`.

| Effect or local | Creation, writers, readers and retirement | Source |
|---|---|---|
| Overflow layout effect | Reinstalls for selector, full text, trigger type/key or document. Setup captures `element`, `view`, `overflow` and `measure`. `disposed` starts false, cleanup writes true, `measure` reads it (1). `frame` starts at zero, resize callback replaces it, resize callback and cleanup read it (2). `observer` is created by setup, read by setup and cleanup (2), disconnected on cleanup. | `Tooltip.tsx:132–169` |
| Document layout effect | On mount or document change, invokes dismissal and clears mounted content. Returned cleanup: found none. | `Tooltip.tsx:171–175` |
| Enabled effect | On mount or `enabled` change, dismisses when disabled. Returned cleanup: found none. | `Tooltip.tsx:177–180` |
| Auto-open effect | Depends on `autoOpen`, `enabled`, `kind`, `text`, document. Calls mount/replay, placement, then press setter. Separate “already shown” field: found none. | `Tooltip.tsx:332–337` |
| Show/hide layout effect | Depends on mounted content, caption and kind. Captures `tip` and its `view`. Setup creates `frame`, cleanup reads it (1) and cancels it. | `Tooltip.tsx:338–354` |
| Fullscreen layout effect | Depends on document and mount. Setup creates `fullscreenChanged`; setup and cleanup use its identity (2). Event handler reads the then-current tip, fullscreen root and wrapper. | `Tooltip.tsx:355–369` |
| Geometry tracking effect | Depends on mount, interaction-open, caption, kind, document. `frame` starts at zero, `schedulePick` replaces it, `schedulePick` and cleanup read it (2). Setup creates `view`, `surface`, `anchor`, `viewport`, `observer`, `visibility`, `controls`, `movement` and callback identities. The four observers and `viewport` each have two direct users, setup and cleanup. `surface` and `anchor` are setup-only. | `Tooltip.tsx:370–416` |
| Exit effect | Depends on mount and interaction-open. Captures `tip` to read motion duration. The returned cleanup reads the current timer slot. | `Tooltip.tsx:418–431` |
| Unmount cleanup effect | Empty dependency list. Registers one cleanup that reads and clears outstanding hide, hover and unmount timeout handles. | `Tooltip.tsx:433–442` |
| Outside-pointer effect | Depends on interaction-open and document. Creates `dismiss`; setup and cleanup use its identity (2). The listener reads the current wrapper. | `Tooltip.tsx:445–454` |
| Layer-history layout effect | Depends on interaction-open, document, toggle mode and press state. Captures `tip` and document. The registered callback reads computed visibility and pointer-events at invocation. Returns the helper's disposer. | `Tooltip.tsx:471–478`; `layer-history.ts:81–97` |
| Synchronous loops | Side search carries mutable `livePlace`, `left`, `top` between its two iterations. `pickAlign` creates, reads and writes them (1 function each), then returns. Observer setup iterates over five candidate nodes and carries the same observer across iterations. No loop spans an `await`. | `Tooltip.tsx:232,269–270,283–324,381–388` |

`ownerDocument` comes from `useSurfaceDocument`. Its identity selects the observation and event surface. Each render also recomputes `defaults`, `resolvedTone`, `resolvedMotion`, `enabled`, `caption`, `interactionOpen`, `trigger`, `disabledTrigger`, `rawTriggerLabel`, `triggerLabel`, `disabledTriggerLabel`, `focusableWrap` and `placeClass`. None has a separate setter or retirement action. `Tooltip.tsx:87–91,108–130,479`; `panel-window.ts:7`

## 3. Jobs

| What the person or caller gets | Functions and owned state | Other jobs touched, waits and outside calls |
|---|---|---|
| **Guidance attached to an accessible trigger.** The wrapper can receive focus for a disabled child or certain clipped values. The original child can retain its existing descriptions, expanded state and controls relationship. | `Tooltip` render. Owns wrapper and tip attachment, generated ID and derived content, classes and ARIA values. Resolves label from `aria-label`, `label`, then `title`. Renders caption and either `HintComic` or `Comic`. `Tooltip.tsx:58–130,479–487,627–647` | Reads overflow, input flags, mount and position. Calls React validation, clone and hooks, surface-document context, `getComicPresentation`, `comicStyle`, `isCopyKey`, `say`, `isHintKind` and the two comic components. Render has no wait. `Tooltip.tsx:18–37,87–130,627–642` |
| **The complete literal value when a label is clipped.** | Overflow effect, `measure`, resize callback and cleanup. Owns `overflowing`, select probe, disposal flag, observer and frame. `Tooltip.tsx:132–169` | Reads render's wrapper, selector, text and child identity. Measures immediately, after resize on a frame, and after `document.fonts.ready`. Calls selector, cloning, DOM insertion/removal and layout APIs. `Tooltip.tsx:133–169` |
| **A panel and caret placed against the visible control.** Placement accounts for viewport edges, control strips, playback bounds and neighboring controls. | `pickAlign`, `insideSurface`, `clipped`, `boundedLeft`, `overlap`, alignment filters/maps/reducers, tracking effect, `schedulePick`, `containsControls`, observer callbacks and cleanup. Owns position, latest placement function, max-size style properties and tracking registrations. `Tooltip.tsx:198–331,370–416` | Reads wrapper, tip, mount and open state. Calls `surfaceViewport`, DOM rectangles/styles and observer APIs. Waits for frame, resize, scroll, intersection, control-tree or surface-style changes. Loss of intersection calls dismissal. `Tooltip.tsx:203–225,273–282,317–324,374–415`; `window-appearance.ts:4–13` |
| **Mouse, keyboard, touch and caller-requested guidance while action controls retain their click.** | Auto-open effect, `cancelHover`, pointer-enter/leave/down/up/cancel/move, focus/blur, context-menu, click-capture, click, key-down, and their timeout/hold callbacks. Owns three open flags, hover/hide timers, touch-gesture and click-suppression tokens. `Tooltip.tsx:94–101,105–107,332–337,456–461,488–625` | Reads eligibility, refs, selection and current open state. Calls mount, placement and dismissal. Waits for input events, hover intent, crossing grace, delegated hold and touch-release hide. Uses window timers, `useTouchHold`, DOM focus/selection/containment checks and event suppression. `Tooltip.tsx:488–625`; `use-touch-hold.ts:3–29` |
| **A visible top-layer panel with replayable artwork and an exit interval.** | `mountPanel`, show/hide effect and frame, exit effect and timeout, their cleanups, unmount cleanup. Owns `panelMounted` and exit timer. The outer popover span exists throughout the component lifetime. `Tooltip.tsx:182–192,338–354,418–442,632–643` | Reads input openness, tip, latest placement and input timeout handles. Waits one show frame and the computed control-motion duration. Calls `showPopover`, `hidePopover`, `replaySvgAnimations`, `motionDuration` and timer APIs. `Tooltip.tsx:189–191,346–352,421–439`; `animation.ts:2–13` |
| **Dismissal coordinated with document, fullscreen and layer history.** | Document-reset and disabled effects, `fullscreenChanged`, outside `dismiss`, `dismissPanel`, history effect and resolver, native `onToggle`. Owns these subscriptions. `Tooltip.tsx:171–180,355–369,444–454,462–478,633` | Writes input flags and hide slot, cancels hover/hold, resets mount on document change. Fullscreen can re-show and reposition the tip. Waits for document pointer-down, fullscreen change, native toggle and layer dismissal. Calls DOM listeners, computed style, popover methods, `observePopover`. `Tooltip.tsx:357–368,447–477,633`; `layer-history.ts:81–97` |

**Platform work evidenced locally**

| Facility | What the browser supplies and what the component does | Evidence |
|---|---|---|
| Popover API | The top layer lets the panel escape ancestor clipping. The component declares `popover="manual"`, schedules show/hide, and implements interaction and outside-pointer dismissal. Project notes record a shared polyfill and the Escape ordering. | `Tooltip.tsx:338–352,445–454,632–633`; `docs/standards/visual-language.md:461–466,533–542` |
| CSS anchor positioning | The local guidance index names a position-aware-tooltip guide. A project note establishing CSS anchor positioning support or assigning this component’s placement to it: found none. The component calculates coordinates, edge choice, neighboring-control overlap and caret position in JavaScript. | `.agents/skills/modern-web-guidance/SKILL.md:34–41`; `Tooltip.tsx:198–324,635` |
| `title` | The component reads a child’s `title` as its third name candidate, including an object-valued component prop. It does not assign an HTML `title`. A project note establishing native title display as the provider of this guidance: found none. | `Tooltip.tsx:117–129,627–637`; `docs/standards/visual-language.md:516–521` |
| `aria-describedby` | The platform resolves a description relationship from element IDs. React supplies the IDs: the child retains existing tokens and gains the tip ID while open when cloned. The disabled wrapper receives that ID only with an open caption. The component separately controls visibility and `aria-hidden`. A project note specifically naming `aria-describedby`: found none. | `Tooltip.tsx:114,487,627–637`; `docs/standards/visual-language.md:436–438` |

## 4. Lifetimes

“Cleanup” below means the disposer React invokes before replacing an installed effect or on component removal. The error column concerns release after acquisition if setup or a callback throws.

| Resource and holder | Normal release | Cancellation or replacement | Owner dropped | Error release |
|---|---|---|---|---|
| Wrapper, popover span, inner content and React event handlers | Content removed when `panelMounted` clears. Outer spans and handler props live with render. | React updates props/refs on commit. | React removes tree and detaches refs. | not found. `Tooltip.tsx:174,423,481–488,627–645` |
| Select probe and cloned option, local `probe` | Removed synchronously after width read. | No asynchronous interval. | No registered disposer. | not found after insertion. `Tooltip.tsx:145–154` |
| Overflow resize observer and pending measurement frame | Frame runs `measure`. Observer lives until cleanup. | Next resize cancels preceding frame. Cleanup disconnects and cancels. | Same cleanup. | not found. `Tooltip.tsx:159–169` |
| Font-readiness continuation | Promise fulfillment calls `measure`. | Promise cancellation: not found. Cleanup sets `disposed` so a late callback returns. | Same flag. | not found. `Tooltip.tsx:139–141,167–169` |
| Touch-hold recognizer and its window timeout | Hook nulls pending slot before calling `onHold`. | Start replaces prior hold. Move beyond tolerance, up, cancel, dismiss or view change cancels it. | Hook layout cleanup cancels. | not found. `Tooltip.tsx:94,464,538–575`; `use-touch-hold.ts:6–29` |
| Hover entry/exit timeout, `hoverTimer` | Callback nulls slot and changes hover state. | `cancelHover` clears and nulls it on new intent, dismissal or qualifying focus. | Timer cleanup clears handle. | not found. `Tooltip.tsx:435–436,456–463,488–521,530–531` |
| Touch-release timeout, `hideTimer` | Callback clears slot, click token and press channel. | Dismissal, panel down, repeated qualifying up and pointer-cancel clear it. | Timer cleanup clears handle. | not found. `Tooltip.tsx:435,465–466,539–542,554–572` |
| Native show frame and open popover | Frame calls show then places. When mount becomes false the effect calls hide. | Effect cleanup cancels frame. Fullscreen can hide then show again. | Frame cleanup and React removal of popover element. Explicit unmount `hidePopover`: not found. | not found. `Tooltip.tsx:338–365,632` |
| Fullscreen listener | Removed when mount becomes false. | Document/mount change runs cleanup. | Same cleanup. | not found. `Tooltip.tsx:355–369` |
| Tracking frame, resize observer, intersection observer, two mutation observers | Frame runs placement. Cleanup disconnects all four observers. | Rescheduling cancels old frame. Effect cleanup also cancels frame. | Same cleanup. | not found. `Tooltip.tsx:370–410` |
| Four tracking listeners, on visual viewport and window | Cleanup removes resize and scroll from both, preserving capture on window scroll. | Effect replacement runs cleanup. | Same cleanup. | not found. `Tooltip.tsx:400–416` |
| Exit timeout, `panelUnmountTimer` | Callback nulls handle and removes content. | `mountPanel` or effect cleanup clears and nulls it. | Exit cleanup and timeout sweep cover the handle. | not found. `Tooltip.tsx:183–186,418–442` |
| Outside-pointer listener | Removed when interaction closes. | Document change runs cleanup. | Same cleanup. | not found. `Tooltip.tsx:445–454` |
| Layer registration and native toggle listeners | `beforetoggle` removes the preceding entry. Helper disposer removes listeners and remaining entry. | Tooltip returns disposer on effect replacement. | Same disposer. | not found. `Tooltip.tsx:471–478`; `layer-history.ts:81–97` |

Sockets, channels, permits, captures, leases, pending network requests and independently spawned tasks: found none. The asynchronous work present consists of timers, frames, observers, event registrations and the font promise. `Tooltip.tsx:132–169,332–478,488–575`

## 5. Joints

| Jobs meeting | Shared value, call or ordering | Source |
|---|---|---|
| Overflow → render → input | `overflowing` can enable an overflow-only trigger, add the full value to the caption and make the wrapper focusable. Input handlers then consult `enabled`. | `Tooltip.tsx:103–110,130,152–157,484–489,515–522` |
| Render → overflow | The selector resolves inside the wrapper. A change in child type/key, literal text, selector or document reinstalls measurement. Measuring on a frame moves the next read outside resize delivery. | `Tooltip.tsx:132–139,159–169,482` |
| Input → render, panel, tracking and dismissal | Render combines `enabled && (hoverOpen \|\| focusOpen \|\| pressOpen)`. This value drives ARIA, exit, viewport tracking, outside-pointer registration and history registration. A single channel can close while another keeps guidance open. | `Tooltip.tsx:108–110,372,420,446,473–478,483–487,628–637` |
| Input → mount and placement | Auto-open, hold and help-click request mount then placement. Hover entry places then requests mount. Focus places before checking `:focus-visible`. Key-down can mount without directly placing. | `Tooltip.tsx:332–337,496–501,515–522,547–552,609–624` |
| Panel → placement → render | Before mounted measurement, placement uses estimates. The show frame first opens the native popover and then calls current placement. Render consumes the resulting side, coordinates and caret. Placement writes max-size properties directly onto the tip. | `Tooltip.tsx:209–210,224–229,318–324,346–350,479,635–636` |
| Tracking → placement and dismissal | Resize, scroll and relevant mutations coalesce into a frame. That frame reads `pickAlignRef.current` again. Loss of anchor intersection instead calls `dismissPanel`. | `Tooltip.tsx:330–331,374–399,401–415` |
| Dismissal ↔ input | Outside down, document change, disable, fullscreen exclusion, layer dismissal and native close can clear the three flags. Input also calls `dismissPanel`. It cancels hover, hold and hide work. `longPressed` and `touchGesture` have separate reset sites. | `Tooltip.tsx:171–180,359–365,445–477,530–548,565–572,592–616,633` |
| Dismissal ↔ panel | Dismissal normally starts the exit interval indirectly by clearing interaction state. Document change also clears mount immediately. Reopening cancels an outstanding exit before replaying an existing SVG. | `Tooltip.tsx:171–175,182–191,418–431,462–470` |
| Render/panel ↔ layer history | History participation is `toggleOnClick && pressOpen`. The resolver re-reads computed visibility and pointer-events when invoked. Native close calls dismissal only when the render's `pressOpen` is true. | `Tooltip.tsx:471–478,632–637`; `layer-history.ts:81–96` |
| Deferred reads | Font fulfillment rechecks `disposed` and live element dimensions. Show, hover-entry and tracking frames/timeouts consult the latest placement ref. The hold callback calls the `pickAlign` captured at pointer-down. Fullscreen and outside-pointer callbacks read current DOM refs. Literal `await` expressions: found none. | `Tooltip.tsx:140–167,330–348,357–376,447–449,496–501,547–552` |

## 6. Repeated shapes

The spans below cover at least six physical lines per occurrence. They identify repeated control flow, including enclosing handlers where the common operation occupies only part of the handler.

| Locations | Repeated shape and differences |
|---|---|
| `Tooltip.tsx:332–337,496–501,547–552,609–618` | Obtain a mounted/replayed panel, place it and set an open channel. Auto-open and click set press, hover sets hover, and hold also sets the click-suppression token. Hover reverses mount/placement order. |
| `Tooltip.tsx:488–502,503–514` | Filter pointer event, cancel pending hover, inspect current state, schedule a timeout, null its slot and set hover. Entry also mounts and places. Exit has a shorter delay. |
| `Tooltip.tsx:182–192,425–430,565–573` | Test a timeout slot, clear its window timeout and null the slot. First two operate on exit retirement. Pointer cancellation operates on delayed touch hide. |
| `Tooltip.tsx:159–169,370–377,399–407` | A notification cancels the previous frame and schedules fresh measurement. Cleanup cancels the retained frame. Overflow runs `measure`; open-panel tracking runs the latest placement function. |
| `Tooltip.tsx:355–369,445–454` | Guard setup, create a callback, register it on the document, return symmetrical removal. Fullscreen can raise or dismiss the panel. Outside pointer-down tests wrapper containment. |
| `Tooltip.tsx:286–294,297–306` | Evaluate another placement, require fit, compare overlap and replace the current choice if clearer. One checks the opposite vertical edge; the other loops over sides for an ungrouped trigger. |
| `Tooltip.tsx:530–553,565–573` | Cancel hold, reset suppression state and branch on whether the target is inside the panel. Down can start a new hold; cancel may close press guidance. |

## 7. Guards, fallbacks and numbers

| Kind | Count and counting rule | Source |
|---|---|---|
| Early returns | **29** explicit `return;` sites. They include ordinary input routing, completed branches, effect eligibility and missing DOM prerequisites. Returns explicitly asserting an impossible state: **0**, found none. The comment calling an oversized panel impossible accompanies a clamp. | `Tooltip.tsx:135–154,178,194–205,333–361,372,420,446,473,489–516,543–546,582–620` |
| Caught and ignored errors | **0**, found none. The font continuation attaches a fulfillment callback only. | `Tooltip.tsx:132–169,338–354` |
| Retries | **0**, found none. Resize invalidation, gesture re-entry and fullscreen re-show have event producers. | `Tooltip.tsx:159–168,357–376,488–501` |
| Timers and deadlines | **4** in-file timeout scheduling sites across **3** slots, **3** frame scheduling sites, **1** additional hold timeout in the delegated hook. Absolute deadlines and intervals: **0**, found none. | `Tooltip.tsx:95–97,163,346,376,421,496,510,558`; `use-touch-hold.ts:19–23` |
| Queue and count limits | Explicit queue capacities or item-count caps: **0**, found none. Fixed candidate sets include **3** alignments, **2** side trials and **5** resize-observation targets. Control groups are collected without a count cap. | `Tooltip.tsx:257–275,297–305,387–388` |
| Missing-value defaults | **30 syntax sites** under this rule: 5 prop defaults, 2 helper-parameter defaults, 17 `??` operators, and 6 value-producing `\|\|` fallbacks. Conditional JSX omission and initial hook values are excluded. | `Tooltip.tsx:64–68,89–90,109,122–124,182,213–242,248,273,277,309–317,382,396,486,603,628` |

**Thirty cases with their producers.** “Browser” identifies the external event or measurement source and the line where the component receives it. “Found none” means no concrete producer of the specified condition was established in the inspected source.

| # | Case and behavior | Producer |
|---:|---|---|
| 1 | Missing placement preferences become above/center. `Tooltip.tsx:64–65` | Caller omits both. `ChannelPage.tsx:571` |
| 2 | Missing presentation overrides use the comic defaults. `Tooltip.tsx:88–90` | Caller omits overrides. `AppReleaseNotice.tsx:38`; `comic-presentation.ts:54` |
| 3 | Disabled guidance or an overflow-only value that fits produces no interaction-open state. `Tooltip.tsx:108–110,177–180` | Caller supplies `disabled`; measurement writes `overflowing`. `AudioDeviceSelect.tsx:73`; `Tooltip.tsx:136,152,157` |
| 4 | Missing primary trigger name falls through `aria-label`, `label`, `title`. `Tooltip.tsx:121–129` | Validated child props are the source. A concrete child requiring the third choice: found none. `Tooltip.tsx:111–119` |
| 5 | Missing measurement target, descriptor or window clears overflow. `Tooltip.tsx:133–137` | Comic/text-only caller omits `overflow`. `AppReleaseNotice.tsx:38` |
| 6 | A late font continuation returns after disposal. `Tooltip.tsx:139–141,167` | Effect cleanup sets `disposed`. `Tooltip.tsx:168` |
| 7 | Missing selected option or empty select text clears overflow. `Tooltip.tsx:145–146` | Device selector supplies `selected?.label ?? ""`. `AudioDeviceSelect.tsx:73` |
| 8 | Missing wrapper/window or zero viewport width skips placement. `Tooltip.tsx:199–205` | Ref starts null. Viewport width comes from visual viewport or window. Concrete zero-width producer: found none. `Tooltip.tsx:92`; `window-appearance.ts:4–8` |
| 9 | Visible child supplies the trigger rect; absent child falls back to wrapper. `Tooltip.tsx:211–213` | `children` accepts `ReactNode`. A concrete childless wrapper instance: found none. `Tooltip.tsx:85,627–632` |
| 10 | An ancestor outside the current popover, modal or fullscreen surface cannot supply the bar/player rect. `Tooltip.tsx:214–223` | Browser ancestry and containment, read at `Tooltip.tsx:216–222`. Playback markup at `ChannelMedia.tsx:256,300`. |
| 11 | An unmeasured panel uses width 320 and height 96. `Tooltip.tsx:47,224–229` | `panelMounted` starts false; hover places before mounting. `Tooltip.tsx:102,498–499` |
| 12 | Size and placement reserve an 8 px viewport margin. `Tooltip.tsx:43,209–210,225,230–231` | Displaying document supplies viewport dimensions. `window-appearance.ts:4–13` |
| 13 | Preferred vertical side can flip according to available space. `Tooltip.tsx:230–239` | Measured control bounds and estimated/measured panel height. `Tooltip.tsx:213,219–229` |
| 14 | Playback uses a side only near that edge when the complete panel fits; otherwise below, then above. `Tooltip.tsx:245–255` | `data-tooltip-player` and `data-tooltip-controls="playback"`. `ChannelMedia.tsx:256,300` |
| 15 | Alignment candidates minimize clipping, then compare overlap. Equal overlap retains the earlier candidate. `Tooltip.tsx:262–283` | Caller preference and DOM control rectangles. `Header.tsx:43`; `Tooltip.tsx:265–275` |
| 16 | A clearer fitting opposite edge wins; an ungrouped trigger can also try right and left. `Tooltip.tsx:286–305` | Nearby control groups supply rectangles. `Tooltip.tsx:273–275`; `CaptureSourcePicker.tsx:376` |
| 17 | Caret uses a 14 px inset and subtracts the panel border; missing/unparseable border contributes zero. `Tooltip.tsx:307–323` | Trigger center, selected placement and browser computed style. `Tooltip.tsx:240,256,317` |
| 18 | Auto-open requires caller intent and eligibility. `Tooltip.tsx:332–337` | App connection button passes `automaticHint`. `AppConnectionButton.tsx:315` |
| 19 | An open tip outside the new fullscreen root dismisses; one inside is hidden, shown and placed again. `Tooltip.tsx:357–365` | Browser `fullscreenchange` and `fullscreenElement`. `Tooltip.tsx:360,367` |
| 20 | A missing or nonintersecting last entry dismisses guidance. `Tooltip.tsx:383–386` | Browser observes the anchor. Concrete empty-entry producer: found none. `Tooltip.tsx:382–386` |
| 21 | Relevant added/removed controls or surface style mutation schedule placement. `Tooltip.tsx:389–399` | Mutation observers watch subtree child changes and surface `style`. `Tooltip.tsx:395–398` |
| 22 | Interaction closing delays content retirement by the control-motion duration. Reopening cancels it. `Tooltip.tsx:183–186,418–429` | Input/dismissal clears an open flag. Duration comes from computed CSS. `Tooltip.tsx:467–469,512,526`; `animation.ts:2–3` |
| 23 | History resolver yields dismissal only for visible, pointer-active guidance. `Tooltip.tsx:471–477` | Browser computed style and native popover registration. `Tooltip.tsx:475`; `layer-history.ts:84–92` |
| 24 | Hover ignores touch or depressed buttons and waits 500 ms for a fresh entry. `Tooltip.tsx:41,488–501` | Browser pointer-enter supplies type/buttons. Already-open input comes from any of the three flags. `Tooltip.tsx:110,488–492` |
| 25 | Leaving a hover-open trigger starts a 160 ms crossing grace. Re-entry cancels it. `Tooltip.tsx:45,503–513` | Enter callback opens hover; next pointer entry calls `cancelHover`. `Tooltip.tsx:490,496–500` |
| 26 | Focus opens on `:focus-visible`; key-down excludes Escape. Blur clears focus only when focus leaves the wrapper. `Tooltip.tsx:515–529,619–624` | Browser focus target, related target, key and selector match. `Tooltip.tsx:515–518,524–526,619–622` |
| 27 | Touch hold waits 500 ms and movement beyond 10 px cancels recognition. `Tooltip.tsx:39,94,545–552,574–576` | Pointer-down supplies origin, pointer-move supplies displacement. `use-touch-hold.ts:3,16–29` |
| 28 | Completed hold suppresses its synthetic click and schedules hide 1,500 ms after release. `Tooltip.tsx:40,554–563,592–598` | Hold callback sets `longPressed`; pointer-up schedules timeout. New down resets the token. `Tooltip.tsx:537,547–551,554–562` |
| 29 | Touch context menu is suppressed outside editable targets. Mouse context menu and editable targets return. `Tooltip.tsx:577–590` | Pointer-down records touch type; browser supplies target ancestry. `Tooltip.tsx:545,583–588` |
| 30 | A panel click stops propagation. A selection anchored in the panel keeps it open. Other panel clicks dismiss it. `Tooltip.tsx:598–605` | Browser selection read from the owning document and tested against current tip. `Tooltip.tsx:601–604` |

**Could not establish.** Project-local notes explicitly documenting CSS anchor positioning for this component, native `title` tooltip behavior, or `aria-describedby` by name: found none. The source establishes the requested DOM attributes, event wiring and geometry calculations. Actual browser placement, assistive-technology announcements, callback timing and relative frequency of the thirty cases were not established by this read-only map. `Tooltip.tsx:198–325,338–354,627–642`; `docs/standards/visual-language.md:533–560`