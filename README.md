# michi-top

A resource monitor for Linux with a graphical window, written in Rust with [Iced](https://iced.rs). It shows CPU,
memory, disk, network and processes, with the same scope as btop's main view. No daemon and no history: it reads
`/proc` and `/sys` while the window is open.

It is made for [Michi Linux](https://github.com/michilinux).

## What it shows

- Performance: CPU (total, per thread, temperature, load average), memory (used, cache, swap), disks (free of total per mount point) and network (download and upload), each with the last 60 seconds as a graph.
- Processes: a table with name, PID, CPU and memory, sortable and searchable, with an inspector for the selected process (owner, state, what started it, children) and the End and Kill buttons.

Everything is read from `/proc`, `/sys` and `statvfs` while the window is open. Nothing is written to disk, and there is no configuration file.

## Build

```
just dev      # run a debug build
just check    # format, clippy and tests
```

## Not yet

GPU, services, alerts and statistics, a history longer than 60 seconds, a light theme selector and a translated interface. The interface is in English.

## License

MIT
