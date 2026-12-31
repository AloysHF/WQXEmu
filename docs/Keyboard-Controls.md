# Physical Keyboard Controls

The standalone frontend and the libretro core use the same physical keyboard
mapping. Keys operate the Wenquxing hardware keypad, so two PC keys may target
the same device key when the real key cap carries both legends.

## Common Keys

| PC key | Wenquxing key |
|--------|---------------|
| A-Z | Matching letter key |
| 1 / B | B / 1 |
| 2 / N | N / 2 |
| 3 / M | M / 3 |
| 4 / G | G / 4 |
| 5 / H | H / 5 |
| 6 / J | J / 6 |
| 7 / T | T / 7 |
| 8 / Y | Y / 8 |
| 9 / U | U / 9 |
| 0 | Symbol / 0 / Continue |
| Arrow keys | Up / Down / Left / Right |
| Enter | Enter / Confirm |
| Escape | Escape / Back |
| Space or `=` | Space |
| Backspace or F2 | F2 / Delete |
| PageUp or `,` | Page Up |
| PageDown or `/` | Page Down |
| `[` | Help |
| `]` | Wenquxing Shift / Language mode |
| `\` | Input method |
| `.` | Decimal point / Dot |
| F1-F4 | F1-F4 |
| F12 or Delete | Power |

The PC Shift key remains a host modifier. Use `]` for the Wenquxing Shift key.
Close the standalone window or use the operating system's standard close
shortcut to exit; Escape is reserved for the emulated device.

## Model Hotkeys

| PC key | NC1020 / PC1000 / CC800 / GP150 / GP160 / PC506 / NC2000 / NC2600C | NC3000 / TC1000 / TC1000S / TC808 | TC800 |
|--------|------------------------------------|------------------------------------|-------|
| F5 | Dictionary | Game | Game |
| F6 | Card / Contacts | Calculator | Calculator |
| F7 | Calculator | Time | Time |
| F8 | Memo / Schedule | Unmapped | Unmapped |
| F9 | Data | Dictionary | Dictionary |
| F10 | Time | Lexicon | Lexicon |
| F11 | Network | Study | Study |

NC2600C uses the same 6×10 keypad and host bindings as NC2000.
PC530 uses F5–F10 for the six green shortcuts, F12 or Delete for power, and Enter to open the selected result. Press F5 and type an English word to look it up.
GP150 uses Up/Down, Enter and Esc for menu navigation and F12 for power. The printed touch shortcuts and handwriting input are unavailable.

GP160 uses Up/Down, Enter and Esc for menu navigation and F12 for power. Press Esc to leave the opening sentence. The printed touch shortcuts and handwriting input are unavailable.

PC506 maps F5–F9 to English lookup, cards, calculator, reminders and time. F12 controls power.

PC1010 uses F5–F10 for the six green hotkeys, F1–F4 for the round keys, F12 or Delete for power, and Enter at MR/输入; its 6×10 keypad follows the labels on the skin.

PC1300 uses F1–F4 for function keys, F5–F10 for the six deck shortcuts, F11 for network and F12 for power. Press N at the initial prompt to keep data.

PC2300 uses F1–F4 for function keys, F5–F10 for the six deck shortcuts, F11 for network and F12 for power. Press N at the initial prompt to keep data.

TC1000, TC1000S and TC808 add a REPT (repeat) key on their shared 6×10 keypad.
TC800 uses an 8×8 QWERTY keypad; its physical-key bindings follow the labels
printed on the TC800 skin.

The exact labels and secondary functions are visible on the standalone device
skin and depend on the selected model and firmware.

## NC2000 Game Controls

On firmware that includes `mario`, press `F11` (Network), select the game
with Up or Down and press Enter. The game scans the keypad directly.
If the character starts moving on its own, the demo is running. Press
`F4` to return to the title, release it, then press `F4` again to start.

| Action | PC key | NC2000 key |
|--------|--------|------------|
| Start, pause or resume | `F4` | F4 |
| Move left | `[` | Help |
| Move right | `\` | Input method |
| Jump | Right arrow | Right |
| Quit to the clock | `Q` | Q |

## RetroArch Keyboard Focus

RetroArch reserves Escape and several function keys for frontend commands. Turn
on Game Focus before using the physical keyboard; its default toggle is usually
Scroll Lock and can be changed in RetroArch's input settings. Alternatively,
configure a Hotkey Enable button so frontend hotkeys activate only while that
button is held.

RetroArch's Quick Menu > Controls remaps the RetroPad. It does not replace this
physical keyboard mapping. Physical keyboard and RetroPad input can be used at
the same time.
