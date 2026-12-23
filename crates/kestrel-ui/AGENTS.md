# crates/kestrel-ui — Native GPUI Desktop Client Rules

`kestrel-ui` renders `kestrel-client-core` natively using **GPUI** (no Electron).

## Hard Rules
1. **Design source of truth:** Always read `docs/design-reference/kestrel-native-ui.html` and `crates/kestrel-ui/src/theme.rs` before building or modifying any component.
2. **Locked visual defaults (do not drift):**
   - Theme: **Host Sync** dark (`#1B1C20` / `#16171A` / `#111215`)
   - Accent: **Copper** (`#E07B47`)
   - Radius: **Sharp** (`4px` panel/control, `6px` server icons)
   - Density: **Cozy** (`12px` category headers, `13.5px` channels, `14.5px` body, `42px` message avatars)
   - Rail: Always-open `212px` `All | Chat | Servers` rail with `34px` pictorial server icons
   - Voice indicators: Small mic icon for active server voice (never red dot + count); no red dots in DMs; flush `2px` green speaking rings on circular VC avatars.
3. **Zero AI slop:** No purple/blue gradients, no glow shadows, crisp 1px hairline borders, unified stroke icons, sentence case labels, tabular numerals for telemetry/timers.
4. **Dual Thread UX:** Clicking a thread title opens the right-side Thread Drawer (`side_thread_root`); clicking the `>` arrow expands replies inline under a collapsible Reddit-style vertical tree rail (`inline_expanded_threads`).
5. **Thin view layer:** Keep business logic, SQLite, and networking inside `kestrel-client-core`. `kestrel-ui` only reads `ClientStore` snapshots and dispatches commands.
6. **Keep `cargo test -p kestrel-ui` green headless:** Pure layout/theme/view-model helper tests must run without opening a GUI window so CI stays green.
