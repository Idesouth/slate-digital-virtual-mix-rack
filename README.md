<h1 align="center">Slate Digital Virtual Mix Rack - Modular Channel Strip Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-44cc11?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Slate Digital Virtual Mix Rack - console emulation, channel strip plugin, modular mixer, VMR modules</i></p>

<p align="center"><img src="./assets/cover.png" alt="Slate Digital Virtual Mix Rack on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://idesouth.github.io/slate-digital-virtual-mix-rack/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Slate Digital Virtual Mix Rack
​
Slate Digital Virtual Mix Rack is a modular channel strip plugin for Windows that hosts console emulations and processing modules inside a single rack window. Mixing engineers load and reorder modules per track, combining EQ, compression, saturation, and console color without separate plugin instances.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB |
| GPU or network | Internet connection for iLok and license activation | Wired connection during install |
| Storage | 2 GB free for plugin and modules | 10 GB free on SSD |
| Product-specific | iLok account with VMR license | iLok USB dongle for offline machines |

## Recipes

### Recipe 1: Add Virtual Mix Rack to a vocal track in your DAW

Load VMR as an insert and start building a vocal chain.

1. Open your DAW mixer and click the insert slot on the vocal track.
2. Choose VST3 or VST and select Virtual Mix Rack from the plugin list.
3. In the VMR window, click an empty module slot and pick a console emulation such as FG-N or FG-S.
4. Add a second slot with an EQ module, then a third with a compressor module.
5. Save the chain with the rack preset menu so you can recall it on other vocals.
​
**Gotcha:** VMR inserts are stereo or mono depending on how the DAW instantiates them, so confirm the track format before building the chain.

### Recipe 2: Reorder modules to change the processing order

Swap a compressor and EQ so the signal flow matches your intent.

1. Click and hold the header bar of the module you want to move.
2. Drag it left or right onto the target slot position.
3. Release when the slot highlights to drop it in place.
4. Solo the track and A/B the new order against the previous one.

**Gotcha:** Moving a console emulation after a compressor changes gain staging, so trim the output knob on the module feeding the next stage.
​
### Recipe 3: Save a custom rack as a preset for reuse

Store a full module chain so it loads in one click on the next session.

1. Build the module chain in an empty VMR instance.
2. Click the preset menu at the top of the rack window.
3. Choose Save As and name the preset by source type, for example "Lead Vox Chain".
4. Load it later from the same preset menu on any VMR instance.

**Gotcha:** Presets store module types and settings, not the audio, so keep the preset name close to the instrument or bus it was built for.

### Recipe 4: Match console emulation gain to avoid clipping

Balance output level when stacking multiple modules in one rack.

1. Add the console emulation module first in the chain.
2. Watch the module output meter while playing the loudest part of the track.
3. Pull the output knob down until peaks sit below 0 dBFS on the module meter.
4. Repeat the trim after each added module so the next stage sees a sane level.

**Gotcha:** Some console modules add drive at default settings, so a chain that looked clean in solo can clip the master bus once combined.

### Recipe 5: Route VMR to a bus with multiple tracks

Use one rack across a drum bus or backing vocal group.

1. Create an aux or bus track in your DAW and name it for the group.
2. Insert Virtual Mix Rack on the bus, not on each source track.
3. Send the individual tracks to the bus using their output routing.
4. Build the module chain on the bus and set the wet/dry balance to taste.

**Gotcha:** Modules are not parallel by default, so use your DAW's send and return if you need a blended dry signal alongside the processed bus.

### Recipe 6: Update VMR modules through the Slate Digital installer

Keep modules and the rack host on the same version.

1. Open the Slate Digital Connect application from the Start menu.
2. Sign in with your Slate Digital account.
3. Select Virtual Mix Rack and click Update or Install.
4. Rescan plugins in your DAW after the installer finishes.

**Gotcha:** If your DAW caches the plugin, a stale VMR can hide new modules until you clear the plugin cache and rescan.

## FAQ

### Can I run Virtual Mix Rack without an iLok USB dongle?

Yes. Machine-based iLok authorization works for most setups, and a physical dongle is only needed when you move between computers without re-authorizing.

### Does VMR support VST2 as well as VST3 on Windows?

The installer typically provides both formats, so pick VST3 in modern DAWs and keep VST2 only for hosts that still require it.

### Why do some modules show as locked inside the rack?

Locked modules are not covered by your current license, so authorize the missing module in Slate Digital Connect or remove that slot from the chain.
​
### Can I use VMR on a mono track and still get stereo effects?

VMR processes in the format the DAW provides, so insert it on a stereo track or a stereo bus if you need modules that widen the image.

## Notes

Slate Digital Virtual Mix Rack, VMR, and the module names referenced here are trademarks of Slate Digital. Windows is a trademark of Microsoft. Module availability and installer behavior depend on your license and plugin version.

<!-- m:987b945a93 -->

