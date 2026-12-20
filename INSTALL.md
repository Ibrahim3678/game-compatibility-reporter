# Install Game Compatibility Reporter

Download **one** installer from [GitHub Releases](https://github.com/Ibrahim3678/game-compatibility-reporter/releases/latest). Use a 64-bit x86 Linux desktop. The release targets GTK 3.24 and glibc 2.34 or later. ARM builds are unavailable.

Run the commands below in the directory containing your download. The installers are unsigned. The optional SHA256SUMS file lets you compare downloaded files with the release checksums.

## Per-user installation

The graphical installer works offline when GTK 3 and its dependencies are present. Run it as your normal desktop user.

```sh
chmod +x Game-Compatibility-Reporter-0.1.2-x86_64.run
./Game-Compatibility-Reporter-0.1.2-x86_64.run
```

Choose **Install**, then **Open app**. Search your application menu for **Game Compatibility Reporter**. Reopen the same installer to repair missing files or uninstall it.

Terminal alternatives are available for the same installer.

```sh
./Game-Compatibility-Reporter-0.1.2-x86_64.run --install
./Game-Compatibility-Reporter-0.1.2-x86_64.run --check
```

To remove this installation later, run `./Game-Compatibility-Reporter-0.1.2-x86_64.run --uninstall`. The app lives in ~/.local/bin. Launcher, icon and documentation files live under XDG_DATA_HOME, normally ~/.local/share. Your exported reports are preserved.

## Ubuntu and Debian

```sh
sudo apt install ./game-compatibility-reporter_0.1.2-1_amd64.deb
```

Remove with `sudo apt remove game-compatibility-reporter`.

## Fedora

```sh
sudo dnf install ./game-compatibility-reporter-0.1.2-1.x86_64.rpm
```

Remove with `sudo dnf remove game-compatibility-reporter`.

## Arch Linux

Use the per-user installer or install the Pacman package.

```sh
sudo pacman -U ./game-compatibility-reporter-0.1.2-1-x86_64.pkg.tar.zst
```

Remove the Pacman package with `sudo pacman -R game-compatibility-reporter`.

## First launch and troubleshooting

- Search your application menu, run `game-compatibility-reporter` for system packages or run `~/.local/bin/game-compatibility-reporter` for the per-user installation. Reopen your launcher if its list is cached.
- A missing GTK library usually means the desktop runtime is incomplete. Use your distribution's native package to resolve dependencies. Package managers may need network access. Install pciutils if you want PCI graphics and driver checks.
- Run the app as your normal desktop user. No daemon, root session or online account is required.
- An existing per-user copy can take priority over a system package. Use the original installer to remove older per-user releases before changing versions or installation methods. Setup leaves different or modified files alone.
- Before sharing data, read [How to use the app](USAGE.md). For source builds and test coverage, see [Building and testing](BUILDING.md).
