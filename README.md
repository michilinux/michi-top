# michi-top

A resource monitor for Linux with a graphical window, written in Rust with [Iced](https://iced.rs). It shows CPU,
memory, disk, network and processes, with the same scope as btop's main view. No daemon and no history: it reads
`/proc` and `/sys` while the window is open.

It is made for [Michi Linux](https://github.com/michilinux).

Work in progress; nothing is implemented yet.

## License

MIT
