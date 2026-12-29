# Waypoints 3.0.1 for Horizon 26.4.1

Native client mod for Nightly 2026-12-28 (0ee5716). Use the matching Horizon instance.
Install the source .hmod in the launcher and build native mods. To build from a checkout,
run `cargo horizon-mod build` at the repository root with the matching SDK toolchain.

Press **B** to mark your position or **U** to list waypoints. Change the bindings in Controls.
Use `/wp help` for commands. Use `/wp settings` to list numbered options, then
`/wp settings 2` to cycle marker size, for example. This replaces the old custom settings page.
Death markers use the last living position. Saves use `horizon-mod-data/waypoints/waypoints-v1.txt`. Before the first save the mod reads the original
`horizon-mods/.horizon-mod-data/waypoints/` files.

The Windows menu tracks the default GitHub branch. A review branch requires a local package.
