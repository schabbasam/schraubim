## Download

| System | File |
| --- | --- |
| Linux (x86_64) | `schraubim-linux-x86_64.tar.gz` |
| Windows (x86_64) | `schraubim-windows-x86_64.zip` |
| macOS (Intel + Apple Silicon) | `schraubim-macos-universal.tar.gz` |

## How to run

**Linux:** `tar -xzf schraubim-linux-x86_64.tar.gz`, then `cd schraubim-linux-x86_64 && ./schraubim`. If it won't start, run `chmod +x schraubim` first.

**Windows:** unzip the file and double-click `schraubim.exe`. If SmartScreen warns you, click "More info", then "Run anyway" (the build is unsigned).

**macOS:** `tar -xzf schraubim-macos-universal.tar.gz`, then `cd schraubim-macos-universal && ./schraubim`. The build is unsigned, so if macOS blocks it, allow it with `xattr -d com.apple.quarantine schraubim`, or right-click the file and choose Open.

## Your data

The user data, including the tasks and settings, is saved automatically in `data.json`. The path depends on the operating system:
- Linux: `~/.local/share/schraubim/`
- Windows: `%APPDATA%\schraubim\`
- macOS: `~/Library/Application Support/schraubim/`

The web preview saves nothing.

## The web preview

There is a web preview available under: https://schabbasam.github.io/schraubim
*Note:* The app is primarily made to run natively on your device. The website is just the app compiled to webassembly to showcase the features. That is why it may have some strange problems I'm not aware of.

