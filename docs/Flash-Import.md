# Importing applications into NOR Flash

`wqxflash` is included in desktop downloads. It also builds with
`cargo build -p wqxflash --release`.

| Model | Input | Image to use in the destination system directory |
| --- | --- | --- |
| NC1020 | Decoded NC1020 BIN with its native header, up to 32 KiB | `wqxemu/nc1020/nc1020.fls` |
| PC1000 | Native BIN payload or a NOR bank image with its existing file header | `wqxemu/pc1000/pc1000.nor` |
| CC800 | Native BIN payload or a NOR bank image with its existing file header | `wqxemu/cc800/cc800.fls` |

Encrypted download packages, BASIC files, and NAND application import for
NC2000 and NC3000 are outside the supported formats.

## Prepare and open an image

1. Copy the source system directory to a separate directory such as
   `play-system`. Keep the original file names and model directory. Use a
   separate output path for the tool.
2. List applications and install a compatible BIN. Choose an ASCII name of
   up to 16 characters if the original file name is longer or uses other
   characters.

   ```sh
   wqxflash --model pc1000 --system-dir system ls
   wqxflash --model pc1000 --system-dir system inject game.bin --name GAME.BIN --out pc1000.nor
   ```

   When space is full, use `--replace` with the exact name shown by `ls`.
   Choose a visible application when replacing one on CC800. The CC800
   firmware used for verification shows the first five entries.
3. Put the new image at the path in the table under `play-system`, replacing
   the copy there. The desktop emulator can open this copy with
   `wqx-emu --model pc1000 --system-dir play-system`. For RetroArch, place the
   prepared firmware set in its configured system directory while the core
   is stopped, select the model, and choose **Start Core**.
4. Press the machine's network hotkey (`F11` on a physical keyboard). On
   NC1020, open **应用程序**. Select the imported application and press **输入**.

The tool refuses existing output files and paths inside the source system
directory. Reuse the output image as the source for later imports by putting
it in a separate system directory as above. The modified firmware image
has a new fingerprint. Use a fresh standalone `--state-file` if you want a
persistent session for this image. RetroArch automatically uses a separate
device session for the new fingerprint.
