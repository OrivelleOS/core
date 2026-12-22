# orivelle-compositor

The compositor is a Rust/Smithay host for OrivelleOS. It will run Wayland
applications directly and X11 applications through XWayland.

## Architecture

- **backend**: Winit for nested development first, then DRM/KMS and libinput;
- **display**: Smithay Wayland globals and protocol dispatch;
- **seat**: keyboard, pointer, touch, and focus management;
- **windows**: toplevels, popups, XWayland surfaces, and workspaces;
- **shell**: top bar, dock, launcher, notifications, and glass materials;
- **policy**: reduced transparency, reduced motion, contrast, and power modes.

The current binary is a real nested Winit compositor. It creates a Wayland
socket named `wayland-9`, accepts XDG toplevel clients, renders their surfaces,
and forwards keyboard events through an Orivelle seat. Run it from an existing
graphical session with `ORIVELLE_SPAWN_TERMINAL=1` to open a terminal client.

The next layers are DRM/KMS, libinput, a real shell surface, and XWayland
process management. The build already enables Smithay's XWayland integration
feature so those pieces can be added without changing the project boundary.

