# spark-ui

An open-source, fine-grained reactive GUI framework for Rust. Licence: MIT OR Apache-2.0.
Repo: `github.com/spark-ui-rs/spark-ui` (public).

## Commands

- Build: `cargo build --workspace`
- Test: `cargo test --workspace`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Python (`scripts/licence`): test `python3 -m unittest discover -s scripts/licence -p 'test_*.py'` · lint `python3 -W error -m compileall -q -f scripts/licence && python3 -W error -m unittest discover -s scripts/licence -p test_style.py`
- Format: `cargo fmt --all` (check: `cargo fmt --all -- --check`)
- Core on wasm: `cargo build -p spark-ui-core --target wasm32-unknown-unknown`
- Example: `cargo run -p transcript` · snapshots: `cargo run -p transcript -- --snapshot out/`

## Layout

| Crate | Role | Rule |
|---|---|---|
| `crates/spark-ui-core` | signals, tree, properties, layout, events, widgets, display list | **zero dependencies**; must build for `wasm32-unknown-unknown`; CI enforces both |
| `crates/spark-ui-vello` | parley text, display list → vello scene, headless render | the only crate that knows about vello and parley |
| `crates/spark-ui-winit` | desktop host | the only crate that knows about winit |
| `crates/spark-ui` | facade, re-exports + features | no logic |
| `examples/` | runnable demos | not published |

Direction is one way: `winit → vello → core`. The core never names a renderer, a window system or
a font stack. Text measuring goes through `text::TextMeasure`, and output through `paint::DisplayList`.

## Invariants

1. **Independent of any one app.** Never add a consumer application's crates, types, token
   names or app-specific behaviour here. App theming belongs in the app.
2. **Widgets are stateless.** All state lives in node properties, so bindings, styles and
   inheritance reach it the same way.
3. **Effects never borrow the tree.** Bindings queue writes; `Tree::apply_pending` drains them at
   frame and event boundaries.
4. **Every property declares what it affects** (`MEASURE` / `ARRANGE` / `RENDER` / `NONE`). Don't
   over-invalidate: a colour change must never re-measure. Tests assert work counts via `Tree::stats`.
5. **No `unwrap()`** in library code (clippy `unwrap_used = deny`). `expect` only for internal
   invariants, with a message.
6. **Third-party notices in the tree are kept.** Never remove or edit a notice, a licence header or a
   font licence of a carried file. Code taken from elsewhere ships with its licence notice in the same PR.

## Known gaps (the M1 backlog)

- Layout rects are absolute, so scrolling or appending re-arranges every descendant. Make offsets
  parent-relative.
- Text is shaped twice (measure + encode) and never cached. Add a layout cache keyed by (text, size, width).
- Hit-testing right after a scroll uses the stale layout. Re-hit-test after each layout pass.
- Missing: keyboard, focus, pointer capture, text input/IME, AccessKit, web host, generational `NodeId`s.

## Team workflow (aibase — local tooling)

The maintainers run the aibase plugin locally. `.aibase/` and `.claude/` are **gitignored**, so
contributors without aibase can ignore this section.

| Trigger | Role / workflow |
|---|---|
| `/plan` | Cycle 1: `/po` → `/arch` → security design → `/qa` test plan |
| `/impl` | Cycle 2: `/dev` → `/arch` Hard Gate + security → `/qa` |
| `/po` `/arch` `/ui` `/dev` `/qa` | a single role, no auto-advance |
| `/context` | the taskdb board |

Specs, ADRs, test plans and known issues live in taskdb (`~/.aibase/projects/<id>/taskdb.db`,
id in `.aibase/project`), not in a `docs/` folder. The first planning brief is in
`.aibase/plan-brief.md`.

Output discipline: see ~/.claude/CLAUDE.md § Output Discipline — no narration, verdict ≤ 25 lines, empty sections omitted.

## Code Search

Served by the aibase plugin (`search-keyword` · `search-hybrid` · `search-vector`). The index is
built and refreshed by the plugin's SessionStart hook.

| Area | Folder | Language |
|---|---|---|
| `src` | `crates/` | Rust |
| `examples` | `examples/` | Rust |

## Memory & Graph

Both live in taskdb (`plugin:aibase:taskdb`): `remember` / `recall` for durable decisions, and
`graph-*` for the board graph. Claude Code's auto-memory is off (`autoMemoryEnabled: false`).

## LSP

| Language | Plugin | Server binary |
|---|---|---|
| Rust | `rust-analyzer-lsp@claude-plugins-official` | `rust-analyzer` (`rustup component add rust-analyzer`; verify with `rust-analyzer --version`) |

## Lint

modern-syntax lint: built-ins (clippy), no `.aibase/lint.json`. CI runs `clippy -D warnings`.

## Testing

- Core behaviour is tested headlessly (`MonoMeasure` fake text) in `crates/spark-ui-core/tests/`.
- Every invalidation claim gets a `Tree::stats` assertion (measures / arranges).
- Rendering is checked with headless snapshots (`spark_ui_vello::Headless`).
