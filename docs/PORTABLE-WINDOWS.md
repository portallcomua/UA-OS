# Windows build and portable package

The Windows workflow builds the Tauri executable and packages it as `UA-OS-Portable.zip`.

The portable archive contains:
- `UAOS.exe` — application executable.
- `README.md` — project overview.
- `START-HERE.txt` — runtime note.

UA OS does not install a Windows service and does not register itself as the default handler during this starter stage. Windows Explorer integration and first-run opt-in setup are implemented in a later stage.

The current portable executable uses the system WebView2 runtime. Windows 10/11 devices generally have it available; the first-run experience must check for it and provide a clear offline/online installation path if missing.

The first-run storage design must keep application binaries in the portable folder while letting users choose whether settings and working data live beside the application or in their Windows profile. Do not write user data into a read-only USB drive without warning.
