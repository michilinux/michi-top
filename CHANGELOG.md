# Changelog

## Unreleased

## 0.1.0 - 2026-12-17

- Packaging: the application id is now `com.michilinux.MichiTop`, after the michilinux.com domain. The desktop entry, the metainfo file and the icons take the new name.
- F1 opens the About window, with the logo, the version, the licence and the project address; F1, Esc or a click outside closes it.
- The window has its own title bar with the Performance and Processes views as pills with icons.
- Performance shows five full-width rows at once: system, CPU, memory, network and disks. The figures sit on the left of each row and the graph takes the rest. Each card is rounded, tinted faintly by its metric, and has a line icon and a title.
- The system card, without a metric colour, shows the host name, architecture, uptime at launch, distribution, kernel, processor and its cores and threads.
- The CPU card shows total use, a strip with one rounded bar per hardware thread, one general temperature when the machine has one, and the load average, each with a small icon.
- The memory card shows used and total memory, with cache and swap as amounts and a bar with the share in use.
- The disks card shows one bar per real mount point with what is free of the total and the share used. Loop and squashfs mounts are left out.
- The network card shows download in green and upload in pink, summed over the real interfaces; the loopback is left out.
- Graphs cover the last 60 seconds, drawn as a line with a fading fill and labelled dashed guide lines. The history lives in memory only.
- Processes shows a table with name, PID, CPU and memory. Names use the interface font, numbers are aligned to the right, rows have faint dividers, a CPU above 0.0 % sits in a soft orange pill, and the selected row has an orange tint and bar. It sorts by any column, searches by name or exact PID and draws only the rows in view.
- Selecting a process opens an inspector with its owner, state (as a badge), what started it, its children and its use. End and Kill are styled apart, Kill in a faint red. The state badge, the End and Kill buttons and the close button carry line icons, and the table marks its sort column with an arrow icon. The inspector has a close button, and the table takes the full width when no process is selected.
- End asks the process to close (SIGTERM) and Kill closes it at once (SIGKILL). Neither asks for confirmation. An action that cannot happen opens a dialog that says why.
- Processes are read only while their view is open.
- The window opens at, and is never smaller than, 640 by 802 pixels, so the five rows are never clipped.
- The interface uses Ubuntu and the numbers use Fira Code, the fonts the Michi Linux identity defines. Fira Code must be installed; without it the numbers use the system's monospace font.
