# Jevallene

Floating widget dock that replaces the Windows 10/11 taskbar (x64). Developed by Innssaan.

Pinned and open apps, built-in search, music, calendar, AI usage, system stats, volume, weather, prayer times and
clock in a single bar.

## Quick start

1. Run `jevallene.exe` (or the setup from `npm run tauri build`).
2. Follow the setup window; the bar appears at the bottom of the screen.
3. Press **Ctrl + Alt + Shift + R** at any time to get the Windows taskbar back (also: right-click the dock › "Restore and quit").

Always quit Jevallene through the dock menu or that shortcut. Killing the process from Task Manager can leave the
Windows taskbar hidden until Jevallene starts again.

## Supported systems (x64)

- **Windows 11** and **Windows 10**: every feature. Live liquid glass needs Windows 10 version 2004 or later; on older builds the dock keeps a frosted surface.
- **Windows 8.1**: experimental, untested. Needs the WebView2 runtime (version 109) and the Universal C Runtime update (KB2999226).

## Good to know

- **Hide the dock automatically** (Settings › Dock): the bar hides when the cursor moves away and comes back at the bottom edge of any screen.
- No automatic updates and no telemetry. Your data stays in `%APPDATA%\jevallene`.
- **Windows key**: opens the Jevallene menu, and a second press closes it. Shortcuts like Win+E, Win+D or Win+Shift+S still work.
- **Start button**: right-click it to use your own image or GIF, as a square icon or a wide banner.
- The interface is in English, French and 12 other languages, Arabic and Persian right to left (Settings › General).

## Build from source

Requirements: Windows 10/11 x64, Node 20+, Rust stable (MSVC), WebView2.

```bash
npm ci
npm run build                          # TypeScript check + bundle
cd src-tauri && cargo test --lib       # backend tests
cd .. && npm run tauri build           # NSIS installer in <target>/release/bundle/
npx tauri build --no-bundle            # just the exe
npm run tauri dev                      # run in development
python -I scripts/gen-app-icons.py     # redraw the theme icons (Pillow + numpy)
```

Stack: Tauri v2 (Rust, `windows` crate), React 19, TypeScript, Tailwind CSS v4, WebGL2.

## Sensitive system APIs

| API | Why | When |
|---|---|---|
| DXGI desktop duplication + `WDA_EXCLUDEFROMCAPTURE` | The liquid glass shows what is behind the dock. Frames stay in memory, never saved or sent. | Liquid glass theme or Settings open, Windows 10 2004+ |
| `SetWinEventHook` (out of process) | Know which window comes to the foreground, to hide the dock in front of a fullscreen game. | Always |
| `SetWindowsHookEx(WH_MOUSE_LL)`, read-only | Spot a click on a window's Minimize button for the window animation. | Only when window animations are on |
| `SendInput` | Ctrl+V to paste a clipboard item back, media keys, Windows key. | On a user click |
| `AddClipboardFormatListener` | Clipboard history. Copies from password managers are ignored. | Only with the Clipboard widget |
| Registry `NotifyIconSettings` / `TrayNotify\IconStreams` | List the hidden notification-area icons. | When the ^ chevron opens |
| SetupAPI, `DeviceIoControl`, `CM_Request_Device_EjectW` | List USB drives, "Safely remove hardware". A drive in use is refused. | Only with the Eject USB widget |
| Local CLI credentials (`.claude`, `.codex`, `.gemini`) | AI usage widget; tokens go only to their own provider. | Only with "use local CLI credentials" on |

Network: only the services you configure (Open-Meteo weather by default).

## License

MIT. See `LICENSE` and `CREDITS.md` (Jevallene is based on the MIT-licensed Lucent source).
