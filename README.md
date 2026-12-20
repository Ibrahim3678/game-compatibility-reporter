# Game Compatibility Reporter

Turn a Linux game crash, black screen, audio glitch or performance problem into a troubleshooting report. Review every field, remove personal details and export **Markdown** for a support request or **JSON** for tools.

## Installation

The 0.1.2 files are being prepared for [GitHub Releases](https://github.com/Ibrahim3678/game-compatibility-reporter/releases). Once available, download one installer for your x86-64 Linux desktop. The portable build requires GTK 3.24 and glibc 2.34 or newer. Run the matching command in your download directory.

| Desktop | Command |
| --- | --- |
| Ubuntu or Debian | `sudo apt install ./game-compatibility-reporter_0.1.2-1_amd64.deb` |
| Fedora | `sudo dnf install ./game-compatibility-reporter-0.1.2-1.x86_64.rpm` |
| Arch Linux | `sudo pacman -U ./game-compatibility-reporter-0.1.2-1-x86_64.pkg.tar.zst` |

For a per-user installation, run the following as your normal desktop user. Choose **Install** and then **Open app**. Reopen the same installer to repair or remove it.

~~~sh
chmod +x Game-Compatibility-Reporter-0.1.2-x86_64.run
./Game-Compatibility-Reporter-0.1.2-x86_64.run
~~~

## Make your first report

1. Open **Game Compatibility Reporter** from your application launcher. Try **Load demo data** to explore a fictional report, then clear it.
2. Select **Collect system info**. Expand each group to inspect the methods and results.
3. Select **Add a game**. Enter the title, launcher, runtime and steps to reproduce the problem. Select the game folder for a free space check.
4. Optionally preview an existing **log file** or capture output from a trusted executable. Confirm what to include.
5. Choose **Review report**. Check the privacy masks and edit any fields you want to change.
6. Choose Markdown or JSON, then **Copy report** or **Export report**.

Diagnostics and export run locally. Review the entire preview before sharing. Automatic masking can miss private details. A program you launch for capture runs with your permissions and can access files and the network.

## License

The [MIT License](LICENSE) covers the project's original code, documentation and artwork. Dependencies retain their own licenses. This independent project has no affiliation with game, launcher or distribution vendors.
