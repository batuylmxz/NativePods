<div align="center">

<img src="src-tauri/icons/icon.png" alt="NativePods Logo" width="220" height="220" />

<h1>NativePods</h1>

<p> <strong>The authentic iOS & macOS AirPods experience, built natively for Windows.</strong> </p>

<img width="2560" height="1440" alt="nativepods-thumbnail" src="https://github.com/user-attachments/assets/45bf28de-8efa-4ba4-a821-1ba513cfbaf9" />


<p> <img src="https://img.shields.io/badge/Platform-Windows%2011-0078D6?style=flat-square&logo=windows11&logoColor=white" alt="Platform: Windows 11" /> <img src="https://img.shields.io/badge/Core-Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Core: Rust" /> <img src="https://img.shields.io/badge/Framework-Tauri%20v2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Framework: Tauri v2" /> <img src="https://img.shields.io/badge/Driver-MagicAAP-1C1C1E?style=flat-square&logo=apple&logoColor=white" alt="Driver: MagicAAP" /> </p>

<p> <a href="#-features">Features</a> • <a href="#-download--install">Download</a> • <a href="#-magicaap-driver-setup">MagicAAP Setup</a> • <a href="#-demo-mode">Demo Mode</a> • <a href="#-troubleshooting">Troubleshooting</a> </p>

</div>


---

## ✨ Overview

**NativePods** brings the crisp, effortless Apple AirPods experience directly to Windows 11. Powered by a lightweight **Rust** backend and the **MagicAAP** driver, it pairs a faithful iOS/macOS-inspired interface with real everyday conveniences—from lid-open proximity popups listening mode HUD animation and 1% battery readings to ear detection and one-click audio recovery.

Built and tested with **AirPods Pro 2** as the primary target, and designed with a data-driven capability catalog to support other AirPods models seamlessly.

---

## ⚡ Why NativePods?

| Feature | Default Windows Bluetooth | NativePods |
| --- | :---: | :---: |
| Exact L / R / Case 1% Battery | ❌ | ✅ |
| ANC / Transparency / Adaptive Switching | ❌ | ✅ |
| Instant Non-Activating HUD Feedback | ❌ | ✅ |
| Lid-Open Drop-Down Connected Banner | ❌ | ✅ |
| Smart Ear Detection & Micro Fade | ❌ | ✅ |
| One-Click `Fix Audio` (A2DP / HFP Reset) | ❌ | ✅ |
| Guided Unpaired Discovery (`PairAsync`) | ⚠️ Manual | ✅ |

---
## ✨ Instant HUD Feedback

  Glanceable, non-activating feedback built for Windows 11—switch modes or reconnect without ever losing focus from games, video, or typing.
<div align="center">
  
 <img width="840" height="441" alt="nativepods" src="https://github.com/user-attachments/assets/a97a0c7f-ee6f-4588-b01c-23e9c18208d1" />


</div>

<br />

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>Top-Left · Mode Switch Pill</strong><br /><br />
      Instant visual confirmation when cycling between <b>Transparency</b>, <b>Adaptive</b>, and <b>Noise Cancellation</b>. Its dynamic width morphs around a locked center axis—zero horizontal drift—before fading out smoothly.
    </td>
    <td width="33%" valign="top">
      <strong>Bottom-Left · Compact Connected</strong><br /><br />
      A slim, unobtrusive banner displaying the <b>Connected</b> state, your AirPods model, and a live green battery ring—made for quick reconnection confirmation without cluttering your screen.
    </td>
    <td width="33%" valign="top">
      <strong>Right · Large Connected</strong><br /><br />
      A full showcase card pairing your AirPods &amp; charging case artwork with individual <b>L / R / Case</b> battery percentages and a clean <b>Connected</b> status pill.
    </td>
  </tr>
</table>

<div align="center">
  <sub>Non-activating overlays (<code>WS_EX_NOACTIVATE</code>) never steal window focus, while click-through mode pills (<code>WS_EX_TRANSPARENT</code>) never swallow your clicks.</sub>
</div>

---



## 🚀 Features

### 🎨 Layered Dark Glass Interface

* **Frosted Dark Glass & Specular Rims:** Smoked translucent slate surfaces (`rgba(26, 29, 36, 0.85–0.88)`) with true `alpha=0` window transparency, soft top-down light gradients, delicate specular edge highlights, and crisp typography—cleanly rendered with zero double borders or dark corner halos.
* **Continuous Squircle Geometry:** G2-continuous superellipse corners across the main window, popup, and flyout with optically balanced inner panel radius.
* **Pill-Shaped Listening Mode Bar:** Full capsule selector for **Transparency**, **Adaptive**, **Noise Cancellation**, and optional **Off** mode, featuring a smooth sliding frosted indicator that wraps both icon and label cleanly.
* **Chunky Volume Slider:** Bidirectional sync with Windows Master Volume and AirPods stem swipe volume.

### 🪟 Windows-Native Surfaces

* **Top-Center "Connected" Drop-Down Banner:** Smoothly slides down from the top center of the screen when your AirPods connect—showing the model, live **L / R / Case** battery status, and animations without asking for confirmation. Automatically dismisses after **2.5 s** with a gentle slide-and-fade-out (or immediately via `×`), while remaining non-activating (`WS_EX_NOACTIVATE`) so it never steals focus from games or typing.
* **Instant HUD Feedback Pill:** Click-through floating indicator (`WS_EX_TRANSPARENT`) that gives instant visual feedback when switching listening modes (ANC, Transparency, Adaptive) with smooth width morphing, drift-free centered alignment, and a fast, interruptible fade-out exit (`~200 ms`).
* **System Tray Flyout:** Single-click compact control card above the taskbar with live **L / R / Case** battery rings, `A2DP / HFP` badge, listening mode switch, volume control, and a manual **Find AirPods** action.
* **Silent Startup (`--minimized`):** Launches quietly in the system tray at Windows boot.

### 🎧 Smart Pairing & Everyday AirPods Intelligence

* **Guided AirPods Discovery & Pairing:** Detects nearby unpaired AirPods via BLE RSSI and opens a guided pairing card (including AirPods 4 instructions). Runs an on-demand **15 s** Classic Bluetooth scan using WinRT `DeviceInformation` / `PairAsync` only while open (no continuous background scanning), separates already-paired devices, and provides a one-click `ms-settings:bluetooth` fallback with automatic re-detection.
* **Live Pairing-State Sync:** Detects when AirPods are removed or unpaired in Windows, clearing stale cached device IDs and audio endpoints to transition cleanly back to an unpaired state.
* **Exact 1% Battery Monitoring:** Displays live Left, Right, and Case percentages with charging indicators and low-battery toast notifications.
* **Smart Ear Detection:** Debounced auto-pause on removal and session-aware auto-resume via Windows GSMTC media controls.
* **Micro Fade (~150 ms):** Smooth volume ramp down before pausing and ramp up when resuming.
* **Safe Volume Memory:** Remembers your AirPods' own volume separately and clamps it to a safe cap on connect.
* **One-Click `Fix Audio`:** Instantly resets stuck A2DP playback or muffled Hands-Free (HFP) mono profiles.
* **Feedback-Loop Guard & Serialized Queue:** Clean origin-tagged sync (`ui`, `windows`, `aap`, `fade`, `safe_cap`) prevents jitter and command floods.
* **Resilient Config:** Atomic `config.json` writes with `schema_version` and automatic backup/recovery if corrupted.


---

## 📦 Download & Install

1. Go to the **[Releases](https://github.com/batuylmxz/NativePods/releases)** page.
2. Under the latest release, download one of the following:
   * **Installer (`setup.exe`)** — Per-user NSIS setup installer. No admin prompt required; includes Start Menu & Desktop shortcuts and clean upgrade/uninstall support.
   * **Portable (`nativepods.exe`)** — Standalone executable (no installation needed).
3. Run the installer and launch **NativePods**.

> **Windows SmartScreen Note:** Because builds are unsigned, Windows may display *"Windows protected your PC"* on first launch. Click **More info → Run anyway** to continue.

---

## 🔌 MagicAAP Driver Setup

NativePods communicates with your AirPods using the **MagicAAP** Windows driver to unlock hardware-level features (Listening Modes, 1% battery readings, ear detection, and device controls).

* **Already installed?** Close any other AirPods companion apps (e.g., MagicPods) so they don't hold exclusive access to the driver, then connect your AirPods and open NativePods.
* **Not installed yet?** NativePods keeps its own installer per-user and will alert you in **About & Diagnostics** if the driver is missing or busy (`MagicAAP in use by another app`).
* **Diagnostics:** Open **About & Diagnostics** inside the app to inspect driver health, candidate device paths, and the capped raw RX/TX hex packet log (with one-click copy for troubleshooting).

---

## 🧪 Demo Mode

Want to explore the UI, test the lid-open popup, or check animations without AirPods connected?

Launch NativePods with the `--demo` flag:

```powershell
.\nativepods.exe --demo
```

Demo Mode is **fully isolated**—it will not alter your real Windows volume or send real low-battery toast notifications.

---

## 🛠️ Building from Source

NativePods uses **Node.js 22**, **Rust (stable)**, and **Tauri v2**.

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
* Portable: `src-tauri/target/release/nativepods.exe`

---

## 🩹 Troubleshooting

| Issue | What to try |
| :--- | :--- |
| **`MagicAAP in use by another app`** | Close MagicPods or any other AirPods utility running in the system tray, then restart NativePods. |
| **Connected, but no sound / muffled mono audio** | Use the one-click **`Fix Audio`** button from the system tray menu or **Audio & Routing**. |
| **Lid-open popup doesn't appear** | Verify Bluetooth is enabled, make sure your AirPods are trusted, and check that you aren't in a fullscreen game/video with suppression active. |
| **Unexpected battery or mode values** | Open **About & Diagnostics** and copy the raw packet hex log to inspect the live packets from your AirPods model. |

---

## 📝 Disclaimer

NativePods is an independent, unofficial open-source companion app for Windows. It is not affiliated with, endorsed by, or sponsored by Apple Inc. *AirPods*, *AirPods Pro*, *iOS*, and *macOS* are trademarks of Apple Inc.
