# Changelog

## Unreleased

- The window has its own title bar with a Performance and a Processes view.
- Performance shows four full-width rows at once: CPU, memory, network and disks. The figures sit on the left of each row and the graph takes the rest. Each metric has its own colour.
- The CPU card shows total use, a strip with one bar per hardware thread, one general temperature when the machine has one, and the load average.
- The memory card shows used and total memory, with cache and swap as amounts.
- The disks card shows one bar per real mount point with what is free of the total. Loop and squashfs mounts are left out.
- The network card shows download and upload, summed over the real interfaces; the loopback is left out.
- Graphs cover the last 60 seconds, drawn as a line with a soft fill and labelled guide lines. The history lives in memory only.
- Processes shows a table with name, PID, CPU and memory. Names use the interface font, numbers are aligned to the right, and the selected row has an orange bar. It sorts by any column, searches by name or exact PID and draws only the rows in view.
- Selecting a process opens a panel with its owner, state, what started it, its children and its use. The panel has a close button, and the table takes the full width when no process is selected.
- End asks the process to close (SIGTERM) and Kill closes it at once (SIGKILL). Neither asks for confirmation. An action that cannot happen opens a dialog that says why.
- Processes are read only while their view is open.
- The window is at least 640 by 680 pixels, so the four rows are never clipped.
- The interface uses Ubuntu and the numbers use Hack, the fonts the Michi Linux identity defines. Hack must be installed; without it the numbers use the system's monospace font.
