# NEXORA Launcher

A Windows-first Minecraft launcher built with Rust and egui.

## Features and roadmap

- [x] Native Rust desktop shell with monochrome dark theme
- [x] Navigation for Home, Accounts, Skins, Versions and Settings
- [x] Windows release build workflow
- [ ] Microsoft OAuth and Minecraft Java ownership validation
- [ ] Ely.by OAuth integration
- [ ] Offline/local profiles
- [ ] Local PNG skin import and 3D player preview
- [ ] Minecraft version manifest, downloads, libraries and assets
- [ ] Java runtime detection and memory settings
- [ ] Secure token storage using Windows Credential Manager
- [ ] Game launch process and log management
- [ ] Installer and application icon

Authentication and game distribution must use official endpoints. Never ask users to paste Microsoft passwords, bypass ownership checks, or store access tokens in plaintext.

## Requirements
- Windows 10/11 x64
- Rust stable + Cargo
- Visual Studio C++ Build Tools

## Run
PowerShell: cargo run

## Release
PowerShell: cargo build --release
Executable: target/release/nexora-launcher.exe

Every push to main triggers a Windows x64 build. Download the nexora-windows-x64 artifact from GitHub Actions.

See docs/IMPLEMENTATION.md for the full specification.
