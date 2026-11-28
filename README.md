# hremap

A key and mouse remapper for Linux with **per-application layers**. It works on Wayland (KDE Plasma, GNOME) and on any X11 desktop.

hremap grabs your keyboards and mice, re-emits their events through a virtual device, and changes what the keys do depending on the focused window. Think of it as a small, scriptable alternative to AutoHotkey or vendor mouse software.

## Features

- Remap keys, mouse buttons and the scroll wheel to keys or combos
- Combo triggers (`Ctrl` + `Right click`)
- **Layers** with inheritance, and **shift layers** active only while a key is held
- **Per-window profiles** matched on window class or title
- **Macros** (hold / toggle / once) with timed press and release steps
- Launch commands and change system volume
- Hot-plug: devices connected later are picked up automatically
- Stuck-key protection when the focused window changes
- Runs as a systemd user service

## Requirements

**Desktop:** KDE Plasma or GNOME (Wayland or X11), or any other X11 desktop such as XFCE, Cinnamon, MATE or i3. Window-aware profiles depend on this; hremap exits on other Wayland compositors (Hyprland, Sway, ...). The GNOME extension declares support for GNOME Shell 45-50.

**System:**
- Linux with systemd (the installer sets up a user service) and `sudo`
- A `/dev/uinput` device, plus membership of the `input` and `uinput` groups (the installer sets this up)
- KDE only: `dbus-monitor` (package `dbus-tools` on Fedora, `dbus-bin` on Debian/Ubuntu)
- Other X11 desktops only: `xprop` (package `xorg-xprop` on Fedora/Arch, `x11-utils` on Debian/Ubuntu)
- Optional: PipeWire's `wpctl`, only for the `volume` action

The installer uses `sudo`, `usermod`, `groupadd` and udev, which exist on all mainstream distros. It was only tested on Fedora (KDE).

## Install

Build requirements:

- Rust toolchain (stable, edition 2021) from [rustup.rs](https://rustup.rs)
- C toolchain, `pkg-config` and the udev development files:

| distro | packages |
|---|---|
| Fedora | `gcc pkgconf-pkg-config systemd-devel` |
| Debian / Ubuntu | `build-essential pkg-config libudev-dev` |
| Arch | `base-devel` (udev is part of `systemd-libs`) |

Then:

```bash
git clone https://github.com/hansyulian/hremap.git
cd hremap
./install.sh
```

The script builds a release binary and sets everything up. It will ask for your `sudo` password. In order, it:

1. Detects KDE, GNOME or another X11 desktop.
2. Builds the release binary and installs it to `/usr/local/bin/hremap`.
3. Copies `config.yaml` (if you made one in the repo root) or `config.yaml.example` to `~/.config/hremap/config.yaml`. An existing config is kept; pass `--replace-config` to overwrite it.
4. GNOME: installs and enables the `focused-window-dbus@hremap` extension. KDE: nothing extra, hremap loads its KWin script itself.
5. Adds you to the `input` and `uinput` groups and writes `/etc/udev/rules.d/99-uinput.rules` so `/dev/uinput` is usable by that group.
6. Creates `~/.config/systemd/user/hremap.service` (realtime scheduling priority 50), enables it and starts it.

**Log out and back in** after the first install so the new group membership applies. On GNOME, the extension may also only be discoverable after logging in again; if the installer says it could not enable it, run `gnome-extensions enable focused-window-dbus@hremap` after logging back in. Then check the service:

```bash
systemctl --user status hremap.service
```

Run `./install.sh` again after pulling updates.

### Uninstall

```bash
systemctl --user disable --now hremap.service
rm ~/.config/systemd/user/hremap.service
sudo rm /usr/local/bin/hremap /etc/udev/rules.d/99-uinput.rules
rm -r ~/.config/hremap ~/.local/share/hremap          # optional: config and data
rm -r ~/.local/share/gnome-shell/extensions/focused-window-dbus@hremap   # GNOME only
```

## Quick start

Edit `~/.config/hremap/config.yaml`, then restart:

```bash
systemctl --user restart hremap.service
journalctl --user -u hremap.service -f      # logs
```

The default config makes **CapsLock + H/J/K/L** act as arrow keys, and Ctrl + right-click launch `flameshot gui`. Replace both with your own mappings:

```yaml
default_layer: default
device_names: []                    # [] = all keyboards and mice

layers:
  default:
    mappings:
      - trigger: ["F13"]
        action: { type: key, keys: ["CTRL", "SHIFT", "TAB"] }

profiles:
  - wm_classes: ["code"]            # use this layer when VS Code is focused
    layer: default
```

See **[docs/configuration.md](docs/configuration.md)** for the full reference (all actions, key names, matching rules) and [docs/examples/](docs/examples/) for a sample of every feature.

## Build and run by hand

```bash
cargo build --release
./target/release/hremap path/to/config.yaml
```

Without the installer you need access to `/dev/input/*` and `/dev/uinput` (the groups above). Stop the service first (`systemctl --user stop hremap.service`) so two instances don't fight over the devices. `Ctrl+C` stops it and releases the devices. Logs are printed at info level; there is no verbosity setting yet.

## Troubleshooting

| symptom | cause / fix |
|---|---|
| `No keyboard or mouse devices found` | No device matched `device_names`, or you lack permission on `/dev/input/*`. Check `groups` shows `input`, and log out and in after install. |
| `Permission denied` on `/dev/uinput` | You are not yet in the `uinput` group in this session (log out and in), or the udev rule is missing (`ls /etc/udev/rules.d/99-uinput.rules`). |
| `Unsupported desktop environment` | Not KDE, GNOME or an X11 session (e.g. Hyprland, Sway, COSMIC). |
| X11: no window changes detected | Install `xprop` (see Requirements). |
| GNOME: service exits / `Watcher error` | The `focused-window-dbus@hremap` extension is not enabled. |
| KDE: no window changes detected | Install `dbus-monitor` (see Requirements). |
| Profile never matches | Read the `Detected Window` line in the log and compare the `wm_class` (matching is a substring, case-insensitive). |
| `Unknown key name: X` | See the key list in [docs/configuration.md](docs/configuration.md#key-names). |
| Config change has no effect | Restart the service; the config is read once at startup. |

## How it works

```
 keyboards / mice ──grab (evdev)──►  hremap  ──emit (uinput)──►  virtual keyboard + mouse
                                      ▲
 focused window ──D-Bus (KWin script / GNOME extension)
```

- `src/config/` parses the YAML into lookup tables indexed by key code and modifier state.
- `src/io/` is the event loop: grabbing devices, hot-plug via udev, applying actions and emitting output.
- `src/watcher/` reports the focused window (`kde.rs` loads a KWin script and listens with `dbus-monitor`; `gnome.rs` talks to the bundled extension in `assets/`).
- `src/actions/` holds `launch` and `volume`.

## Security notes

- hremap reads every key you type on the devices it grabs (needed for any remapper). Run only builds you trust.
- Membership of the `input` group lets any program you run read raw keyboard input; `uinput` lets it inject input. This is required for remapping but worth knowing.
- `launch` actions run arbitrary shell commands from your config, so protect `~/.config/hremap/config.yaml` like a shell script.

## Known limitations

- The config is not reloaded live; restart the service.
- Window-aware profiles work on KDE Plasma, GNOME and X11 sessions only. Other Wayland compositors are not supported yet.
- X11: the title is read when a window is focused, not when it changes afterwards.
- `once` macros keep looping until the window changes (see [the macro docs](docs/configuration.md#macro)).
