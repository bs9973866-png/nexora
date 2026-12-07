# NEXORA Launcher

A Windows-first Minecraft launcher built with Rust, eframe and egui.

## Implemented

- [x] Native Rust desktop shell with monochrome dark theme
- [x] Navigation: Home, Accounts, Skins, Versions and Settings
- [x] Persistent local/offline profiles (not Microsoft-licensed authentication)
- [x] Official Mojang version manifest loading
- [x] Selected-version client JAR download with size and SHA-1 verification
- [x] PNG skin import (64×64 and legacy 64×32), Classic/Slim selection and flat texture preview
- [x] Persistent launcher settings (game directory, RAM, resolution and preferences)
- [x] Windows x64 CI workflow and release artifact upload

## Not implemented yet

- [ ] Full Minecraft installation: libraries, assets, natives and logging configuration
- [ ] Java runtime discovery/download and launch argument generation
- [ ] Actual game process launch, output capture and log management
- [ ] Microsoft OAuth and Minecraft Java ownership validation
- [ ] Ely.by OAuth integration
- [ ] 3D player skin preview and persisted skin library UI
- [ ] Secure token storage using Windows Credential Manager
- [ ] Installer packaging and final application icon

The Play button remains disabled until a complete, verified game installation and launch pipeline exists. Offline profiles are not a Minecraft license and only work where offline-mode authentication is permitted.

Authentication and game distribution must use official endpoints. Never ask users to paste Microsoft passwords, bypass ownership checks, or store access tokens in plaintext.

## Requirements

- Windows 10/11 x64
- Rust stable + Cargo
- Visual Studio C++ Build Tools

## Run

```powershell
cargo run
```

## Build

```powershell
cargo build --release
```

The Windows GitHub Actions workflow builds the x64 executable and uploads the `nexora-windows-x64` artifact when successful. Open the repository's Actions tab and download the artifact from a successful run.

See `docs/IMPLEMENTATION.md` for the broader specification.
