# The Flatpak starts the browser on the computer

xbabel ships as a Flatpak beside the packages for Arch, Debian, Ubuntu, Fedora and openSUSE. The Teams **Session**s and the **MeetingStage** need a Chromium-based browser. In the Flatpak the **Hub** starts the one installed on the computer with `flatpak-spawn --host`. The DevTools pipe goes along as fd 3 and fd 4, so there is still no DevTools port, and the browser ends when the **Hub** ends.

## Considered Options

- **Bundle Chromium in the Flatpak:** rejected. The bundle would grow by several hundred MB, and every browser security fix would need a new xbabel build.
- **No Teams and no meetings in the Flatpak:** rejected. That leaves out what most people install the **Hub** for.

## Consequences

- The Flatpak may start programs on the computer (`org.freedesktop.Flatpak`) and reads its `/usr` (`host-os:ro`). It is a way to install xbabel anywhere, not a protection against xbabel. The README says so.
- Code starts only the browsers the **Hub** looks for outside the sandbox; every other program stays inside.
- The browser must be installed as a normal package. A browser that is a Flatpak itself is not found.
- Settings and **Session**s live under `~/.var/app/io.github.d0dg3r.xbabel/`, apart from those of a normal package.
