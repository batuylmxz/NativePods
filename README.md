<div align="center">

<img src="src-tauri/icons/icon.png" alt="NativePods Logo" width="220" height="220" />

<h1>NativePods</h1>

<p><strong>Your AirPods, right at home on Windows.</strong></p>

<img width="1200" height="675" alt="IMG_5023" src="https://github.com/user-attachments/assets/951f3cc0-2bf0-4df7-a3c9-7cb7e099593f" />
<img width="1280" alt="NativePods — The seamless, native AirPods experience on Windows 11" src="YOUR_HERO_GIF_URL" />

<p>
  <img src="https://img.shields.io/badge/Platform-Windows%2011-0078D6?style=flat-square&logo=windows11&logoColor=white" alt="Platform: Windows 11" />
  <img src="https://img.shields.io/badge/Core-Rust-000000?style=flat-square&logo=rust&logoColor=white" alt="Core: Rust" />
  <img src="https://img.shields.io/badge/Framework-Tauri%20v2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Framework: Tauri v2" />
  <img src="https://img.shields.io/badge/Driver-MagicAAP-1C1C1E?style=flat-square&logo=apple&logoColor=white" alt="Driver: MagicAAP" />
</p>

<p>
  <a href="#-everything-at-a-glance">Highlights</a> •
  <a href="#-features">Features</a> •
  <a href="#-download--install">Download</a> •
  <a href="#-magicaap-driver-setup">MagicAAP Setup</a> •
  <a href="#-demo-mode">Demo Mode</a> •
  <a href="#-troubleshooting">Troubleshooting</a>
</p>

</div>

---

## ✨ Overview

**NativePods** brings the calm, familiar Apple AirPods experience to Windows 11—built to feel like something that shipped right inside the OS. Powered by a lightweight **Rust + Tauri v2** core and the **MagicAAP** driver, it pairs an interface you already know from iOS and macOS with practical everyday details: lid-open proximity popups, listening mode HUD feedback, exact 1% battery readings, smooth ear detection with micro-fade, and one-click audio recovery.

If you've wanted an independent Windows counterpart to the clean experience apps like LibrePods bring to Android—without heavy virtual audio drivers, background `usbip` services, or local AI microphone pipelines—NativePods keeps its scope focused on fast controls and distraction-free feedback.

Primary testing is done on **AirPods Pro 2**, backed by a data-driven capability catalog designed to adapt cleanly across other AirPods models. No AirPods handy? You can explore the full interface safely with [Demo Mode](#-demo-mode).

---

## ⚡ Why NativePods?

| Feature | Default Windows Bluetooth | NativePods |
| --- | :---: | :---: |
| Exact L / R / Case 1% Battery | ❌ | ✅ |
| ANC / Transparency / Adaptive / Optional Off | ❌ | ✅ |
| Non-Activating, Click-Through HUD Overlays | ❌ | ✅ |
| Ear Detection + Micro Fade (~150 ms) | ❌ | ✅ |
| Safe Volume Memory & Connect Cap | ❌ | ✅ |
| One-Click `Fix Audio` (A2DP / HFP Reset) | ❌ | ✅ |
| On-Demand Guided Pairing (`PairAsync`) | ⚠️ Manual | ✅ |
| Isolated Demo Mode (`--demo`) | ❌ | ✅ |

---

## 👀 Everything at a Glance

<div align="center">
  <img width="1120" height="630" alt="IMG_5022" src="https://github.com/user-attachments/assets/66ffec9a-9264-4f2c-a718-3f3bcc62e46d" />
  <img width="100%" alt="Everything your AirPods need on Windows — Noise control, Battery rings, Ear detection, Lid-open popups, Glass or Solid" src="YOUR_BENTO_GIF_URL" />
  <br />
  <sub>One-click noise control • Live battery rings • Ear detection • Compact &amp; large lid-open popups • <b>Solid</b> &amp; <b>Glass</b> appearances</sub>
</div>

---

## 🖥️ Instant HUD Feedback

Glanceable overlays built for Windows 11—switch modes or reconnect without losing focus from games, video, or typing.

<div align="center">
  <img width="840" height="441" alt="NativePods HUD feedback previews" src="https://github.com/user-attachments/assets/a97a0c7f-ee6f-4588-b01c-23e9c18208d1" />
</div>

<br />

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>Mode Switch Pill</strong><br />
      <sub>(top-left in preview)</sub><br /><br />
      Instant visual confirmation when cycling between <b>Transparency</b>, <b>Adaptive</b>, and <b>Noise Cancellation</b>. Morphs around a locked center axis—zero horizontal drift—before a fast, interruptible fade-out (<code>~200 ms</code>).
    </td>
    <td width="33%" valign="top">
      <strong>Compact Connected</strong><br />
      <sub>(bottom-left in preview)</sub><br /><br />
      A minimal banner showing your <b>earbuds only</b> (no case clutter), the <b>Connected</b> state, your model name, and live battery status—built for quick reconnection checks.
    </td>
    <td width="33%" valign="top">
      <strong>Large Connected</strong><br />
      <sub>(right in preview)</sub><br /><br />
      A full showcase card pairing your AirPods &amp; charging case artwork with animated previews, individual <b>L / R / Case</b> battery percentages, and a clean <b>Connected</b> status pill.
    </td>
  </tr>
</table>

<div align="center">
  <sub>Connected popups use <code>WS_EX_NOACTIVATE</code> so they never steal focus, auto-dismissing after <b>2.5 s</b> (or immediately via <code>×</code>). Mode pills add <code>WS_EX_TRANSPARENT</code> so clicks pass straight through.</sub>
</div>

---

## 🚀 Features

### 🎨 Built to Feel Native

* **Familiar Apple Design:** Inspired directly by iOS and macOS—clean proportions, calm typography, and a layout you already know by heart, so managing your AirPods on Windows feels built-in rather than bolted on.
* **Solid & Optional Glass:** Launches with a clean **Solid** look by default, with an optional **Glass** style in settings if you prefer a softer, translucent finish that blends with your desktop.
* **The Controls You Expect:** A familiar capsule selector for **Transparency**, **Adaptive**, **Noise Cancellation**, and optional **Off**, alongside a volume slider that stays naturally in sync with Windows and stem swipes.

### 🎧 Everyday AirPods Intelligence

* **Smart Ear Detection + Micro Fade:** Debounced auto-pause on removal and session-aware auto-resume via Windows GSMTC media controls, paired with a smooth **~150 ms volume fade** down/up instead of abrupt cuts.
* **Safe Volume Memory:** Tracks your AirPods' volume separately from your speakers and enforces a safe cap on connect so you never get blasted unexpectedly.
* **Smooth Volume Sync:** Jitter-free bidirectional sync across the UI slider, Windows Master Volume, and AirPods stem swipe volume.
* **Exact 1% Battery & Alerts:** Live Left, Right, and Case percentages with charging states and low-battery toast notifications.
* **One-Click `Fix Audio`:** Instantly resets stuck A2DP playback or muffled Hands-Free (HFP) mono profiles right from **Audio & Routing** or the tray menu.

### 🪟 Windows-Native Control & Pairing

* **System Tray Flyout:** Single-click compact control card above the taskbar with live **L / R / Case** battery rings, `A2DP / HFP` badge, listening mode switch, volume slider, **Disconnect**, and **Find AirPods**.
* **On-Demand Guided Pairing:** Detects nearby unpaired AirPods via BLE RSSI and opens a guided pairing card (including AirPods 4 steps). Runs a **15 s** Classic Bluetooth scan using WinRT `DeviceInformation` / `PairAsync` only while open—no continuous background scanning—with a one-click `ms-settings:bluetooth` fallback.
* **Automatic Pairing-State Sync:** Detects when AirPods are removed or unpaired in Windows and transitions cleanly back to the idle state.
* **Silent Startup (`--minimized`):** Starts quietly in the system tray at Windows boot.

---

## 📦 Download & Install

1. Go to the **[Releases](https://github.com/batuylmxz/NativePods/releases)** page.
2. Under the latest release, download one of the following:
   * **Installer (`NativePods_<version>_x64-setup.exe`)** — Per-user NSIS setup installer. No admin prompt required; includes Start Menu & Desktop shortcuts and clean upgrade/uninstall support.
   * **Portable (`nativepods.exe`)** — Standalone executable (no installation needed).
3. Run the installer and launch **NativePods**.

> **Windows SmartScreen Note:** Because builds are unsigned, Windows may display *"Windows protected your PC"* on first launch. Click **More info → Run anyway** to continue.

---

## 🧭 Set Up in Three Steps

<div align="center">
  
  <img width="1120" height="490" alt="IMG_5024" src="https://github.com/user-attachments/assets/a7182b72-5d94-45f9-b5dc-0abfd474ad45" />
  <img width="100%" alt="NativePods guided 3-step setup — Welcome, Connect your AirPods, Ready to go" src="YOUR_SETUP_GIF_URL" />
</div>

<br />

<table>
  <tr>
    <td width="33%" valign="top">
      <strong>1. Welcome</strong><br /><br />
      A quick, clutter-free guided start the first time you open NativePods.
    </td>
    <td width="33%" valign="top">
      <strong>2. Connect your AirPods</strong><br /><br />
      Open the case lid and hold the back button until the light flashes white, then pair using <b>Find AirPods</b>.
    </td>
    <td width="33%" valign="top">
      <strong>3. Ready to go</strong><br /><br />
      Toggle <b>Start with Windows</b> if you want it ready at boot, hit <b>Get Started</b>, and live battery and controls sit right in your tray.
    </td>
  </tr>
</table>

---

## 🔌 MagicAAP Driver Setup

NativePods uses the **MagicAAP** Windows driver to communicate with your AirPods and unlock hardware-level features (listening modes, 1% battery readings, ear detection, and device controls).

* **Already installed?** Close any other AirPods companion app (such as MagicPods) so it doesn't hold exclusive access to the driver, then connect your AirPods and launch NativePods.
* **Not installed yet?** NativePods installs strictly per-user and will notify you in **About & Diagnostics** if MagicAAP is missing or busy (`MagicAAP in use by another app`).
* **Diagnostics:** Open **About & Diagnostics** inside the app to inspect driver health, candidate device paths, and the capped raw RX/TX hex packet log (with one-click copy for troubleshooting).

---

## 🧪 Demo Mode

Want to preview the UI, test the connected popups, or check animations without AirPods connected?

Launch NativePods with the `--demo` flag:

```powershell
.\nativepods.exe --demo
```

Demo Mode is **fully isolated**—it will not alter your real Windows volume or send real low-battery toast notifications.

---

## 🛠️ Building from Source

NativePods uses **Node.js 22**, **Rust (stable)**, and **Tauri v2**. Model artwork assets are fetched into `public/models/` via `scripts/fetch-assets.mjs`.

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
| **Connected, but no sound / muffled mono audio** | Click **`Fix Audio`** in the system tray menu or under **Audio & Routing**. |
| **Connected popup doesn't appear** | Verify Bluetooth is enabled, make sure your AirPods are trusted, and check whether fullscreen suppression is active. |
| **Unexpected battery or mode values** | Open **About & Diagnostics** and copy the raw packet hex log to inspect live packets from your AirPods model. |

---

## 🙏 Acknowledgements

A huge thank you to the **MagicAAP** project for the Windows driver that makes hardware-level AirPods features—listening modes, exact 1% battery readings, ear detection, and device controls—possible. NativePods simply wouldn't exist without it.

---

## 📝 Disclaimer

NativePods is an independent, unofficial open-source companion app for Windows and is not affiliated with, endorsed by, or sponsored by Apple Inc. *AirPods*, *AirPods Pro*, *iOS*, and *macOS* are trademarks of Apple Inc.
