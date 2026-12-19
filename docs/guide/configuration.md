# Configuration

Press `?`, then `Tab`, to change settings inside mandible. A change shows at once and is saved.

The file is `~/.config/mandible/config.toml`, or `~/Library/Application Support/mandible/config.toml` on macOS. You can
edit it by hand, and mandible leaves your comments alone when it saves. A line it cannot read is skipped, and the
footer says which one.

## Settings

Every setting, with its default:

```toml
[ui]
raw_view = false
horizontal_scroll = false
description_preview = true
ascii = false

[sort]
flags = "tool"
commands = "tool"

[colors]
theme = "default"
```

| Setting | Values | Effect |
|---|---|---|
| `raw_view` | `true`, `false` | Start in the tool's own `--help` view, as if you had pressed `t` |
| `horizontal_scroll` | `true`, `false` | `true` scrolls long lines sideways. `false` wraps them. `w` switches the view on screen |
| `description_preview` | `true`, `false` | `false` shows long descriptions in full, in place |
| `ascii` | `true`, `false` | `true` draws with ASCII characters only |
| `flags` | `"tool"`, `"az-sections"`, `"az"` | Where `s` starts on the page: the tool's order, A to Z inside each section, or A to Z |
| `commands` | `"tool"`, `"az"` | Where `s` starts in the commands list |
| `theme` | see below | The colours |

## Themes

`default`, `light`, `high-contrast`, `gruvbox-style`, `nord-style`, `dracula-style`, `catppuccin-style`, `none` (no
colour) and `custom`.

With `custom`, set any of these to a colour name (`black` to `bright-white`) or a number from 16 to 255. One you leave
out keeps the `default` theme's colour.

```toml
[colors]
theme = "custom"
accent = "bright-cyan"   # flag names, focused border
warning = 220            # notices, low confidence
muted = "bright-black"   # secondary text
section = 246            # section headings
group = 240              # group headings
selection = 237          # selection bar
selection_text = 252     # text on the selection bar
```

## Environment Variables

These win over the file:

| Variable | Effect |
|---|---|
| `NO_COLOR` | No colour, like `theme = "none"`. `TERM=dumb` does the same |
| `MANDIBLE_ASCII=1` | ASCII characters, like `ascii = true` |
| `MANDIBLE_CONFIG_DIR` | Read the settings and corrections from this folder instead |
| `MANDIBLE_LOG` | Debug log, written to stderr, for example `MANDIBLE_LOG=debug` |
