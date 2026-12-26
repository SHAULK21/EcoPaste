# AGENTS.md

This is the canonical guide for coding agents in EcoPaste, a Rust-first Tauri clipboard manager for Windows and macOS.

## Working in this repository

- Use the current code, product requirements, and platform constraints as the implementation baseline. Keep unrelated working-tree changes intact.
- Maintain Windows and macOS support. Avoid adding Linux requirements or artifacts.
- Preserve released data and settings contracts. Introduce a new migration when a released schema changes.
- When publishing work from master, create a working branch. Follow the user's branch instructions when publishing from any other branch.
- Use Conventional Commits for single-line commit subjects.

## Architecture

- Rust owns clipboard monitoring, writing and paste injection, loop prevention, SQLite/FTS5, retention, content classification, window geometry, native hooks, global shortcuts, tray, autostart, images, file metadata, and settings.
- React owns rendering, virtualization, selection, animations, theme, localized UI, and HTML, RTF, and Markdown previews. Sanitize HTML with DOMPurify.
- Use Tauri commands to request work and `domain://action` events to announce changes. Keep shared keys and events synchronized with `src/constants/`.
- Use the Rust `i18n` module for tray, native menu, and other user-facing native strings. Update English, Russian, and Ukrainian resources together.

## Rust

- Keep commands thin and asynchronous. Return `Result<T, AppError>` with an actionable user-facing message. Use `thiserror`, `anyhow`, and the logging plugin for technical detail.
- Reuse the managed connection pool. Use `sqlx::query` and `query_as` and check bindings and queries whenever a schema changes.
- Use text creation and update timestamps. Clipboard update time tracks the last use of the content. Preserve it on metadata-only changes.
- Prefer dependency versions at major or minor granularity. Isolate native code with target OS configuration.

## Frontend

- Use React 19, Ant Design 6, and UnoCSS Wind4. Use Ant Design semantic slots and tokens, standard type scales, and Wind4 spacing. Synchronize the document theme with the top-level provider.
- Keep UI state and settings mirrors in Valtio and load domain data through Rust commands.
- Use semantic component props and named event handlers. Use React 19 actions and refs as props. Keep effects synchronous and use mount and unmount hooks for asynchronous initialization.
- Use `async` and `await`, `void 0`, the shared logger and platform helpers, and `getCurrentWebviewWindow()`.
- Use `react-virtuoso` for virtual lists.

## Checks

Run `pnpm install`, then use `pnpm tauri dev` or `pnpm tauri build`. Run `pnpm lint`, `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` for affected layers. Exercise changed UI interactions in the app.

<!-- TRELLIS:START -->

# Trellis Instructions

These instructions are for AI assistants working in this project.

This project is managed by Trellis. The working knowledge you need lives under `.trellis/`:

- `.trellis/workflow.md` — development phases, when to create tasks, skill routing
- `.trellis/spec/` — package- and layer-scoped coding guidelines (read before writing code in a given layer)
- `.trellis/workspace/` — per-developer journals and session traces
- `.trellis/tasks/` — active and archived tasks (PRDs, research, jsonl context)

If a Trellis command is available on your platform (e.g. `/trellis:finish-work`, `/trellis:continue`), prefer it over manual steps. Not every platform exposes every command.

If you're using Codex or another agent-capable tool, additional project-scoped helpers may live in:

- `.agents/skills/` — reusable Trellis skills
- `.codex/agents/` — optional custom subagents

Managed by Trellis. Edits outside this block are preserved; edits inside may be overwritten by a future `trellis update`.

<!-- TRELLIS:END -->
