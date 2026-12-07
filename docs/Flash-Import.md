# Importing applications into flash images

`wqxflash` is included in desktop downloads. It also builds with
`cargo build -p wqxflash --release`.

| Model | Input | Image to use in the destination system directory |
| --- | --- | --- |
| NC1020 | Decoded NC1020 BIN with its native header, up to 32 KiB | `wqxemu/nc1020/nc1020.fls` |
| PC1000 | Native BIN payload or a NOR bank image with its existing file header | `wqxemu/pc1000/pc1000.nor` |
| CC800 | Native BIN payload or a NOR bank image with its existing file header | `wqxemu/cc800/cc800.fls` |
| NC2000 | Decoded NC2000 BIN with a native header | `wqxemu/nc2000/nc2000.nand` |
| NC3000 | Decoded NC3000 BIN with a native header | `wqxemu/nc3000/nc3000.nand` |

Encrypted download packages and BASIC files are currently unsupported.

## Prepare and open an image

1. Copy the source system directory to a separate directory such as
   `play-system`. Keep the original file names and model directory. Use a
   separate output path for the tool.
2. List applications and install a compatible BIN. Use `--name` when the host
   filename contains non-ASCII characters or exceeds the device's limit.

   ```sh
   wqxflash --model pc1000 --system-dir system ls
   wqxflash --model pc1000 --system-dir system inject game.bin --name GAME.BIN --out pc1000.nor
   ```

   NC1020, PC1000 and CC800 accept ASCII names up to 16 characters. When
   space is full, use `--replace` with the exact name shown by `ls`. The
   tested CC800 firmware shows the first five entries.

   NC2000 and NC3000 require a matching NOR and NAND pair with an existing
   application directory. Use `--replace` with the exact listed name,
   including any displayed `\xNN` escapes. The new ASCII filename can be
   up to 13 characters including `.bin`. The tool reuses the selected
   application's allocation and preserves the recorded length, so the
   incoming BIN must fit within that length. Keep the matching NOR and
   any NAND0 file in the destination system directory.

   ```sh
   wqxflash --model nc3000 --system-dir system ls
   wqxflash --model nc3000 --system-dir system inject app.bin --name APP.bin --replace OLD.bin --out nc3000.nand
   ```
3. Put the new image at the path in the table under `play-system`, replacing
   the copy there. The desktop emulator can open this copy with
   `wqx-emu --model pc1000 --system-dir play-system`. For RetroArch, place the
   prepared firmware set in its configured system directory while the core
   is stopped, select the model, and choose **Start Core**.
4. If the firmware asks whether to clear flash data on first boot, press
   **N** to keep the imported files. Press **网络** on the device keypad and
   select the imported entry with **输入**. The desktop keyboard shortcut is
   `F8` for NC3000 and `F11` for the other models. On NC1020, NC2000 and
   NC3000, choose **应用程序** when the firmware shows the network submenu.

The tool refuses existing output files and paths inside the source system
directory. Reuse the output image as the source for later imports by putting
it in a separate system directory as above. The modified firmware image
has a new fingerprint. Use a fresh standalone `--state-file` if you want a
persistent session for this image. RetroArch automatically uses a separate
device session for the new fingerprint.
