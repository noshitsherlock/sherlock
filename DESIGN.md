# NoShitSherlock design

Surface: desktop process inspector. Mode: Operate. Preserve the slate/blue identity and process-discovery/stop behavior, with a more cohesive utility shell.

A slim 66-point toolbar holds the original process/socket mark, app name, search, Live and refresh. At 1060 points and wider, a compact navigation sidebar presents Development, Listening and All processes with real counts. Smaller windows move these views into the main pane; typography stays fixed. The central list is the work surface, with a persistent inspector on the right.

Rows share one explicitly positioned left edge for project/folder/runtime text. An authored, consistent stroke icon distinguishes ordinary processes from TCP listeners. Real port badges and compact inferred-agent labels separate metadata from identity. Selection and hover use restrained surface changes; no colored sidebars, ornamental cards or decorative motion. Listening processes appear first, then useful working folders, with deterministic name/PID order. Root/home-folder jobs use the actual process name as title.

The inspector keeps Stop/Force actions visible above scrolling metadata. Uptime and memory are quiet inline properties. Working folder, listening addresses and agent source precede a bounded command preview; Show full command reveals the complete text, and copy always requests the original full value. Advanced executable/parent/start metadata is progressively disclosed. Copy controls acknowledge success with a temporary check mark. Unknown metadata stays unknown.

Use the local platform UI font when available (never redistribute Apple's font), a compact 11.5/12/13/14/17/22-point scale, 4/8/12/16/20 spacing, legible slate neutrals and restrained blue selection. Green marks observed listening sockets, paired with explicit port text; red belongs to stopping/error states. Respect system appearance at launch. Light/dark desktop1120×740 and compact820×520 are supported.

Refresh and keyboard actions are immediate. Arrow keys select rows, Cmd/Ctrl-F focuses search, Escape clears focused search, and Cmd/Ctrl-R refreshes. There is no animated row reordering, entrance sequence, pulsing status or periodic loading flicker. Stop shows progress while its worker runs. Confirmation is a real modal with explicit identity, separate force action, Cancel/Escape/backdrop cancellation and blocked underlying rows.

New event-driven egui tests cover pointer/keyboard selection, the shared alignment edge, search/empty/recovery, modal cancellation and clipboard commands. Native screenshots verify geometry and color; framework input tests do not claim OS Accessibility automation. Follow Impeccable's bounded candidate/correction/confirmation pass and retain evidence in docs/qa-gui-lift.md.

References: the user's Emil Kowalski design-engineering skill and Impeccable polish/Operate/craft-floor guidance. Icons are original geometric strokes; native widgets retain focus and accessibility labels.

## Terminal process inspector

Mode: Operate. Use the terminal's own font and default foreground/background, with ANSI blue/bold hierarchy, green observed ports, amber warnings and red destructive/error wording. Keep essential folders and process data at normal contrast; dim only separators and secondary hints. No ASCII-art logo, emoji status icons, animated entry effects or a wall of boxes.

At 72 columns and wider, use aligned project/process, PID, uptime and port columns with a hanging folder/runtime line. Narrow terminals use stacked records. Count display columns and preserve grapheme clusters; wrap complete details and mark any list truncation. Use the same hierarchy for show/help/confirmation/results. Default color is TTY-only, honors NO_COLOR and TERM=dumb, with explicit always/never overrides. JSON stays unstyled and structurally unchanged. Watch updates in place in one write without hiding the cursor or entering an alternate screen; pipes/dumb terminals receive plain sequential snapshots. Keep stop confirmation explicit and identifying details complete.


## Version 0.2 workspace inventory

Projects is the default view, with Processes retaining the flat inspector. A compact, wrapping filter strip separates runtime from purpose; compact windows also expose scope there. Prioritize projects with eligible visible servers. Project disclosures remain open; service disclosures progressively reveal actual parent-child members, with selected services initially expanded. Order descendants by ancestor path, not breadth-first depth. Keep stop selection separate from inspector row selection; service checkboxes have explicit accessibility names.

Project selection includes visible eligible servers only. A persistent selected count leads to a focused review modal listing exact PID, command, folder, ports and exclusions. Cancel/Escape do not signal. Force is an explicit choice; per-process outcomes appear in a scrollable results modal. No decorative motion on live process data or keyboard navigation.

| Before | After | Why |
| --- | --- | --- |
| Flat processes only | Project → service → process disclosures | Make related work understandable without assuming shared folders imply shared termination |
| Runtime names mixed with purpose | Independent runtime and purpose filters | Separate Node servers, agents and watchers |
| One PID per action | Captured multi-service review and per-PID outcomes | Make boundaries visible before any signals |
| Expanded unrelated service details | Relevant projects first, progressive service details | Reduce scanning effort while keeping every observed process accessible |


## GUI refinement 0.2.1 — current grouped surface

This refinement supersedes the 0.2 grouping layout above and keeps the existing slate/blue visual identity. The filter strip uses a compact Projects/Processes segment and explicitly named Runtime/Purpose controls. Compact windows retain scope. The workspace heading pairs with actual matching project/service counts rather than permanent instructional copy.

Project headers use a folder stroke icon, 15-point title, one truncated 11.5-point path and a separate Select servers action. Home paths use `~`; full paths remain in hover and the inspector. Service summaries use a 50-point row: a 14-point framework/process name, quiet runtime/PID/member-count metadata, and a measured TCP-port or purpose badge. Selection checkboxes and disclosure carets remain distinct from inspector selection. The title stays uncluttered; full addresses and commands remain in the inspector. Descendants preserve contiguous parent-child order and explicitly identify filtered context.

Selected services appear in a compact review bar. Ordinary inspector stopping uses a neutral outlined surface with danger text; the confirmation step retains destructive emphasis. Empty states use one heading, a useful explanation and reset action. No periodic data animations or keyboard delays. Runtime names use conventional capitalization.

Every project, service and helper UI scope has a stable global ID from project identity or PID/start time, so insertion/reordering cannot move focus to an unrelated process. Filter popups and results overlays own their arrow keys. Default selection prefers a matching eligible server; an empty filtered set leaves no unrelated inspector process. Development navigation count includes custom TCP listeners just as the scope does.

| Before | After | Why |
| --- | --- | --- |
| Repeated project paths and nested text-only headers | One compact project header plus aligned service summaries | Scan related work and ports without reading every path |
| Long uniform badges and sparse service groups | Content-sized badges, consistent 50-point service rows and tighter project spacing | Fit useful data at compact size |
| Stop button permanently filled red | Neutral outlined action, destructive emphasis in confirmation | Keep the inspector calm while making the final action clear |
| Bulk review mixed into the page title | A separate selected-service review bar | Distinguish inspection from stopping |
| Positional keyboard identities during live refresh | Project/PID/start-based global widget scopes | Keep focus attached to the same process |
| Process arrows could run beneath dropdown/results UI | Popup/modal input guards and regressions | Keep keyboard interaction with the visible task |

Verification uses one native candidate batch, one correction batch, and one confirmation batch across light/dark desktop/compact, empty, selected and review states. Framework event tests cover actions and focus; this does not claim OS Accessibility input automation. See docs/qa-gui-refine.md for independent evidence.
