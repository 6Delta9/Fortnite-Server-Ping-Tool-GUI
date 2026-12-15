<div align="center">

<img src="assets/app-icon.png" alt="Fortnite Ping Tester Icon" width="72" height="72" />

# Fortnite Ping Tester

**A fast, lightweight, portable Windows desktop tool to find your best Fortnite matchmaking region.**

[![Download Portable EXE](https://img.shields.io/badge/Download-FortnitePingTester.exe-2DD4BF?style=for-the-badge)](dist/FortnitePingTester.exe)

</div>

---

## Quick Start

1. Download [**`dist/FortnitePingTester.exe`**](dist/FortnitePingTester.exe) (~5 MB, standalone portable Windows executable).
2. Double-click to run — **no installer, no Python, and no console window**.
3. The app automatically runs a quick latency scan on launch and tells you **which Fortnite matchmaking region to pick in-game** (`NA-East`, `NA-Central`, `NA-West`, `Europe`, `Middle East`, `Brazil`, `Asia`, or `Oceania`).

## Features

- **Zero-Friction, Checkbox-Free UI:** Opens and tests automatically. No checkboxes or cluttered settings dialogs.
- **Exact Fortnite Region Recommendation:** Highlights your lowest-latency, lowest-loss server at the top with a plain-English quality rating (`EXCELLENT`, `GOOD`, `FAIR`, `HIGH PING`) and the matching in-game Fortnite region setting.
- **Quick (5 pings) & Full (10 pings) Modes:** Fast ~3-second scan by default, or switch to **10 pings** for deeper stability and jitter testing.
- **Region Filter Tabs & Instant Sorting:** Filter across `All`, `N. America`, `Europe`, `Middle East`, `Brazil`, `Asia`, and `Oceania`, and sort by **Best Ping** or **Region**.
- **Live Telemetry & Sparklines:** Real-time 4-bar signal meters, per-probe latency sparklines with timeout markers, min–max range, jitter, and packet loss.
- **One-Click Row Re-Ping:** Click any server row or its **Ping** button to re-test that single data center on demand.
- **One-Click Clipboard Report & Clear:** Copy a formatted summary (including your recommended Fortnite region) or reset results cleanly after changing networks/VPN.
- **Native Windows ICMP:** Uses the Windows IP Helper API (`iphlpapi`) directly in Rust — no `ping.exe` subprocesses.

## Keyboard Shortcuts

| Key | Action |
| :--- | :--- |
| `Space` | Start / Stop ping test |
| `1` – `7` | Switch region filter tab |
| `Q` | Toggle Quick (5 pings) / Full (10 pings) |
| `S` | Toggle sort order (Best Ping / Region) |
| `Esc` | Stop active test |

## Build from Source

Requires the [Rust stable toolchain](https://rustup.rs/) and Visual C++ Build Tools on Windows:

```powershell
./build-portable.ps1
```

The optimized release executable (with the embedded application icon) is created at `dist/FortnitePingTester.exe`.

## Notes

The tool measures ICMP echo latency to Epic's regional ping endpoints. A timeout means no ICMP reply was received (for example, due to local firewall rules or ICMP rate-limiting); it does not prove a server or Fortnite is offline. In-match routing and latency can differ.
