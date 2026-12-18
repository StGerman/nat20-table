# 0148. The Mac opens a table from its menu bar, and Claude through the same app

- **Status:** Accepted
- **Date:** 2026-12-19
- **Decided by:** Stas, in the launcher's thread: 2026-12-18 22:50Z «Может быть нам пора уже сделать widget на mac для этого простой?»; 2026-12-19 «Сразу добавляй MCP в требования и поехали», then «и выбор героя с красивой аватаркой», after the design was put to him with its four choices (design §8). He turned none over; the choices are Claude's recommendations, standing by his go and by the merge of nat20-app #72.

## Context

A table on Stas's Mac is opened by asking Claude: a thread reaches the Mac by Remote Control, pulls, builds, starts `nat20 serve`, runs `nat20 new` and opens the QR code as a picture. It happens several times a day while the arrivals book is being built, and each time costs a thread's minutes and a shell session on his Mac. The design is nat20-app `docs/table-launcher-design.md` (nat20-app #72), drawn on the app canvas, page "Menu bar".

Facts checked: a macOS widget cannot start a program; `nat20 serve` already has every route a launcher needs but the lists of what can be opened (`crates/nat20-seat-contract/src/admin.rs`); the app repo already has Swift, its tests, the type, the marks and `Portrait`; the official Swift MCP SDK has a server transport over HTTP.

## Options

### A. A menu-bar app in nat20-app, which is also an MCP server (chosen)
- Pro: can run the build and hold the server; shows the code and the heroes' faces in the app's own type; one `Launcher` behind the window and behind Claude's tools, so a table Claude opens is the menu's table.
- Con: a second small target to keep building; the tools exist only while the app runs.

### B. A macOS widget
- Pro: on the desktop at a glance.
- Con: cannot start a program; it would need option A behind it.

### C. A SwiftBar or xbar script
- Pro: an afternoon's work.
- Con: a third-party app to install; plain rows, no code window, no faces, nothing to test.

### D. A tray icon and `nat20 mcp` inside the table (Rust)
- Pro: no second program; the official Rust MCP SDK.
- Con: new crates in the table for one Mac; a program cannot rebuild the binary it runs from; a second holder of the server beside the menu.

### E. Keep asking a thread
- Pro: nothing to build.
- Con: what Stas asked to stop.

## Decision

A. **Fine Print Table**, a menu-bar app in nat20-app: one press pulls, builds the checkout as it stands, starts the server, opens the table and shows its code. One table at a time from the menu, English only, a developer's tool that no player sees. Who you play is chosen by face. The same app serves five MCP tools on the loopback address, under the same rules as the window.

This repo's part is additive (Rule 2): `GET /admin/adventures`, `GET /admin/heroes`, `GET /admin/heroes/{id}/face`, and the `/admin` types generated to Swift (CON-106).

## Consequences

- Rows CON-106 (the table's routes), CON-107 (the app's launcher logic and tools), CON-108 (the menu itself), in `tasks/backlog/`: a tool for the work, in no milestone.
- Threads stop opening tables through a shell once it is installed; they call `open_table`.
- A hero of the arrivals book has no drawn face until CON-91; the initial stands in.
- Vera's table is not this one: hers opens in the cloud (0128, 0141). This tool stays the way to play a build that is not deployed.

## Revisit when

A Mac client of the game exists (the menu can move into it); or tables in the cloud make a local table rare; or a second person needs to open tables on their own Mac, which reopens signing, language and install.

## Sources

- nat20-app `docs/table-launcher-design.md` §3 to §9 (nat20-app #72); canvas https://claude.ai/artifact/QdTgMytUhzNxjBbZvYmtXw#page-menubar
- `docs/design/rust-table-design.md` §5.4 (the `nat20` command line and `/admin`)
