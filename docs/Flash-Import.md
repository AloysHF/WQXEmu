# Importing applications

WQXEmu installs native BIN applications into writable device flash. Start
with the usual firmware set in the system directory.

| Model | Supported BIN | Installation |
| --- | --- | --- |
| NC1020 | Decoded native BIN up to 32 KiB | Add in NOR or name an existing application to replace |
| PC1000 | Native BIN or a NOR bank image with its existing file header | Use a free NOR slot or name an existing application to replace |
| CC800 | Native BIN or a NOR bank image with its existing file header | Use a visible free NOR slot or name an existing application to replace |
| NC2000 | Decoded native BIN | Replace an existing NAND application |
| NC3000 | Decoded native BIN | Replace an existing NAND application |

The firmware revisions tested on CC800 show the first five entries. NAND
imports need a paired NOR and NAND image with an application directory.
The new BIN must fit within the replacement target's original file length.
BASIC files and encrypted download packages are currently unsupported.

## Standalone

Pass the BIN path to the emulator. To keep it after exit, add a device
session file and use that same session on later launches.

```sh
wqx-emu --model nc1020 --system-dir system --state-file nc1020.wqxs app.bin
wqx-emu --model nc1020 --system-dir system --state-file nc1020.wqxs
```

`--list-apps` lists installed filenames. Use the exact listed name with
`--replace`, including any displayed `\xNN` escapes. Use `--name` with an
ASCII device filename if the source name will not fit. NOR models accept up
to 16 ASCII characters. NAND models accept up to 13, including `.bin`.

```sh
wqx-emu --model nc3000 --system-dir system --state-file nc3000.wqxs --list-apps
wqx-emu --model nc3000 --system-dir system --state-file nc3000.wqxs --replace OLD.bin --name APP.bin app.bin
```

## RetroArch

Select the model in Core Options, then use **Load Content** and select a
native BIN. The core opens a separate session based on the firmware and
application content. **Start Core** opens the usual device session.
If the filename will not fit into device flash, the core uses `APP.BIN`.

Load Content supports NC1020, PC1000 and CC800 with available space in their
firmware menus. Use the standalone importer when the application needs a
replacement target. Browser firmware ZIPs keep their existing startup flow.

## Open the application

Press **N** if the firmware asks whether to clear flash data. Press **网络**
on the device keypad (`F8` on NC3000, `F11` on the other models). Choose
**应用程序** when the firmware shows the network submenu, select the imported
entry, and press **输入**.
