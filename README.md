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
- Manual language override in Settings, persisted between launches.

## Language behavior

The first launch checks the system/browser locale. A locale beginning with `uk` selects Ukrainian. All other locales select English. The user can select Automatic, Ukrainian, or English in Settings.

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

> The current repository is the starter foundation. Portable packaging, first-run setup, Windows Explorer context-menu integration, file conversion engines, and the application modules are planned implementation stages, not yet completed features.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for architecture and release stages.