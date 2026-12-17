<p align="center"><img src="assets/logo.svg" alt="michi-top" width="128"></p>

<h1 align="center">michi-top</h1>

<p align="center">A graphical resource monitor for Linux.</p>

<p align="center">
  <img alt="Version" src="https://img.shields.io/badge/version-0.1.0--rc1-FF9F43?style=flat-square&labelColor=282828">
  <a href="https://github.com/michilinux/michi-top/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/michilinux/michi-top/ci.yml?style=flat-square&labelColor=282828&label=CI"></a>
  <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-3A3A3A?style=flat-square&labelColor=282828">
  <img alt="Rust 1.88 or newer" src="https://img.shields.io/badge/rust-1.88%2B-3A3A3A?style=flat-square&labelColor=282828&logo=rust&logoColor=white">
</p>

michi-top is written in Rust with [Iced](https://iced.rs). It shows CPU, memory, disk, network and processes in a
window. It runs no daemon and keeps no history: it reads `/proc` and `/sys`
while the window is open.

It is made for [Michi Linux](https://github.com/michilinux).

<p align="center">
  <img src="assets/screenshots/performance.png" width="48%" alt="michi-top, Performance view">
  <img src="assets/screenshots/processes.png" width="48%" alt="michi-top, Processes view with the inspector open">
</p>

## What it shows

Performance has five cards:

- System: host name, architecture, uptime at launch, distribution, kernel, processor, and its cores and threads.
- CPU: total use, use per thread, temperature and load average.
- Memory: used, total, cache and swap.
- Network: download and upload.
- Disks: free space of the total for each mount point.

CPU, memory and network each draw the last 60 seconds as a graph.

Processes is a table with name, PID, CPU and memory. It sorts by any column and searches by name or exact PID.
Selecting a process opens an inspector with its owner, state, what started it and its children, and the End and Kill
buttons.

Everything is read from `/proc`, `/sys` and `statvfs` while the window is open. Nothing is written to disk, and there
is no configuration file.

## Install

From the [releases](https://github.com/michilinux/michi-top/releases) page, as an RPM, a deb, an AppImage or a
tarball. Or with the installer, which checks the download against `SHA256SUMS` before it copies anything:

    curl -fsSL https://github.com/michilinux/michi-top/releases/latest/download/install.sh | sh

It installs under `~/.local`. For the whole system: `... | sudo sh -s -- --prefix /usr/local`. To remove what it
installed, run the same command with `-s -- --uninstall` (and the same `--prefix`).

### Fonts

The interface uses Ubuntu and the numbers use Fira Code. Both are looked up by name through fontconfig and nothing is
bundled. Without these fonts, the system's sans-serif and monospace fonts
take their place.

## Build

You need Rust 1.88 or newer, [`just`](https://github.com/casey/just), and a Wayland or X11 session.

    just dev      # run a debug build
    just check    # format, clippy and tests
    just install  # to ~/.local

## Not yet

GPU, services, alerts and statistics, a history longer than 60 seconds, a light theme selector and a translated
interface. The interface is in English.

## License

MIT
