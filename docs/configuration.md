# Configuration reference

hremap reads one YAML file. The installer puts it at `~/.config/hremap/config.yaml`; when running by hand, pass the path as the first argument (`hremap path/to/config.yaml`, default `./config.yaml`).

The file is read once at startup. **Restart the service after every change:**

```bash
systemctl --user restart hremap.service
```

If the config is invalid, the daemon exits and the reason is in the log (`journalctl --user -u hremap.service -e`).

## Top-level structure

```yaml
default_layer: default      # required: layer used when no profile matches
device_names: []            # required (may be empty): which devices to grab
layers: { ... }             # required: named layers
profiles: [ ... ]           # optional: window -> layer rules
```

### `device_names`

A list of case-insensitive substrings. A keyboard or mouse is grabbed if its name contains any entry. An empty list grabs every keyboard and mouse (touchpads are always skipped). Devices are grabbed exclusively, so only grab what you intend to remap. Devices plugged in later are picked up automatically if they match.

To list device names, run `grep -E 'Name=' /proc/bus/input/devices`.

## Layers

```yaml
layers:
  my_layer:
    parent: other_layer     # optional: inherit its mappings
    mappings:
      - trigger: ["CTRL", "H"]
        action: { type: key, keys: ["LEFT"] }
```

- A layer is a set of `trigger -> action` mappings. Keys with no mapping pass through unchanged.
- `parent` copies all of the parent's mappings first; the child's own mappings override matching triggers. Parents can have parents.
- Exactly one layer is *active* at a time: the profile-selected layer (or `default_layer`), temporarily replaced by a *shift layer* while a `switch_layer` key is held. A shift layer does **not** fall back to the layer underneath, so use `parent` if you want it to keep the base mappings.

### Triggers

A trigger is a list of key names: any number of modifiers plus **exactly one** non-modifier key or mouse button.

- `["F13"]`, `["CTRL", "BTN_RIGHT"]`, `["SHIFT", "ALT", "X"]` are valid.
- `["CTRL"]` (modifier-only) and `["A", "B"]` (two normal keys) are rejected.
- Left and right modifiers are treated alike.
- A mapping with modifiers matches only when exactly those modifiers are held. A mapping without modifiers is the fallback and matches whatever modifiers are held, unless a more specific mapping exists.

Modifier keys themselves are always passed through, so Ctrl/Shift/Alt/Meta keep working normally.

## Actions

### `key`

Presses a key or combo when the trigger is pressed and releases it when the trigger is released, so holding a trigger holds the output (and auto-repeat works). Modifiers you are already holding are not pressed twice.

```yaml
action:
  type: key
  keys: ["CTRL", "SHIFT", "TAB"]
```

Example: [01-basic-remap.yaml](examples/01-basic-remap.yaml)

### `switch_layer`

```yaml
action:
  type: switch_layer
  layer: nav
  mode: shift       # shift | set
```

- `shift`: the target layer is active only while the trigger is held.
- `set`: the target layer becomes active on press and stays active after release, until the focused window changes. Use it with care: with no key in the new layer to switch away you are stuck in it until you change window.

Switching layers happens on press only. Examples: [02-shift-layer.yaml](examples/02-shift-layer.yaml), [03-layer-inheritance.yaml](examples/03-layer-inheritance.yaml)

### `macro`

```yaml
action:
  type: macro
  mode: hold        # hold | toggle | once
  steps:
    - keys: ["1"]
      delay_ms: 5
    - keys: ["1"]
      up: true
      delay_ms: 250
```

A macro is an ordered list of steps that repeats in a loop while the macro is running. Each step:

| field | default | meaning |
|---|---|---|
| `keys` | required | key or combo to press (or release) |
| `up` | `false` | `true` releases the keys instead of pressing them |
| `delay_ms` | `5` | wait after this step before the next one; values below 5 are raised to 5 |

Modes:

| mode | behaviour |
|---|---|
| `hold` | runs while the trigger is held, stops on release |
| `toggle` | one press starts it, the next press stops it |
| `once` | starts on press; presses while running are ignored. It has no end condition of its own, so it keeps looping until the focused window changes |

All running macros are stopped whenever the focused window changes. A step that presses a key without a matching `up: true` step leaves the key held, so pair them as in the example.

Example: [04-macros.yaml](examples/04-macros.yaml)

### `launch`

Runs `command` through `sh -c` when the trigger is pressed. The process is started and not waited for.

```yaml
action:
  type: launch
  command: "flameshot gui"
```

The command runs as your user with the service's environment. Only put commands you trust in the config.

### `volume`

Changes the default audio output through `wpctl` (PipeWire/WirePlumber), on press.

```yaml
action:
  type: volume
  direction: up       # up | down | mute
  amount: 0.05        # optional, fraction of full volume, default 0.1; ignored for mute
```

Volume is capped at 100%. Example: [05-launch-and-volume.yaml](examples/05-launch-and-volume.yaml)

## Profiles

```yaml
profiles:
  - wm_classes: ["firefox", "chromium"]
    layer: browser
  - titles: ["Guild Wars 2"]
    layer: game
```

When the focused window changes, hremap picks a layer:

1. The first profile entry whose `wm_classes` contains a substring of the window's class (case-insensitive), in file order.
2. Otherwise the first `titles` entry matching the window title the same way.
3. Otherwise `default_layer`.

All `wm_classes` rules are checked before any `titles` rule, regardless of file order. Both fields are optional per profile, but `layer` is required.

On a window change, any virtual key held through hremap is released, shift layers are reset and running macros are stopped.

To find a window's class, focus it and look for the `Detected Window = pid: .. wm_class: '..' title: '..'` line in `journalctl --user -u hremap.service -f`.

Example: [06-app-profiles.yaml](examples/06-app-profiles.yaml)

## Mouse buttons and wheel

Mouse buttons are normal keys for triggers and outputs. `WHEEL_UP` / `WHEEL_DOWN` can be used as triggers (each notch counts as a press). Pointer movement is always passed through.

Example: [07-mouse-and-wheel.yaml](examples/07-mouse-and-wheel.yaml)

## Key names

Names are case-insensitive. Aliases separated by `/`.

| group | names |
|---|---|
| Letters, digits | `A`-`Z`, `0`-`9` |
| Function | `F1`-`F24` |
| Modifiers | `CTRL`/`CONTROL`/`LCTRL`, `RCTRL`, `SHIFT`/`LSHIFT`, `RSHIFT`, `ALT`/`LALT`, `RALT`, `META`/`SUPER`/`WIN` |
| Editing | `ENTER`/`RETURN`, `ESC`/`ESCAPE`, `BACKSPACE`, `TAB`, `SPACE`, `DELETE`/`DEL`, `INSERT` |
| Navigation | `UP`, `DOWN`, `LEFT`, `RIGHT`, `HOME`, `END`, `PAGEUP`, `PAGEDOWN` |
| Locks / misc | `CAPSLOCK`, `PAUSE`, `SCROLLLOCK` |
| Punctuation | `MINUS`, `EQUAL`, `LEFTBRACKET`, `RIGHTBRACKET`, `BACKSLASH`, `SEMICOLON`, `APOSTROPHE`, `GRAVE`/`BACKTICK`, `COMMA`, `PERIOD`, `SLASH` |
| Numpad | `NUMPAD_0`-`NUMPAD_9` (or `KP_0`-`KP_9`), `NUMPAD_PLUS`, `NUMPAD_MINUS`, `NUMPAD_MULTIPLY`, `NUMPAD_SLASH`, `NUMPAD_DOT`, `NUMPAD_ENTER` |
| Media | `PLAY_PAUSE`, `NEXT_TRACK`, `PREV_TRACK`, `VOLUME_UP`, `VOLUME_DOWN`, `MUTE` |
| Mouse | `BTN_LEFT`/`LEFT_CLICK`, `BTN_RIGHT`/`RIGHT_CLICK`, `BTN_MIDDLE`/`MIDDLE_CLICK`, `BTN_SIDE`/`MBACK`, `BTN_EXTRA`/`MFORWARD`, `WHEEL_UP`, `WHEEL_DOWN` |

An unknown name stops the daemon at startup with `Unknown key name: ...`.

Tip: many gaming mice and keyboards can send `F13`-`F24`, which nothing else uses. Map the extra buttons to those in the vendor software (or on-board memory), then give them meaning here.

## Examples

| file | shows |
|---|---|
| [01-basic-remap.yaml](examples/01-basic-remap.yaml) | single keys, combos, combo triggers, mouse buttons |
| [02-shift-layer.yaml](examples/02-shift-layer.yaml) | hold-to-activate layers |
| [03-layer-inheritance.yaml](examples/03-layer-inheritance.yaml) | `parent` chains and overrides |
| [04-macros.yaml](examples/04-macros.yaml) | `hold`, `toggle`, `once` |
| [05-launch-and-volume.yaml](examples/05-launch-and-volume.yaml) | `launch` and `volume` |
| [06-app-profiles.yaml](examples/06-app-profiles.yaml) | per-application layers |
| [07-mouse-and-wheel.yaml](examples/07-mouse-and-wheel.yaml) | mouse buttons and wheel |
| [owner-config.yaml](examples/owner-config.yaml) | the author's own config: Logitech mouse + foot pedals + gaming profiles |
