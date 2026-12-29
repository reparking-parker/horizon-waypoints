# Waypoints 3.1.0 for Horizon 26.4.1

Native client mod for Nightly 2026-12-28 (0ee5716). Use the matching Horizon instance.
Install the source .hmod in the launcher and build native mods. To build from a checkout,
run `cargo horizon-mod build` at the repository root with the matching SDK toolchain.

Press **B** to mark your position or **U** to open the waypoint manager. Scroll or use Prev and Next. Click Hide or Show to toggle a marker, Delete to review and confirm removal, or Group to cycle saved groups. Done or Escape closes the menu. Use `/wp list` for a chat list. Change the bindings in Controls.
Use `/wp help` for commands. Use `/wp settings` to list numbered options, then
`/wp settings 2` to cycle marker size, for example. This replaces the old custom settings page.
Death markers use the last living position. Saves use `horizon-mod-data/waypoints/waypoints-v1.txt`. Before the first save the mod reads the original
`horizon-mods/.horizon-mod-data/waypoints/` files.

The Windows menu tracks the default GitHub branch. A review branch requires a local package.
