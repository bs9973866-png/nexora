# NEXORA Launcher

A modern Minecraft launcher built with Rust.

## Project direction

- Native desktop application with a dark monochrome Liquid Glass-inspired interface.
- Rust application core and UI (egui/eframe).
- Account options planned: Microsoft/Minecraft Java Edition (licensed) and Ely.by.
- Local/offline skin support.
- In-launcher player skin preview.
- Game version and installation management.
- Configurable Java runtime and launch arguments.

## Status

This repository is at the initial scaffold stage. Authentication, downloading, asset management, skin rendering, and game launching are not implemented yet.

## Development

Requirements:
- Rust stable toolchain
- Cargo

Run:

```bash
cargo run
```

Build a release executable:

```bash
cargo build --release
```

## Security

Never commit account passwords, access tokens, client secrets, or other credentials. Authentication should use official OAuth flows and store tokens using the operating system's secure credential storage.
