# NativePods: Phase 1 Blueprint (2026-12-29)

Working name **NativePods** (alternatives: PodDeck, Earshot). No trademark search done yet.

## 1. Findings

| Source | What it gives us | License |
|---|---|---|
| [MagicAAP](https://magicpods.app/magicaap/) | Third-party kernel driver for the AAP channel | None found; do not bundle |
| [librepods](https://github.com/librepods-org/librepods) | AAP packet docs | GPL-3.0 |
| [AirPodsDesktop](https://github.com/SpriteOvO/AirPodsDesktop) | BLE advertisement decoder | GPL-3.0 |
| [AirPodsWindows](https://github.com/YimingZhanshen/AirPodsWindows) | Working MagicAAP transport (C++) | GPL-3.0 |
| [aap-head-tracker](https://github.com/FIocker/aap-head-tracker) | Interface GUIDs, small C# client | GPL-3.0 |
| [MagicPodsCore](https://github.com/steam3d/MagicPodsCore) | Cross-check (Linux) | GPL-3.0 |

**License decision:** NativePods ships as GPL-3.0, so protocol code can be ported with attribution.

**Driver signing (main risk).** The official build is unsigned and needs Test Mode (Secure Boot off). The community-signed build only works on Windows versions before the April 2026 update. Test Mode weakens security and can block anti-cheat games. NativePods never changes these settings itself.

## 2. Verified protocol anchors

Device interfaces (open with `CreateFileW`, read/write; then `ReadFile`/`WriteFile`):
- Private: `{9EEC98BB-3C54-45D4-A843-7900C4635E08}`
- AAP service: `{74EC2172-0BAD-4D01-8F77-997B2BE0722A}`
- Client: `{1FF31936-572E-4B36-A2BF-B2409B1AA6F4}`

Only one app can consume the stream, so MagicPods must be closed.

AAP (L2CAP PSM `0x1001`):
- Handshake: `00 00 04 00 01 00 02 00 00 00 00 00 00 00 00 00`
- Subscribe: `04 00 04 00 0F 00 FF FF FF FF`
- Control: `04 00 04 00 09 00 <id> <value> 00 00 00`
- IDs: `0D` listening mode, `1A` mode cycle set, `1B` one-bud ANC, `1F` chime volume, `17`/`18` press timing, `23` swipe interval, `25` volume swipe, `26` adaptive volume, `28` conversation detect, `2E` adaptive strength, `34` allow Off

BLE proximity (company `0x004C`, type `0x07`): model ID (2 bytes), status bits (in-ear, both in case, broadcasting side), battery nibbles 0-10 (current bud, other bud, case), charging bits, 3-bit lid counter plus closed bit, then a 16-byte encrypted payload. Left/right depend on the broadcasting side.

Model IDs seen in source: Pro 2 `0x2014`, Pro 1 `0x200E`, Pro 3 table entry present, AirPods 4 `0x2019`, 4 ANC `0x201B`, Max `0x200A`. Pro 2 USB-C (`0x2024`) to be confirmed in Phase 2.

## 3. Feature map

| Feature | Without driver | With MagicAAP |
|---|---|---|
| Lid popup, battery | Yes (10% steps) | 1% |
| Ear detection, auto pause/resume | Yes (BLE, slower) | Yes, instant |
| Output switching, volume, mic guard, tray, hotkeys | Yes (Windows APIs) | Yes |
| Noise modes, conversation awareness, adaptive | No | Yes |
| Press/swipe/accessibility settings, rename | No | Yes, per model |
| Head gestures, Find My sound, ear tip test, case sounds, firmware update | Unverified; hidden until proven | Unverified |

## 4. Windows-first design

The iOS screenshot is a reference for clarity only. Default window 960 x 640, two panes:
- **Left rail (300 px):** product image, L / R / Case batteries, connection and A2DP/HFP state, always visible.
- **Right pane:** tabs *Home* (mode, volume, quick toggles), *Sound*, *Controls*, *Accessibility*, *Device*, *Settings*. No phone-style push navigation.
- Narrow widths collapse to one column. Mica backdrop, or pure black theme. Full keyboard support.

Tokens: canvas `#000000`, card `#161618`, hover `#232326`, text `#FFFFFF` / `#9A9AA0`, accent `#0A84FF`, good `#30D158`, low `#FF453A`; radius 14 px; spacing 4/8/12/16/24; `Segoe UI Variable`, tabular numbers.

```
App
 ├ TitleBar
 ├ DeviceRail (ProductMedia, BatteryRing x3, ConnectionBadge)
 ├ Tabs → Home (ModeSegment, VolumeSlider, QuickToggles) | Sound | Controls | Accessibility | Device | Settings
 └ separate windows: LidPopup, StatusHud, TrayFlyout, Onboarding
```

Backend: Tauri v2; `AapTransport` trait with `magicaap` and `mock` implementations; BLE, audio, media, power modules. The UI webview is destroyed when closed to tray.
