# Changelog

All notable changes to Dev Cleaner are documented here. The project follows
[Semantic Versioning](https://semver.org/): MAJOR for breaking changes, MINOR
for new features, PATCH for fixes. Release notes on GitHub are taken from the
section matching the tag.

## [Unreleased]

## [0.7.6] - 2026-12-03

### Fixed
- **Memory** on macOS no longer reads "0 B free" when the memory compressor is busy. Free memory now counts free, inactive and purgeable pages from the kernel directly, so the sidebar badge, the pressure history and the committed figure are right under pressure.
- **Memory** on macOS shows how much RAM the compressor holds; it used to show "—".

## [0.7.5] - 2026-11-30

### Changed
- **Projects** lists the folders and drives it scans in a Places column. Adding a folder or a drive no longer starts a scan; the button says how many places it will scan, and a new place says "Not scanned yet" until it has been.
- Each place shows what was found there, and clicking it narrows the list to that place, with a button to scan just that place. Everywhere shows them all.
- A place can be unticked to skip it without removing it from the list.
- Add a whole drive opens a list of this machine's drives with their free space, so you pick one drive. It used to add every drive chosen in Settings at once.
- A folder inside another listed place says it is covered by that place, and is no longer walked twice.

## [0.7.4] - 2026-11-30

### Changed
- Dev Cleaner itself uses far less CPU while open: about 9% of one core instead of 36% with the window showing, and 8% instead of 46% when minimized (measured over a minute on a Windows machine with 500 processes). Memory use is unchanged.
- The CPU, memory and disk figures no longer redraw the whole window every second and a half; only the parts that show them update.
- The live figures are read off the window's thread, so the window no longer stalls briefly on each update, and they no longer refresh every process just to count them.
- Windows: the compressed-memory figure starts PowerShell every 30 seconds while you're looking at the app and every 5 minutes otherwise, instead of every 15 seconds all the time.
- Pages that check the process list share one reading instead of each taking their own, and a slow reading is no longer started again before the last one finishes.

## [0.7.3] - 2026-11-28

### Changed
- Scoop gets new versions within minutes of a release instead of waiting for the bucket's hourly check, which GitHub often delays for hours (0.7.1 never reached Scoop).
- Updated the toolchain and libraries: Vite 8 (the front end now builds in a quarter of a second), lucide-react 1, marked 18, motion 14, Tauri 2.12.7, ureq 3, zip 9, windows-sys 0.61, dirs 7, base64 0.23 and starship-battery 0.12. Nothing should look or behave differently.
- Release builds use the Node 24 versions of GitHub's checkout, setup-node and upload-artifact actions.

## [0.7.2] - 2026-11-28

### Fixed
- **Responsiveness › Quieter editor file watching** broke `settings.json` for strict JSON tools such as jq: it wrapped its keys in `// dev-cleaner:begin/end` comment lines. The editors accept comments, but scripts and other tools reading the file did not. It now adds plain JSON with no comments and follows the file's indentation and line endings. If an earlier version left the comment lines, the tweak shows as available again, and Apply removes them and keeps your settings. Undo takes out only the keys it added, and leaves any you changed since.
- Keys inside a language block (`"[typescript]": { … }`) were taken for top-level settings, so the tweak skipped a setting you hadn't actually made.
- A `.wslconfig`, `settings.json` or Codex `config.toml` that exists but can't be read (UTF-16 from PowerShell 5's `Out-File`, or no access) was treated as empty and overwritten. It is now left alone, with a note saying why.
- `.wslconfig` edits keep Windows line endings, and a UTF-8 BOM no longer hides the first `[wsl2]` section.

## [0.7.1] - 2026-11-28

### Fixed
- macOS: the app started but its window never appeared. The window is created hidden and shown after the first paint, which a hidden macOS web view never reaches. It now shows on a timer as well, and the app shows it itself if the page hasn't after 3 seconds.

## [0.7.0] - 2026-11-12

### Added
- **Space**: see where a drive's space went. A fast scan of a whole drive or folder draws a nested map of folders, coloured by what they are (rebuildable cache, has a fix, your files, apps, Windows). Click to inspect, double-click to open a folder. Each item says what it is, how much of the drive it takes, its largest contents, and where to clean it. Findings such as an oversized pagefile, old drivers or phone photos synced by Phone Link are listed with what they would free. Nothing is deleted from this page.
- **Memory pressure**: Memory now leads with how hard the system is working for memory (Low, Moderate, High) from committed memory, free RAM and paging, with a 1 h / 3 h / 8 h chart, the apps whose memory keeps growing, and tips that fit what is happening right now. Slow spells are remembered for 7 days.
- **Processes › Orphaned**: dev processes left running after the editor, terminal or agent that started them closed (MCP servers, language servers, dev servers), grouped and ready to end together. The WSL VM shows how much of its memory is Linux page cache, with Reclaim cache and Shut down WSL, and Docker containers can be stopped from the same tab.
- **System junk › Deep clean** (Windows): superseded driver packages (the newest of each is always kept, and drivers in use refuse removal), unused Windows Installer files (moved to a quarantine folder you can restore from, not deleted), a pagefile size advisor, and the component store cleanup with an optional reset. Everything runs after one UAC prompt.
- **Responsiveness**: reversible settings that keep Windows quick under a heavy dev load: WSL hands back memory it no longer uses, quieter VS Code / Cursor / Windsurf file watching, the High performance power plan, fewer animations and no transparency. Each shows the evidence from this PC, the exact change, and can be undone from History. It also lists what is already right and popular tweaks it deliberately skips.
- Definitions: NVIDIA's installer download caches under System junk.

## [0.6.0] - 2026-11-11

### Added
- The Overview's CPU, Memory and Disk cards open Processes, Memory and Disk cleanup.
- Memory shows how much RAM is free right in the sidebar.
- Microsoft Store package: every release also builds an MSIX for the Store. About shows "Microsoft Store" for Store installs and sends updates there.
- A privacy policy (`PRIVACY.md`).

### Changed
- The sidebar is grouped into Clean up, Manage and Machine sections that fold away and stay folded. Memory moves up under Overview, Configs joins Manage, and the sidebar is a little wider. Ctrl/Cmd + 1..9 follows the new order.
- The sidebar no longer counts open ports; the status bar still lists them.

### Fixed
- Update checks keep working when GitHub's API rate-limits them: the latest version is read from the release page and the notes from the changelog instead.

## [0.5.0] - 2026-11-09

### Added
- Definitions update without an app update: Settings → Definitions → Refresh downloads the newest set from GitHub, checks it like a folder copy, and uses it when it is newer. With update checks on, the app also checks once a day. A download that fails its checks, or needs a newer app, leaves the current set in place.
- A cache rule can say `minApp`. An older app skips just that rule (or any rule it can't read) and uses the rest of the set; Settings lists how many were skipped.

### Fixed
- A definitions folder copy older than the app's built-in set no longer hides the newer built-in rules after an app update.

## [0.4.0] - 2026-11-09

### Added
- **AI / ML** replaces AI models, with three tabs: **Models** (as before), **Harnesses** and **CLI tools** (ML caches such as Hugging Face, PyTorch, Keras, wandb and Gradio, moved off Disk cleanup).
- **Harnesses** cleans what AI coding agents leave behind: Claude Code (temp folders and scratchpads, MCP logs it never prunes, debug logs and shell snapshots, old versions, the desktop app's caches and old builds), Codex (caches, temp files, the trace-log database, old CLI and daemon releases), Kimi Code, DeepSeek Harness, agent-browser, OpenCode and Kilo, Qwen Code, GitHub Copilot CLI, the Cursor CLI, Windsurf's language servers, Factory Droid, Crush, Goose, Aider, Continue, Cline, Warp, T3 Code (including the throwaway Claude sessions it runs to title threads), Ghostex, AI app update downloads, and the ChatGPT, Antigravity and Cherry Studio apps. Transcripts, checkpoints, memory, auth, settings, skills and plugins are never touched, and temp folders only lose entries older than a day.
- Over 40 more developer caches: old Node versions (nvm, nvm-windows, fnm, Volta) and their downloads, mise, SDKMAN!, IDE-downloaded JDKs, FVM Flutter SDKs, the Dart analysis server, Android Studio caches, partial Android SDK downloads, old NDKs and build tools, emulator Quick Boot snapshots, Metro, Expo Go downloads, Jest, Selenium, Firebase emulators, Prisma engines, minikube, Helm, Vagrant, gcloud logs, PlatformIO, ESP-IDF, Arduino, Unity, Godot, Unreal's shared DDC, old VS Code / Cursor remote servers, Chocolatey, WinGet, pixi, browser-automation leftovers (Playwright, Puppeteer, chrome-devtools-mcp, browser-use), and Windsurf, Kiro, Trae and Zed caches. System junk adds the new Teams and Postman caches.
- Projects finds Android native build folders (`.cxx`, `.externalNativeBuild`).
- Definitions can keep the newest versions of a folder and drop the rest (`old-entries`): it sorts by version number, and never offers what a link such as Codex's `current` points to. `children` can match names with `contains`.
- Update notes in About render as Markdown, with tables and code that scroll sideways instead of breaking the panel.
- Terms of use: the README and About state that Dev Cleaner is provided as is under the MIT License, deletes are permanent, and the authors aren't liable for lost data.

### Changed
- The definitions set needs Dev Cleaner 0.4.0 or newer.

## [0.3.1] - 2026-11-09

### Added
- Progress bars for deleting on Projects and AI models: the confirm dialog and the footer show how many are done, what's freed so far and a percentage. Scanning on both pages shows a moving bar above the folder being walked.
- Search boxes on Ports, Processes, Startup and Services have a clear button once there's text. Escape clears them too.

### Changed
- Theme and accent share one Appearance button in the title bar. It opens a small popover with Light, Dark or System and the accent colours.

## [0.3.0] - 2026-11-09

### Added
- **Startup**: programs that start when you sign in (Windows Run keys and Startup folders, macOS LaunchAgents, Linux autostart), each with its program's own name and publisher, a verdict (keep, fine to turn off, check first) and a switch. Turning one off uses the OS's own switch (Task Manager's on Windows), so nothing is uninstalled.
- **Services**: every service with its status, how it starts and its memory. Start, stop or restart it, and set it to Automatic, Manual or Disabled. Dev servers (databases, Docker, web servers) are flagged with a hint that Manual keeps them idle until needed. Services the OS needs are protected: the backend refuses to change them. Windows changes go through one UAC prompt each; macOS covers Homebrew services and third-party daemons; Linux uses systemd through pkexec.
- A banner on pages whose actions need admin rights (Services, all-users startup entries, admin cleanups in System junk), with Restart as admin on Windows.
- Startup and service verdicts live in `definitions/startup.json` and `definitions/services.json`.

### Changed
- About: the logo lines up with the text beside it, the update check sits in one panel, and links are a plain row.

## [0.2.0] - 2026-11-09

### Added
- Definitions: what the app knows about caches, language and AI caches, system junk, project build folders, process verdicts, port hints, AI model folders and config files now lives as data in `definitions/*.json` instead of code. Settings shows the version in use, its source (built-in or the definitions folder), the folder path and what it holds, with a Refresh button. A set in the data folder replaces the built-in one when it is complete and valid; otherwise the built-in set is used and the reason is shown. Groundwork for updating definitions without a new release.
- About, in Settings and from the title bar: version, how it was installed, links, and update checks against GitHub releases (on launch, then daily; can be turned off). A dot on the title-bar button marks an update, with release notes and the right upgrade command for Scoop, WinGet, Homebrew or Flatpak.
- Flatpak bundle for Linux. Inside the sandbox, tools run on the host through `flatpak-spawn --host`, and processes and ports are read from the host (`ps`, `ss`), so cleaning, ending processes and freeing ports keep working.
- After a clean, the dialog shows what was freed and what was left behind: files open in other programs are counted, a few are listed, and the programs holding them are named (Windows Restart Manager, /proc on Linux, lsof on macOS), with Clean again and a link to Processes. Files kept on purpose for being too new are counted separately.
- Clean progress: an overall bar (bytes deleted of the selected size), what is happening right now (running a tool, deleting files, checking what is left, finding which programs hold files), a bar and timer per item, and an indeterminate bar for tool commands that do not report progress. The result shows the total time, the time per item and the slowest one.
- Permissions per OS. Windows: Restart as administrator through UAC (from the status bar, System or Settings); the window reopens where it was, and the elevated copy waits for the old one to close. macOS: Full Disk Access status with a button to the right System Settings pane; admin cleanups ask for a password when they run, and the app never runs as root. Linux: admin cleanups go through pkexec; the status shows if it's missing.
- More languages in Disk cleanup: Gradle wrapper distributions and daemon logs (daemons are stopped first), Maven wrapper, Kotlin/Native, Android build cache, Groovy Grape, sbt, Clojure, NuGet HTTP and plugin caches, .NET workload cleanup, RubyGems, Bundler, rbenv/rvm downloads, SwiftPM, Cabal, Stack, GHCup, Hex, rebar3, Julia, renv, cpanm, opam, Nimble, Crystal, dub, Gleam, Elm, LuaRocks, pdm, Hatch, pipx, pyenv, Corepack, Terraform, Pulumi and Bazel.
- More languages in Projects: Maven, sbt and Leiningen target, Gradle build, .gradle and .kotlin, .NET bin/obj, Composer vendor, Bundler vendor/bundle, Swift .build, Dart/Flutter .dart_tool and build, Mix _build/deps, Stack and Cabal output, Zig cache/out, CMake build trees, tox/nox, and Unity, Godot and Unreal caches. Each matches only beside its project file.
- Available through Homebrew (`t21dev/tap/dev-cleaner`), Scoop (`t21dev/dev-cleaner`) and WinGet (`TriptoAfsin.DevCleaner`, once its first submission is merged).

## [0.1.0] - 2026-11-09

First release, for Windows, macOS and Linux.

### Added
- **Overview**: live CPU, memory and system-disk gauges, reclaimable caches, Top CPU with End buttons, and recommendations.
- **Disk cleanup**: 50+ package-manager, tool, editor and AI/ML caches (npm, pnpm on every drive, Yarn, Bun, Deno, Cargo, pip, uv, Poetry, Conda, Go, Gradle, Maven, NuGet, Composer, Dart, Coursier, Zig, vcpkg, Conan, ccache, Docker, Cypress, Puppeteer, Playwright, Electron, JetBrains and VS Code/Cursor caches, Hugging Face datasets, torch.compile/Triton/vLLM, GPU shader caches and more). Each tool is asked where its cache really is, every row explains what it is, what it deletes and what runs, and the tool's own clean command is used where there is one.
- **System junk** on all three OSes: temp folders, Windows Update and Delivery Optimization caches, error reports, memory dumps, servicing logs, DISM component cleanup, thumbnail and Internet caches, browser and chat-app caches, unfinished downloads, Thumbs.db and Steam shader caches on every chosen drive, old installers, the Recycle Bin / Trash per drive; macOS app caches, logs, Xcode and simulator leftovers, Mail attachments and Time Machine snapshots; Linux thumbnails, journal, package caches, old Snap revisions and unused Flatpak runtimes. Admin items run in one elevated batch after a single prompt.
- **Projects**: find and delete node_modules, Python venvs, Rust target folders and framework caches in several folders or whole drives, named by their repository.
- **AI models**: Ollama, LM Studio, Hugging Face, ComfyUI and loose .gguf / .safetensors / .ckpt files on every chosen drive; nothing is pre-selected.
- **Memory**: breakdown including compressed memory, and Free memory with an exact per-OS explanation.
- **Processes**: grouped by app with a Safe / Save first / System verdict; protected processes can't be ended.
- **Ports**: which process holds each dev port, search, and free a port by ending its process.
- **System**: OS, CPU, memory compression, page file, drives, battery (laptops only), WSL, runtimes, editors and AI coding CLIs, with tooltips, a Markdown report and a separate Recommendations tab.
- **Configs**: back up editor and AI-harness configs to a zip with agent restore instructions, restore with automatic backup and undo, and copy settings, extensions, skills, commands, rules and MCP servers between tools.
- **Drives** setting to choose which drives cleanups include.
- Save or copy any page as a PNG, and a shareable card after each clean.
- Custom title bar with drag, snap and double-click maximize; position, size, maximized state and monitor are remembered, with a fallback when that monitor is gone.
- Light, dark and system themes with an accent colour picker; settings saved to a file.
- Windows installers and a portable zip, macOS Apple silicon and Intel disk images, Linux AppImage, .deb and .rpm.
