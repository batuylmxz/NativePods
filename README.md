<div align="center">

<img src="src-tauri/icons/icon.png" alt="WinPods Logo" width="220" height="220" />

<h1>WinPods</h1>

<p> <strong>The authentic iOS & macOS AirPods experience, built natively for Windows.</strong> </p>

<img width="2688" height="1512" alt="winpods thumbnail" src="https://github.com/user-attachments/assets/75016f4e-630d-49e8-bf5f-d29ed8e828c0" />

<p> <img src="https://img.shields.io/badge/Platform-Windows%2011-0078D6?style=flat-square&logo=windows11&logoColor=white" alt="Platform: Windows 11" /> <img src="https://img.shields.io/badge/Core-Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Core: Rust" /> <img src="https://img.shields.io/badge/Framework-Tauri%20v2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Framework: Tauri v2" /> <img src="https://img.shields.io/badge/Driver-MagicAAP-1C1C1E?style=flat-square&logo=apple&logoColor=white" alt="Driver: MagicAAP" /> </p>

<p> <a href="#-features">Features</a> • <a href="#-download--install">Download</a> • <a href="#-magicaap-driver-setup">MagicAAP Setup</a> • <a href="#-demo-mode">Demo Mode</a> • <a href="#-troubleshooting">Troubleshooting</a> </p>

</div>


---

## ✨ Overview

**WinPods** brings the crisp, effortless Apple AirPods experience directly to Windows 11. Powered by a lightweight **Rust** backend and the **MagicAAP** driver, it pairs a faithful iOS/macOS-inspired dark OLED interface with real everyday conveniences—from lid-open proximity popups and 1% battery readings to ear detection and one-click audio recovery.

Built and tested with **AirPods Pro 2** as the primary target, and designed with a data-driven capability catalog to support other AirPods models seamlessly.

---

## 🚀 Features

### 🎨 Authentic Apple-Style Interface

* **1:1 iOS / macOS Settings Feel:** Pure OLED dark surfaces (`#000000`), elevated grouped cards (`#1C1C1E`), crisp tabular typography, and smooth spring-driven transitions.
* **Listening Mode Bar:** Instant animated capsule for **Transparency**, **Adaptive**, **Noise Cancellation**, and optional **Off** mode.
* **Chunky Volume Slider:** Bidirectional sync with Windows Master Volume and AirPods stem swipe volume.
* **Light, Dark & System Themes:** Automatically adapts to your Windows appearance preferences.

### 🪟 Windows-Native Surfaces

* **Lid-Open Proximity Popup:** Sleek floating card that appears when you open your AirPods case within range—non-activating (`WS_EX_NOACTIVATE`) so it never steals focus from games or typing.
* **System Tray Flyout:** Single-click macOS Control Center-style mini card above the taskbar with live **L / R / Case** battery rings, `A2DP / HFP` badge, mode switch, and volume control.
* **Click-Through Status HUD:** Subtle floating pill when switching modes or adjusting volume via your AirPods stem (`WS_EX_TRANSPARENT`).
* **Silent Startup (`--minimized`):** Launches quietly in the system tray at Windows boot.

### 🎧 Everyday AirPods Intelligence

* **Exact 1% Battery Monitoring:** Displays live Left, Right, and Case percentages with charging indicators and low-battery toast notifications.
* **Smart Ear Detection:** Debounced auto-pause on removal and session-aware auto-resume via Windows GSMTC media controls.
* **Micro Fade (\~150 ms):** Smooth volume ramp down before pausing and ramp up when resuming.
* **Safe Volume Memory:** Remembers your AirPods' own volume separately and clamps it to a safe cap on connect.
* **One-Click `Fix Audio`:** Instantly resets stuck A2DP playback or muffled Hands-Free (HFP) mono profiles.
* **Feedback-Loop Guard & Serialized Queue:** Clean origin-tagged sync (`ui`, `windows`, `aap`, `fade`, `safe_cap`) prevents jitter and command floods.
* **Resilient Config:** Atomic `config.json` writes with `schema_version` and automatic backup/recovery if corrupted.

---

## 📦 Download & Install

1. Go to the **[Releases](https://github.com/%3Cyour-username%3E/WinPods/releases)** page.
2. Under the latest release, download one of the following:
   * **Installer (`setup.exe`)** — Per-user NSIS setup installer. No admin prompt required; includes Start Menu & Desktop shortcuts and clean upgrade/uninstall support.
   * **Portable (`winpods.exe`)** — Standalone executable (no installation needed).
3. Run the installer and launch **WinPods**.

> **Windows SmartScreen Note:** Because builds are unsigned, Windows may display *"Windows protected your PC"* on first launch. Click **More info → Run anyway** to continue.

---

## 🔌 MagicAAP Driver Setup

WinPods communicates with your AirPods using the **MagicAAP** Windows driver to unlock hardware-level features (Listening Modes, 1% battery readings, ear detection, and device controls).

* **Already installed?** Close any other AirPods companion apps (e.g., MagicPods) so they don't hold exclusive access to the driver, then connect your AirPods and open WinPods.
* **Not installed yet?** WinPods keeps its own installer per-user and will alert you in **About & Diagnostics** if the driver is missing or busy (`MagicAAP in use by another app`).
* **Diagnostics:** Open **About & Diagnostics** inside the app to inspect driver health, candidate device paths, and the capped raw RX/TX hex packet log (with one-click copy for troubleshooting).

---

## 🧪 Demo Mode

Want to explore the UI, test the lid-open popup, or check animations without AirPods connected?

Launch WinPods with the `--demo` flag:

```powershell
.\winpods.exe --demo
```

Demo Mode is **fully isolated**—it will not alter your real Windows volume or send real low-battery toast notifications.

---

## 🛠️ Building from Source

WinPods uses **Node.js 22**, **Rust (stable)**, and **Tauri v2**.

```bash
# 1. Install frontend dependencies
npm ci

# 2. Generate Windows icons from icon.svg
npx tauri icon src-tauri/icons/icon.svg

# 3. Run core tests and lints
cargo test --manifest-path core/Cargo.toml
cargo clippy --manifest-path core/Cargo.toml

# 4. Build the Windows installer & portable executable
npm run tauri build
```

Build outputs:

* Installer: `src-tauri/target/release/bundle/nsis/*.exe`
* Portable: `src-tauri/target/release/winpods.exe`

---

## 🩹 Troubleshooting

| Issue | What to try |
| :--- | :--- |
| **`MagicAAP in use by another app`** | Close MagicPods or any other AirPods utility running in the system tray, then restart WinPods. |
| **Connected, but no sound / muffled mono audio** | Use the one-click **`Fix Audio`** button from the system tray menu or **Audio & Routing**. |
| **Lid-open popup doesn't appear** | Verify Bluetooth is enabled, make sure your AirPods are trusted, and check that you aren't in a fullscreen game/video with suppression active. |
| **Unexpected battery or mode values** | Open **About & Diagnostics** and copy the raw packet hex log to inspect the live packets from your AirPods model. |

---

## 📝 Disclaimer

WinPods is an independent, unofficial open-source companion app for Windows. It is not affiliated with, endorsed by, or sponsored by Apple Inc. *AirPods*, *AirPods Pro*, *iOS*, and *macOS* are trademarks of Apple Inc.
