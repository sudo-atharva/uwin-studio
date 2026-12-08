<p align="center"><img src="docs/icon.png" width="96" alt="UWIN Studio icon"></p>

<h1 align="center">UWIN Studio</h1>

<p align="center">
A visual screen editor for DWIN T5L (DGUS II) displays.<br>
Design your screens, press <b>Build</b>, copy <code>DWIN_SET</code> to the SD card.<br>
It can replace DGUS V7.6.
</p>

<p align="center">by <a href="https://github.com/sudo-atharva"><b>sudo-atharva</b></a></p>

![Editor, dark theme](docs/editor-dark.png)

## On a real display

The showcase example, built with UWIN Studio and running on a DWIN **DMG80480C070_15WTR**
(7", 800×480), driven by the Arduino sketch in `examples/showcase`:

| | |
|---|---|
| ![Buttons and switches on a real DWIN display](docs/real/real-buttons.jpg) | ![Inputs, lists and clock on a real DWIN display](docs/real/real-inputs.jpg) |
| ![Text, Unicode text, gauges and bars on a real DWIN display](docs/real/real-displays.jpg) | ![Live chart, QR code and MCU drawing on a real DWIN display](docs/real/real-graphics.jpg) |

Buttons, toggles, sliders, +/-, number and text input, dropdown, roller, lists (fixed and
filled by the MCU), clock, Russian/Greek text, scrolling text, gauges, progress bars,
icons, animation, live chart, QR code and MCU drawing, all on the hardware.

## Why

DGUS works, but it's slow to use: VP addresses typed by hand, separate tools for fonts
and icons, no way to try a screen without the hardware. UWIN Studio is one program
that does the whole job, in an editor that feels like VS Code or EEZ Studio.

## Features

- **Drag-and-drop editor:** screens, hierarchy, widget palette, inspector, undo/redo,
  multi-select, copy/paste, align/distribute, zoom and pan.
- **Smart guides:** widgets snap to each other's edges and centres (like Canva), with
  live position and size labels. Hold `Alt` to place freely.
- **One click builds everything:** `DWIN_SET` (page pictures, `.icl` icon libraries,
  `13TouchFile.bin`, `14ShowFile.bin`, `22_Config.bin`, fonts) plus:
  - `ui_map.txt`: every address, what it does, and the exact UART frames
  - `ui_gen.h`: `#define`s for your MCU code
- **Automatic VP addresses:** assigned for you, with a manual override and a comment
  for each widget. Clashes and overlaps are reported.
- **Simulator:** press **Simulate** and the screen works on the PC: buttons, keypad,
  keyboard, lists, sliders, page changes. The UART log shows every frame.
- **PC as the screen:** in the simulator, pick a COM port. Your MCU board talks to the
  PC exactly as it would to the display, so you can write firmware before the display
  arrives. The UART log says what each frame means (`write VP 0x1000 temp = 42`, `page → 2`),
  shows text the MCU prints (debug output) instead of dropping it, and skips noise and
  half frames instead of getting stuck on them.
- **Screen colors (themes):** PROJECT → SCREEN COLORS sets the colors of your screens by role
  (background, panels, button, highlight, heading and sub-heading text, tracks). Presets: Dark and
  Teal light; new widgets get them, *Apply to all screens* repaints an existing design. Over MCP:
  `set_theme`.
- **Text alignment:** Labels, Numbers and Text boxes can be left, centred or right. Numbers use
  the screen's own alignment; for Text (which DWIN can't align) `ui_gen.h` gets
  `ui_align_text()` and the box width in characters, so the MCU pads the text.
- **Import DGUS projects:** opens an existing `DWIN_SET` folder as an editable project.
  Your MCU firmware keeps working after a rebuild: page numbers (including unused
  ones), VP addresses, button keys, pressed looks and `T5LCFG.CFG` stay exactly as they were.
- **Any screen size** (presets or custom), and configurable library numbers (page
  pictures in 23/32/42.icl, icons in 48.icl, ...).
- **Fonts:** a built-in ASCII `.HZK` font, any TTF font, and Unicode `.dzk` fonts for
  other languages (Latin, Greek, Cyrillic, Arabic, Hebrew, Indic, Thai, CJK).
- **Themes:** Dark, Light, or your own (see [Themes](#themes)).
- **Flow view:** the **🔀 Flow** button shows every screen as a card with arrows for where each
  button goes (and grey arrows for swipes), like a Figma prototype. Drag cards to arrange them,
  drag from a button's dot onto another screen to link it, double-click a card to edit that screen.
- **History:** every save, yours or an AI agent's, is kept as a version (HISTORY in the left panel).
  Click ↺ to bring one back. Stored with git in a hidden `.uwin-history` folder next to the project,
  separate from any repository the project sits in. Needs git installed.
- **Live updates:** when an AI agent (MCP) edits the open project, the editor shows the change
  within a second, no reopening. Ctrl+Z undoes the agent's edit.

### Widgets

| Group | Widgets |
|---|---|
| Basic | Label, Panel, Picture, Button (push / on-off latching / +- step), invisible touch areas |
| Input | Number input (keypad), Text input (keyboard), Toggle, Slider, Knob, Dropdown, List, List filled by the MCU, Roller, settable Clock |
| Display | Number, Big number (smooth), Text, Scrolling text, Unicode text, Lamp (also by bit), Icons by value, Progress (horizontal/vertical), Gauge |
| Graphics | Chart (live curve), QR code, Drawing area, Animation |

Screens can also change by swiping and with page buttons. Several toggles and lamps can share one VP, one bit each.

![Simulator with the UART log and variables](docs/simulator.png)

## Get it

**Windows:** download the latest `UWIN-Studio-<version>-windows.zip` from
[Releases](../../releases), unzip it and run `UWIN Studio.exe`. Nothing to install.
`.uwin` project files open with a double-click once you've opened one through the app.

**From source** (any OS with Rust 1.85+):

```sh
git clone https://github.com/sudo-atharva/uwin-studio
cd uwin-studio
cargo run --release                      # editor
cargo run --release -- build examples/demo.uwin out   # headless build
cargo run --release -- import path/to/DWIN_SET my.uwin  # open an old DGUS project
```

## How to use it

1. **New** → pick the screen size → drag widgets from the palette onto the screen.
2. Give each widget a name and a comment. Addresses are filled in for you.
3. **Simulate** to try it. Optionally connect your MCU's COM port.
4. **Build** → copy `DWIN_SET` to the root of a FAT32 SD card → put the card in the
   display, power it on, wait for the update, remove the card, power-cycle.
5. Include `ui_gen.h` in your firmware.

The MCU side is standard DGUS II UART (115200, CRC off):

```
Screen sends on touch:  5A A5 06 83 <VP hi> <VP lo> 01 <value hi> <value lo>
MCU sets a value:       5A A5 05 82 <VP hi> <VP lo> <value hi> <value lo>
MCU switches page:      5A A5 07 82 00 84 5A 01 <page hi> <page lo>
```

## Examples

| Folder | What's in it |
|---|---|
| [`examples/showcase`](examples/showcase) | **Every widget** on 4 screens, plus an [Arduino sketch](examples/showcase/arduino/showcase/showcase.ino) that drives all of them (Mega, ESP32, Leonardo, ...). |
| [`examples/demo.uwin`](examples/demo.uwin) | A welder control panel: 3 screens. |

![Showcase screens as built (live values are drawn by the display)](docs/showcase-screens.jpg)

## Themes

Pick a theme from the **◐** menu in the toolbar. Each theme is a small JSON file in
`themes/` next to the exe. Copy one, change the colors, and it shows up in the menu.
An AI agent can make one by writing that file. The fields are documented in
`themes/README.txt`, which the app writes on first run:

```json
{
  "name": "Ocean", "dark": true,
  "accent": [0, 200, 200], "background": [12, 34, 48], "surface": [22, 60, 80],
  "field": [6, 22, 32], "text": [210, 235, 240], "canvas": [8, 26, 38],
  "status_edit": [0, 130, 140], "status_sim": [30, 150, 90]
}
```

![Editor, light theme](docs/editor-light.png)

## AI agents (MCP)

UWIN Studio has an MCP server built in. Connect it to an AI assistant, give the assistant
a flow chart and say what each button does, and it builds the screens, checks them with
screenshots, runs the build and taps through them in the simulator. Keep the project open in
the editor to watch it being built; each agent edit is saved in HISTORY.

**Claude Desktop:** Settings → Developer → Edit Config, and add:

```json
{
  "mcpServers": {
    "uwin-studio": {
      "command": "C:/path/to/UWIN Studio.exe",
      "args": ["mcp"]
    }
  }
}
```

**Claude Code:**

```sh
claude mcp add -s user uwin-studio -- "C:/path/to/UWIN Studio.exe" mcp
```

`-s user` makes it available in every folder. Without it, Claude Code only sees the
server when started in the folder where you ran the command.

Any other MCP client works the same way: run `uwin-studio mcp` (JSON-RPC over stdio).

Then ask, for example:

> Make pump.uwin, 800x480. HOME: title "Pump Controller", START and STOP buttons that tell
> the MCU, a flow-rate number from the MCU, a Settings button. SETTINGS: speed setpoint
> the user types (0-100 %), Back button. Build it and test it in the simulator.

| Tools | |
|---|---|
| `new_project`, `open_project`, `get_project`, `set_project` | create, load, read, or replace a whole project |
| `widget_types` | widget types and their properties (`type` for one type's defaults) |
| `add_screen`, `update_screen`, `remove_screen` | screens, backgrounds, swipe targets |
| `set_theme` | screen colors by role (preset or `#rrggbb`); `apply` repaints every screen |
| `add_widget`, `update_widget`, `remove_widget` | widgets: position, size, text, colors, button actions, comments; a whole screen in one call with `widgets: [...]` |
| `build` | writes `DWIN_SET`, `ui_map.txt`, `ui_gen.h` and returns warnings (`map: true` adds the address map) |
| `screenshot` | picture of a screen or the running simulator (640 px unless `full: true`) |
| `sim_start`, `sim_tap`, `sim_drag`, `sim_type`, `sim_send`, `sim_read` | run the simulator: touch, type, MCU frames, read values |

Answers are kept short because they cost the assistant tokens: one `add_widget` call per screen,
one screenshot per screen at the end. Every edit is saved to the `.uwin` file right away. Open the file in the editor to see the
result or keep working on it by hand.

Without MCP, agents can still write `.uwin` files directly (plain JSON), build with
`uwin-studio build project.uwin out_dir` and import with `uwin-studio import DWIN_SET new.uwin`.

## Project files

A project is one `.uwin` file (files from before the rename, `.dwin`, still open). It's plain JSON, so it diffs well in git and can be
generated by scripts or AI tools. Pictures are referenced by relative path
(e.g. `assets/logo.png`).

## Status

**v1.4.0.** Tested on a DWIN **DMG80480C070_15WTR** (photos above). Other models
should work the same way (same T5L chip family) but haven't been tried yet. If you try
one, please open an issue saying whether it worked.

If page backgrounds stay black on your display, its `T5LCFG.CFG` probably reads page
pictures from another library (byte 8 of that file, e.g. 23 instead of 32). Set
**Page library** in the PROJECT panel to match, or add your display's `T5LCFG.CFG` there.

**PC without a graphics card (or a broken driver)?** UWIN Studio uses the graphics card when
it can and falls back to Windows' built-in software renderer when it can't. If it still
won't open, it shows the reason and saves it in `uwin-studio-error.txt` next to the exe.

Known limits:
- While typing into a number input, the digits show as `*` until you press OK.
- Tapping a clock to set it doesn't open the keypad yet: set the clock from the MCU.
- Swiping between screens is unreliable: use buttons to change screens.
- `T5LCFG.CFG` is copied from your project (or from an imported one), not generated.
- The drawing-area command format and setting the clock from the MCU follow DWIN's
  examples. Check them against your T5L manual.
- Video, camera and page-transition features from DGUS are not supported.
- Import skips DGUS popup menus whose items are drawn in a picture (reported after import).

Tests: `cargo test`. The byte-for-byte DGUS round-trip tests run only when DWIN's sample
projects (`DWIN_Training_Demos-master`, `DWIN2_Display-main`) are in a `samples` folder next to this one.
The import test checks every DGUS project it finds under `samples`: after import and
rebuild, each button must keep its page, its target page and its pressed look.

## Branches

- `master`: stable releases. Download from here.
- `experiment`: new features and fixes being tried out. It may break; it gets merged
  into `master` once it has been tested on hardware.

## Roadmap

**Done**
- [x] 1.0: visual editor, simulator, PC-as-screen over COM, DGUS import, themes
- [x] Tested on a DWIN T5L display
- [x] 1.1: AI agent access (MCP server): an AI assistant creates and edits screens, builds,
      and runs the simulator. Claude finds it from plain requests like "a touchscreen UI for my DWIN display"
- [x] 1.1: import keeps page numbers, button keys, pressed looks and `T5LCFG.CFG`, so existing
      MCU firmware works unchanged after a rebuild (checked against a real machine's project)

- [x] 1.2: works on real hardware (DMG80480C070_15WTR): pictures, text, icons, animations,
      lists and keypads now match what DGUS writes, byte for byte where it matters

**Now (1.x)**
- [ ] Test on more DWIN models and sizes (help wanted: open an issue with your model)
- [ ] `T5LCFG.CFG` settings in the editor: baud rate, brightness, standby (decoded; the
      panel-specific bytes are kept from a working file)
- [ ] Chat inside the editor, using Claude Code if it is installed
- [x] 1.3: text alignment, screen color themes
- [x] 1.4: Flow view, version history, live updates while an AI agent edits
- [ ] DGUS extras: page transitions, video, camera, icon drag, parameter settings

**Next: open the `.uwin` format to other tools**
- [ ] **Export to LVGL:** turn a `.uwin` project into LVGL v9 C code (`ui.c` / `ui.h`,
      screens, styles, images, fonts) for ESP32, STM32, RP2040 and any display LVGL supports
- [ ] Export to EEZ Studio / SquareLine-style projects, and import back
- [ ] MCU library generator: typed `on_<widget>()` callbacks and `set_<widget>()` calls for
      Arduino, ESP-IDF and STM32 HAL, generated from the project (beyond `ui_gen.h`)
- [ ] Web version (runs in the browser, same editor)

**Goal: DWIN replacement framework**
- [ ] Open firmware that runs `.uwin` projects on ordinary hardware (for example ESP32-S3 or
      RP2040 with any TFT and touch panel) using LVGL
- [ ] Speaks the same DGUS UART protocol (`5A A5 ... 82/83`), so an existing MCU board
      works with it unchanged: swap the DWIN display for any cheap screen
- [ ] Loads projects from SD card or over UART/USB, like `DWIN_SET` today
- [ ] One project file, three targets: real DWIN display, LVGL device, PC simulator

## Author

**[sudo-atharva](https://github.com/sudo-atharva)**: idea, design, hardware testing.

## Built with AI assistance

This project was written with an AI coding assistant:
[Claude](https://www.anthropic.com/claude) (Anthropic), used through Claude Code.
The author ([sudo-atharva](https://github.com/sudo-atharva)) designed it, tested it on real hardware and made the calls; Claude wrote
most of the code under that direction.

## License

MIT, see [LICENSE](LICENSE). Not affiliated with DWIN Technology. DWIN, DGUS and T5L
are DWIN Technology trademarks, mentioned only to describe compatibility.
