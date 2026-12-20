# Game Compatibility Reporter for Linux

Game Compatibility Reporter is a free, open-source Linux desktop app for troubleshooting game crashes, black screens, audio glitches and performance problems. Run 15 read-only checks, review your system details and share a **Markdown** or **JSON** report with a support team.

The app checks graphics and audio devices, looks for Steam and Proton in common locations, and lets you include a log excerpt. It helps document a problem you encountered. It does not predict whether a game will run.

[Project website](https://ibrahim3678.github.io/game-compatibility-reporter/) · **[Download the latest release](https://github.com/Ibrahim3678/game-compatibility-reporter/releases/latest)** · [Installation](INSTALL.md) · [Usage](USAGE.md) · [Build and test](BUILDING.md)

![Game Compatibility Reporter showing the five groups of diagnostic checks](docs/overview.png)

## Download Game Compatibility Reporter for Linux

| Linux desktop | Download | Installation |
| --- | --- | --- |
| Ubuntu or Debian | [AMD64 package](https://github.com/Ibrahim3678/game-compatibility-reporter/releases/download/v0.1.2/game-compatibility-reporter_0.1.2-1_amd64.deb) | Local package with APT |
| Fedora | [x86-64 RPM](https://github.com/Ibrahim3678/game-compatibility-reporter/releases/download/v0.1.2/game-compatibility-reporter-0.1.2-1.x86_64.rpm) | Local package with DNF |
| Arch Linux | [Pacman package](https://github.com/Ibrahim3678/game-compatibility-reporter/releases/download/v0.1.2/game-compatibility-reporter-0.1.2-1-x86_64.pkg.tar.zst) | Local package with Pacman |
| Per-user setup | [Graphical installer](https://github.com/Ibrahim3678/game-compatibility-reporter/releases/download/v0.1.2/Game-Compatibility-Reporter-0.1.2-x86_64.run) | Install, repair or remove without root |

Choose one method. The portable release targets x86-64 desktops with GTK 3.24 and glibc 2.34 or later. See the [install guide](INSTALL.md) for terminal commands and [test coverage](BUILDING.md#scope-of-verification) for limits.

## Make your first report

1. Open **Game Compatibility Reporter**. Try **Load demo data** to explore a fictional report, then clear it.
2. Select **Collect system info** to check your operating system, CPU, memory, graphics, audio and runtime availability. Expand a group to inspect its methods and results.
3. Select **Add a game** and describe the problem. Add the game folder if you want a free space check.
4. Optionally preview a **log file** or capture a trusted executable's output. Confirm what to include.
5. Choose **Review report**. Check the privacy masks and edit any fields you want to change.
6. Choose Markdown or JSON, then **Copy report** or **Export report**.

## Privacy

Collection and export run locally. There is no telemetry, automatic upload, background service or account requirement. The app does not read private launcher manifests. Redaction is a best-effort filter. Inspect the entire preview and never include credentials, keys or environment dumps.

A program you launch for capture can access files and the network with your permissions. Prefer an existing log for games that need launcher arguments. [Read the capture and privacy guidance](USAGE.md).

## License and credits

Copyright © 2026 Ibrahim3678 and Game Compatibility Reporter contributors. The project's own code, documentation and original artwork are available under the [MIT License](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.txt) for dependency terms.

This is an independent project. Game, launcher and distribution names identify compatibility checks or installation targets. Their owners do not sponsor or endorse this project.
