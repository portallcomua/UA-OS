# UA OS

**One Workspace. Everything You Need.**

UA OS is a lightweight, portable desktop workspace for Windows. It is designed to bring essential everyday tools into one simple, modular environment without replacing Windows itself.

## Current starter foundation

- Tauri 2 + Rust desktop shell.
- Lightweight Vite frontend.
- Full-screen workspace window.
- System-tray menu with Open UA OS, Switch to Windows, and Exit.
- Ukrainian/English localization foundation.
- Automatic first-run language: Ukrainian only when the device locale is Ukrainian; English for every other locale.
- Manual language override in Settings, persisted in `data/settings.json` beside the portable executable (with a user-profile fallback when the folder is read-only).
- Native Windows system-locale detection, with Ukrainian selected only for `uk` and English for every other locale.
- A Windows GitHub Actions workflow that builds a portable ZIP without generating an installer.

## Language behavior

The native Windows locale is checked on first launch. A locale beginning with `uk` selects Ukrainian. All other locales select English. The user can select Automatic, Ukrainian, or English in Settings.

## Development

Requirements: Node.js LTS, Rust stable, and the Windows build tools required by Tauri 2.

```bash
npm install
npm run tauri dev
```

Create a production build:

```bash
npm run tauri build
```

> The current repository is an early starter foundation. The Windows workflow is being used to validate the executable build. First-run setup, desktop shortcut and startup opt-ins, Windows Explorer context-menu integration, file conversion engines, and the full application modules are still planned implementation stages, not completed features.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for architecture and release stages.