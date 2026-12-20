# Create a troubleshooting report

Open **Game Compatibility Reporter** from your application launcher. To explore without reading your system, choose **Load demo data**. This replaces the current draft after confirmation. Choose **Clear collected data** to leave the demo.

## 1. Collect diagnostics

Select **Collect system info**. Expand any group to see the data, method and status of each check. A successful check means the tool obtained data. It does not mean the game is compatible.

- **Failed** means a command, read or parser failed. **Copy errors** copies the failed checks with default masks.
- **Skipped** means a check lacked a source or an optional selection. A missing game directory is normal until you select one.
- Collecting again replaces the system fields, including any changes you made to them.

## 2. Describe the game and problem

Select **Add a game**. Fill in the title, launcher, app ID and compatibility runtime if known. In the description, explain how to reproduce the problem, what you expected, what actually happened and when it began.

> Starting a new game after the opening menu gives me a black screen. The music continues. This happens on every launch since the last game update. Windowed mode works.

**Choose folder** checks available disk space. The app omits the directory from report metadata. Select only a local folder and avoid including private paths in your description.

## 3. Include a log or launch output if useful

For games managed by a launcher, start with **Capture launch output → Select log file**. Choose a regular UTF-8 text excerpt no larger than 128 KiB. Read the filtered preview. **Include output** replaces the previous confirmed excerpt. **Discard** keeps the previous one. Unconfirmed output is excluded.

To run a standalone program, choose **Capture launch output** within that page. Select a trusted executable. Review the path before confirming. Setup arguments and launcher flags are not supported. The app starts the program in its own directory with no arguments, closed standard input and a limited environment. It records stdout and stderr separately, including any output from children that inherit those pipes.

**The selected program runs with your permissions.** It can access files and the network. Stop, the 60-second limit or the combined 128 KiB limit ends the direct process and discards the attempt. Child processes may continue running. Use an existing log when a game needs special launch options.

## 4. Review and redact

Select **Review report**. Inspect the Markdown or JSON preview from top to bottom. Five masks are enabled by default for home paths, usernames, hostnames, IP addresses and serials or IDs. Unchecking a mask reveals matching details in both formats. **Reset filters** restores the defaults.

**Edit fields** changes one field at a time in the shared draft. Applying an edit replaces the original with the displayed text, including any masks. Clearing a field marks it skipped.

Suspected credential, assignment and command lines are filtered separately. Filtering can miss unfamiliar formats or remove useful content. Never enter passwords, private keys, tokens, cookies, environment dumps or command lines. Check the final text for identifiers, game chat and timestamps before sharing.

## 5. Save or copy

Choose **Copy report** or **Export report**. Select a new filename. Export refuses to overwrite files. To save both versions, switch formats, inspect the new preview and export again.

The app does not send the report anywhere. Attach it yourself to a trusted issue or support thread. Filesystem backups, cloud-synced folders, clipboard managers and desktop recent-file history can retain data. **Clear collected data** clears the in-memory draft and selections. Saved files and clipboard history remain.
