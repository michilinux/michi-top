<p align="center"><img src="assets/logo.svg" alt="michi-top" width="128"></p>

# michi-top

A resource monitor for Linux with a graphical window, written in Rust with [Iced](https://iced.rs). It shows CPU,
memory, disk, network and processes, with the same scope as btop's main view. It has no daemon and keeps no history:
it reads `/proc` and `/sys` while the window is open.

It is made for [Michi Linux](https://github.com/michilinux).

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

There is no release yet. Build it and install it under `~/.local` with `just install`.

### Fonts

The interface uses Ubuntu and the numbers use Fira Code. Both are looked up by name through fontconfig and nothing is
bundled. On Fedora, Fira Code is the `fira-code-fonts` package. Without these fonts, the system's sans-serif and
monospace fonts take their place.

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
