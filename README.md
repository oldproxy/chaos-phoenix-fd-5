<h1 align="center">Chaos Phoenix Fd 5 - Fluid Dynamics Simulator on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0a65c2?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><i>Chaos Phoenix Fd 5 - fluid dynamics simulator, fire and smoke, particle-body interaction, GPU acceleration</i></p>

<p align="center"><img src="./assets/cover.png" alt="Chaos Phoenix Fd 5 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install on Windows 10/11</h2>

<p align="center">
  <a href="https://oldproxy.github.io/chaos-phoenix-fd-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Chaos Phoenix Fd 5 is a fluid dynamics simulator with GPU-accelerated fire and smoke.
* On day one you open a sample scene, tweak a simulator, and preview the result.
* After you press Start, the simulation caches to disk and plays back in the viewport.

## First 3 clicks

1. Click **Phoenix FD > Create > Fire/Smoke Simulator** to drop a simulator into the scene.
2. Select the simulator and click the **Preview** button in the Phoenix toolbar to watch the sim run.
3. Click **Phoenix FD > Create > Source** to add an emitter, then press **Start** to bake the cache.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New scene |
| Ctrl+S | Save scene |
| Ctrl+O | Open scene |
| F5 | Open Phoenix simulation panel |
| F9 | Render current frame |
| F10 | Open render setup |
| Shift+Q | Quick preview render |
| Alt+X | Toggle simulator preview |
| Ctrl+B | Clear simulation cache |
| Ctrl+Z | Undo last change |

## Next steps

* **Tune the cache path** - Point the simulation output to a fast drive with enough free space.
* **Layer fire over smoke** - Add a fire source and blend it with an existing smoke sim.
* **Link particles to bodies** - Enable particle-body interaction so debris pushes the fluid.

## FAQ

### Why does my simulation stop partway through the timeline?
The default cache range typically ends before your scene timeline. Open the simulation rollout and extend the frame range, then re-bake from the start.
​
### Can I run the simulation on the GPU instead of the CPU?
Yes. In the simulator's rollout, switch the simulation mode to GPU for fire and smoke to use hardware acceleration instead of the CPU solver.

### Where do my baked simulation files go by default?
Cached frames land in the output path set in the simulation rollout. Check that path before baking and confirm it has room for the full frame range.

## Notes
​
Chaos Phoenix Fd 5 is developed by Chaos Group. All product names, logos, and trademarks are the property of their respective owners. Windows is a trademark of Microsoft Corporation.

<!-- m:492155d0a0 -->
