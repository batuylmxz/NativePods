# WinPods

AirPods companion for Windows 11 (identifier `io.github.winpods`). Not yet tested on real hardware.

## Build
Upload these files to the `main` branch of a GitHub repository, open **Actions**, then download **WinPods-installer** from the finished **Build** run. Pushing a tag such as `v0.1.0` also creates a Release.

## Use
- Noise controls need the [MagicAAP driver](https://magicpods.app/magicaap/). WinPods does not include or install it.
- Close other AirPods apps first. `winpods.exe --demo` runs the simulator.
- Product images load from Apple's support site; Apple owns them.
- The installer is unsigned, so Windows SmartScreen may warn you.

License: GPL-3.0.
