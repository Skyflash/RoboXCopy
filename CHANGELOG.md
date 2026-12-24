# Changelog

All notable changes to Robo-XCopy are recorded here.
Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Planned
- Installer (Inno Setup, per-user, with the portable exe kept). (The winget package is done: `Skyflash.RoboXCopy`.)
- Code signing: the SignPath Foundation application was declined on 2026-10-27 (not enough public visibility yet); reapply
  once the project is better known, or look at Trusted Signing. Until then SHA-256 and build attestation.
- True overall progress: a `/L` pre-scan for total files/bytes, overall bar and ETA.
- Profiles: save and load source, target and options (including the log file choice).
- Notification when a copy finishes.
- Drive sound effect during copy (the original X-Copy was audible).
- Bitmap Topaz-style font and a metal-plate logo for the Classic theme.
- Drag & drop folders onto the window; Italian and English UI.
- TOOLKIT mode (separate phase): raw disk clone, wipe and verify, with bad-sector handling.
  Needs admin rights, volume locking, system-disk protection and typed confirmation.
  See `CLAUDE.md` for the constraints.

## [0.2.0] - 2026-12-24

### Added
- **KILLSYS** gadget in the top left corner, as in X-Copy (idea from r/Amiga, #1): keeps the PC and the display awake while a
  copy or dry run is running (`SetThreadExecutionState`). Off by default, can be switched during a copy.
- **DING** gadget (idea from r/Amiga, #2): a chime when a copy or dry run ends, a lower tone on failure (exit code 8 or more),
  silent after STOP. Synthesised by the app (`src/sound.rs`), on by default.
- Both are remembered in `%APPDATA%\RoboXCopy\settings.txt` (`src/settings.rs`) and work with the window minimised.

### Website and project
- Code signing preparation (SignPath Foundation, free for open source): policy page `docs/signing.html` (attribution wording,
  roles, privacy statement) linked from the home page, how-to, README and release notes; the release workflow can send the exe
  to SignPath and publish the signed file, and does so by itself once the repository variable `SIGNPATH_ORGANIZATION_ID` and the
  secret `SIGNPATH_API_TOKEN` exist (releases stay unsigned until then); `tools/signpath-artifact-configuration.xml` to paste
  into SignPath. Release notes now say whether the file is signed.
- Community files: issue forms for bug reports and feature requests (with links to Discussions, the user guide and
  private security reporting), `SECURITY.md` and `CONTRIBUTING.md`. GitHub Discussions and private vulnerability
  reporting are now enabled on the repository.
- Robo-XCopy is in the winget community repository (`winget install Skyflash.RoboXCopy`, package 0.1.1 published on
  2026-12-15): the README, the home page Install section and its FAQ, and the how-to quick start now mention it.
- Site SEO for "robocopy GUI": the home page title, description, og tags and H1 now start from "Robocopy GUI for Windows"
  (the Amiga X-Copy theme stays), with new sections (what robocopy does and why a GUI helps, who it is for, GUI or command
  line), a FAQ with `FAQPage` structured data and a list of guides. Four new guide pages, linked from the home page, the
  how-to and each other and added to the sitemap: `robocopy-exclude.html` (/XD and /XF), `robocopy-mirror.html` (/MIR),
  `robocopy-exit-codes.html` (0 to 16, batch, PowerShell, Task Scheduler) and `robocopy-vs-xcopy.html` (differences and a
  switch translation table). Each guide's "Do it in Robo-XCopy" section opens with a link to the home page whose text is
  "free robocopy GUI for Windows".
- Releases are now mirrored on SourceForge (https://sourceforge.net/projects/roboxcopy/), imported automatically from
  GitHub releases; linked from the README and the Install section of the home page. GitHub stays the primary download.
- README: badges for the AlternativeTo listing (https://alternativeto.net/software/robo-xcopy/, live since 2026-11-03),
  the winget package version and the SourceForge downloads, next to the GitHub downloads badge.
- Site: added `docs/robots.txt` (allow all, with the sitemap URL) so crawlers no longer get a 404.
- SignPath Foundation declined the application, so `docs/signing.html` is now "Security and verification": it states that releases
  are not code-signed, how to check the SHA-256 and the build attestation, and keeps the privacy section. The signing roles and
  attribution text were removed (the previous version is in git history for a future reapplication). Links on the home page,
  how-to, README and release notes were reworded.

## [0.1.1] - 2026-10-26

### Fixed
- The exe no longer needs the Visual C++ Redistributable: the C runtime is linked in (`.cargo/config.toml`, `crt-static`).
  Version 0.1.0 imported `vcruntime140.dll`, which a clean Windows install does not have, so it could fail to start there.
  The exe grows from about 4.9 to 5.0 MB.
- Release notes: the file name is shown as code.

## [0.1.0] - 2026-10-26

First public version.

### The program
- GUI front end for Windows `robocopy`, laid out like the Amiga X-Copy Professional screen: banner, parameter row with
  up/down arrows, gadget row, drive icons with light bulbs, two 10x8 track grids, status bar.
- Fields MODE (copy / mirror / move), SUBDIRS, THREADS, RETRY, WAIT, ATTRIBS, UPDATE. ATTRIBS and UPDATE summarise the
  COPY BUILDER (`DAT`, `ALL`, `NEWER`, `3 RULES`).
- Gadgets START, REPEAT, STOP, DRY RUN (`/L`), FILTERS, LOG, THEME, HELP.
- **COPY BUILDER** (click ATTRIBS or UPDATE, or the button in FILTERS): graphical, described choice of the `/COPY` flags
  (D A T S O U; presets DAT / DATS / DATSO / ALL = `/COPYALL`; `/COPY:DAT` is passed explicitly), `/DCOPY` flags
  (D A T E X), selection rules (`/XO /XN /XC /XL /XX /IS /IT`), other switches (`/PURGE /FFT /DST /XJ /J`), value switches
  (`/MAXAGE /MINAGE /MAX /MIN /IA /XA /IPG`) and a live preview of the command. Driven by tables in `src/options.rs`.
- FILTERS window: restartable `/Z`, backup `/B`, list only `/L`, file mask, `/XF`, `/XD`, raw extra args.
- Track grids: the left one lights a cell per file processed, the right one shows the current file's progress.
- **Log file** chosen from the GUI (LOG window: CHOOSE / NONE, Append, Unicode `/UNILOG` for accented and non-Latin
  names). Adds `/LOG[+]:file` and `/TEE`, so the live output keeps working. The log folder is checked before START.
- **Administrator rights**: starts as a normal user and shows `RUN AS ADMIN` (or `* ADMIN *`) in the banner. A prompt
  offers RESTART AS ADMIN / CONTINUE ANYWAY / CANCEL when START is pressed with Backup mode or the auditing flag
  (`U`, part of `/COPYALL`), which make robocopy refuse to start, and after a run that hit "access denied"
  (error 5, found by its language-independent code `(0x00000005)`) or exit code 16. The restart keeps source and target.
- Two themes selectable with THEME and remembered in `%APPDATA%\RoboXCopy\theme.txt`: *Modern Amiga* (blue, default)
  and *Classic X-Copy* (black, silver frames, green values).
- HELP window with a quick start and links to the how-to and the project page.
- Icon: a pixel-art floppy disk with an orange X, drawn once in `assets/icon.txt`; the exe icon, version info
  (product name, description, copyright), window icon, favicon and site images are all generated from it.
- Works on any Windows language: output parsing does not depend on the OS locale. OEM code page decoding, so accented
  file names display correctly. Safe handling of paths (trailing backslash and drive-root quirks of robocopy).
- Single exe of about 4.7 MB, no installer and no runtime.

### Found by running real robocopy in the tests
- `/IPG` is refused together with `/MT` (exit 16, nothing copied), so a pause switches the copy to one thread.
- `/B` and the `U` flag make robocopy refuse to start without administrator rights; security `S` and owner `O` work
  on your own files. That is what the admin prompt is based on.
- `/XO` skips a file when the target's copy has the same date or is newer.

### Website and project
- Site at https://roboxcopy.com/ (GitHub Pages, `docs/`): animated demo window, screenshots of both themes, a full
  how-to page, download counter (appears once there is a download), Buy Me a Coffee link.
- SEO: titles and descriptions, canonical, schema.org JSON-LD, Open Graph and Twitter tags, sitemap, favicon, a
  1280x640 social preview image, text contrast that meets WCAG AA.
- 20 automated tests, including ones that run the real robocopy with every switch the builder can produce.
- Dev-only `screenshot` cargo feature (not in the release exe) that renders the app and saves the frame as a PNG.
- MIT license, (c) 2026 Cristian Castellari.
