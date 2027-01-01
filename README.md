<div align="center">

<img src="docs/simge.png" width="96" alt="">

# Stratus Bridge

**English** · [Türkçe](README.tr.md)

Use the SteelSeries Stratus+ controller on Windows as an Xbox controller **over Bluetooth**.

[![Latest version](https://img.shields.io/github/v/release/KayaJR356/stratus-bridge?label=version&color=2a9d8f)](https://github.com/KayaJR356/stratus-bridge/releases/latest)
![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-4a5a63)

**[Download the latest version](https://github.com/KayaJR356/stratus-bridge/releases/latest/download/stratus-bridge.exe)** · [Release notes](https://github.com/KayaJR356/stratus-bridge/releases) · [Report a bug](https://github.com/KayaJR356/stratus-bridge/issues/new/choose)

<img src="docs/en/controller.png" width="640" alt="Screen showing the live state of the controller">

</div>

When the Stratus+ connects to Windows over Bluetooth, it shows up as a generic game controller, and many games do not recognize it. Stratus Bridge reads the controller and passes its input to games as an Xbox 360 controller.

## Features

- **Full support:** All buttons, analog triggers, sticks, D-pad and Home
- **Game profiles:** Separate button layout and stick settings for each game, applied when the game comes to the front
- **Stick settings:** Dead zone, response curve, inverted axis, trigger range, and calibration for drifting sticks
- **Status:** Battery percentage, low battery warning, connection and profile notifications
- **Home shortcuts:** Volume, play/pause and screenshots (optional)
- **No double input:** Hides the real controller from Steam and games (optional)
- **Automatic updates:** New versions install without interrupting your game
- **English and Turkish interface:** Follows your Windows language. You can change it under **Settings > Language**

| Buttons | Sticks & triggers | Settings |
|---|---|---|
| ![Buttons](docs/en/buttons.png) | ![Sticks & triggers](docs/en/sticks.png) | ![Settings](docs/en/settings.png) |

## Installation

1. Pair the controller in the Windows Bluetooth settings.
2. Download `stratus-bridge.exe` from the [Releases](https://github.com/KayaJR356/stratus-bridge/releases/latest) page, put it in a folder where it can stay, and open it. Use one of your own folders instead of Program Files, or the app will not be able to update itself.
3. If the app asks for a driver, press **Download and install** and finish the setup.

The app is not signed, so Windows may show a warning the first time you open it. When you close the window, the app keeps running as an icon next to the clock. To close it completely, right-click the icon and choose **Quit**.

### Drivers

| Driver | Version | Purpose |
|---|---|---|
| [ViGEmBus](https://github.com/nefarius/ViGEmBus) | 1.22.0 | Virtual Xbox controller (required) |
| [HidHide](https://github.com/nefarius/HidHide) | 1.5.230 | Hides the real controller (optional, needs a restart) |

Setup does not start if the SHA-256 of the downloaded installer does not match the one in the app.

To hide the real controller, turn on **Settings > Hide the real controller from other programs**.

## Game profiles

1. Start the game, then go back to the Stratus Bridge window.
2. On the **Buttons** or **Sticks & triggers** tab, press **Add game** and pick the game.
3. Change the buttons and settings. While the Stratus Bridge window is in front, the selected profile is active so you can try it.

Games without a profile use the **General** profile.

## Stick calibration

If a stick drifts when you are not touching it, press **Sticks & triggers > Calibrate**, then push both sticks all the way and let go, three times. The app measures the center again and suggests a dead zone. The center applies to all profiles.

## Updates

The app finds new versions on the [Releases](https://github.com/KayaJR356/stratus-bridge/releases) page and installs them itself.

- It checks at startup and every six hours, and downloads new versions in the background.
- It does not interrupt your game. It switches to the new version when the window is closed and the controller has been disconnected for at least two minutes.
- If you do not want to wait, press **Restart** when it appears in the window.
- The download is checked against the SHA-256 from GitHub and the version number, then test-started on your PC. If any check fails, it is not installed.
- You can turn this off with **Settings > Update automatically**, or check yourself with **Check for updates**.

Automatic updates arrived in 0.4.0. If you have an older version, download the new one manually once. Versions 0.5.0 and 0.5.1 crash at startup on some PCs. If you have one of these, download the latest version manually too.

## Known limits

- The controller has no vibration.
- The battery percentage comes from Windows. If Windows does not report it for the controller, it is not shown.
- ViGEmBus is no longer developed.
- Games with strict anti-cheat may not accept virtual controllers.
- Only 64-bit Windows 10 and 11 are supported.
- The app is only for Bluetooth. When the controller is plugged in with a cable, Windows already sees it as an Xbox controller.

## Contributing

Build and release steps are in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE). `vendor/eframe` keeps its own license (MIT or Apache-2.0).

This is an independent project. It is not affiliated with SteelSeries, Microsoft or Nefarius.
