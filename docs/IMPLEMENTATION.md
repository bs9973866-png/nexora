# NEXORA implementation specification

## Product and design
Windows-first Minecraft Java launcher written in Rust. Monochrome Liquid Glass direction: near-black surfaces, subtle borders, rounded panels, restrained white highlights and smooth transitions. Do not use emoji as icons. The supplied NEXORA mark is canonical; do not invent a replacement logo.

## Required features

### Home
Show active account, selected version, Java runtime, allocated RAM, Play button, installation/launch progress, recent launch information and actionable errors with log access.

### Accounts
Support Microsoft sign-in through the official OAuth authorization-code flow with PKCE and loopback redirect. Exchange identity through Xbox Live and XSTS for Minecraft Services, then verify Java Edition ownership before licensed online play. Support Ely.by through its documented OAuth flow. Keep provider-specific logic separate. Support clearly labelled offline/local profiles with chosen name and generated UUID for local/offline-mode play only. Add, remove, select and refresh profiles. Never ask for Microsoft passwords.

### Skins
Import PNG files, validate dimensions and supported skin layouts, support classic and slim models, show rotatable 3D preview, store skins in app data, and allow selection/removal. Provider upload requires explicit user action and official APIs.

### Versions and installation
Read the official Mojang version manifest. List releases, snapshots and supported historical versions with type/date. Install client jar, libraries, asset index and assets. Verify SHA-1 values from official metadata, reuse valid cached files, isolate libraries/natives per version, and show progress/speed/current file/errors.

### Java and launch
Detect Java runtimes, allow executable selection, validate Java compatibility, configure bounded RAM, construct arguments from official version metadata, capture stdout/stderr into logs, show process state and support graceful stop. Licensed launch requires valid provider session and ownership. Offline launch must not impersonate a licensed account or bypass online authentication.

### Settings
Game directory, Java path, memory, resolution, language, close-on-launch and download concurrency. Persist versioned JSON with defaults and migrations. Provide Open Game Folder and Open Logs Folder.

## Architecture
Separate UI and domain/infrastructure modules: app, accounts, auth, config, skins, versions, download, install, java, launch and secure_store. Run network/disk work asynchronously and report progress to egui without blocking its UI thread. Add tests for argument generation, manifest parsing, settings migration, path safety and checksum validation.

## Security
Do not bypass Microsoft authentication, Xbox/XSTS validation or Minecraft ownership. Never embed private OAuth secrets in the executable/repository. Use PKCE for public desktop clients where supported. Store tokens in Windows Credential Manager or OS keychain, never plaintext JSON. Sanitize names and prevent path traversal. Verify downloads before execution. Respect provider terms and APIs.

## Delivery criteria
cargo fmt --check and cargo check pass on Windows. GitHub Actions builds x86_64-pc-windows-msvc release. README documents setup, OAuth configuration, limitations and builds. No secrets are committed. Clearly label implemented, partial and pending features; never claim unimplemented features are complete.
