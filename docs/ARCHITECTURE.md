# UA OS architecture

## Product direction
UA OS is a portable Windows desktop workspace, not a replacement Windows kernel or a bootable operating system. Windows remains responsible for drivers, hardware, networking, and the filesystem.

## Technology
- Tauri 2 and Rust for the native desktop shell.
- Vite and vanilla JavaScript for the lightweight interface.
- Native Windows integration is isolated behind Rust commands and dedicated modules.
- No mandatory cloud account or online dependency for core features.

## Localization policy
- Supported UI languages in 1.0: Ukrainian and English.
- On first launch, use Ukrainian only when the Windows/browser locale starts with `uk`.
- Every other locale defaults to English.
- The user can override the automatic choice in Settings.
- Persist the manual choice in data/settings.json beside the portable executable; fall back to the user profile if the portable folder is read-only. Do not overwrite a manual choice on subsequent launches.
- All visible UI strings must use translation keys. New modules must provide both `uk` and `en` dictionaries.

## Portable policy
- The application is distributed as a portable package.
- User data and settings must have an explicit storage location: beside the portable application or in the user's profile.
- Startup entries, desktop shortcuts, and Windows context-menu registrations are opt-in and must be removable.
- Detect moved/renamed application paths and offer to repair shortcuts and shell integration.
- Never silently change Windows default applications.

## Planned modules
- Files: file browsing and common file operations.
- Documents: lightweight text/document workflows.
- Tables: CSV/XLSX workflows with optional formula and advanced-function modules.
- Editor: code and text editing.
- Converter: local conversion engine, batch queue, progress, and history.
- WordPress Studio: project/file tools for WordPress development.
- UAServer: detect and control a compatible local UAServer installation.
- Extensions: future signed extension packages and third-party developer ecosystem.

## Windows shell integration
Context-menu registration, "Open in UA OS", and "Convert to..." must be implemented in native Windows code with safe quoting, file-type filtering, and uninstall/repair support. Shell entries must not change existing file associations. The system tray menu includes Open UA OS, Switch to Windows (hide shell window), and Exit.

## Release stages
1. Starter shell, language detection, persisted language override, and tray menu.
2. Portable data layout, first-run setup, shortcut/startup opt-ins, and path repair.
3. File manager and Windows context-menu integration.
4. Converter engine and batch processing.
5. Documents, tables, editor, WordPress Studio, and UAServer integration.
6. Extension framework and future UA Project Manager catalog integration.