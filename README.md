<h1 align="center">Proteus Design Suite - Circuit Simulation and PCB Layout on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-f59e0b?style=flat" alt="Release 2026"></p>

<p align="center"><i>Proteus Design Suite - circuit simulation, PCB layout, schematic capture, microcontroller co-simulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Proteus Design Suite on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://jian-wilson9.github.io/proteus-design-suite/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Proteus Design Suite

Proteus Design Suite is electronic design automation software from Labcenter Electronics. It combines schematic capture, SPICE and microcontroller co-simulation, and PCB layout in one Windows application used for analog, digital, and mixed-mode design work.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 16 GB |
| GPU | DirectX 11 integrated graphics | Dedicated GPU with 2 GB VRAM |
| Storage | 5 GB free space | 20 GB SSD free space |
| License | Local USB hardware key | Network license manager |

## Recipes

### Recipe 1: Simulate a microcontroller blink circuit

Build a working simulation of an LED toggled by a firmware-driven MCU.

1. Open a new project and place a microcontroller from the Library Browser under Microprocessor ICs.
2. Add an LED, resistor, and a DC power terminal from the Terminals toolbar.
3. Double-click the MCU and attach a compiled HEX file in the Program File field.
4. Press the Play button on the Simulation toolbar and watch the LED toggle in the Animation view.

**Gotcha:** If the LED stays dark, check the MCU clock frequency in Edit Component, since firmware delays scale with it.
​
### Recipe 2: Run an analog SPICE sweep

Verify a filter response without building it.

1. Draw the RC network and attach a signal generator from the Generators toolbar.
2. Place a voltage probe at the output node.
3. Open Graph Mode from the View menu and add an analog analysis graph.
4. Choose DC Sweep in the graph dialog, set the source and range, then click Simulate.

**Gotcha:** Probes must sit exactly on the net; a probe on a component pin without a junction can return zero.

### Recipe 3: Create a custom schematic component

Make a reusable part that is not in the stock libraries.

1. Open the Component Editor from the Tools menu and select Schematic Component.
2. Draw the symbol outline and place pins with correct electrical types.
3. Assign the package and pin mapping in the Packaging dialog.
4. Save to a user library and place it from the Library Browser.

**Gotcha:** Unmapped package pins will fail netlist generation, so verify every symbol pin has a package pin.

### Recipe 4: Route a PCB and generate Gerber output

Take a schematic through layout to manufacturing files.

1. Press Netlist to ARES on the toolbar to transfer the design to the PCB layout.
2. Place components inside the board outline and set design rules in the Design menu.
3. Route tracks with the Track Mode button and pour a ground plane with Zone Mode.
4. Export manufacturing data from Output, then Gerber/Excellon and select layers.

**Gotcha:** Run a Design Rule Check before export; unrouted nets and clearance errors otherwise appear in the Gerber.

### Recipe 5: Debug firmware with VSM co-simulation
​
Step through code alongside live circuit signals.

1. Load the HEX or ELF into the MCU and press Play to start the simulation.
2. Open the Source Code window to view the disassembled firmware.
3. Set breakpoints and single-step while watching the watch window and pin states.
4. Add a virtual terminal to the UART pins to read serial output in real time.

**Gotcha:** ELF files preserve symbols and line numbers; using a plain HEX file loses source names in the debugger.

### Recipe 6: Add interactive switches and virtual instruments

Test a design with on-screen controls instead of physical parts.

1. Place switches, pushbuttons, and potentiometers from the Active library.
2. Attach virtual instruments such as an oscilloscope or logic analyzer to the nets.
3. Assign keyboard or mouse actions to switches in their Edit Component dialog.
4. Run the simulation and operate the controls while watching instrument traces.
​
**Gotcha:** Analog instruments slow simulation heavily on large circuits; detach them when not actively measuring.

## FAQ

### How do I switch between the demo and licensed version?

The demo limits are enforced by the installed license key; installing a full license replaces the demo level without reinstalling.

### Why does my simulation report "no program file" for the MCU?

The microcontroller model needs a compiled HEX or ELF attached in Edit Component before simulation can execute firmware.

### Can I import schematics from other EDA tools?

Proteus accepts netlist and DXF imports for layout, but full schematic translation from third-party formats is limited.
​
### Which file format should I use for ARES layout export to a fabricator?

Use RS-274X Gerber plus Excellon drill files; both are produced from the Output menu's Gerber/Excellon command.

## Notes

Proteus Design Suite and ARES are products of Labcenter Electronics Ltd. Windows is a trademark of Microsoft Corporation. Feature names and dialog labels referenced here follow the current release and may change between versions.

<!-- m:bb844851e6 -->

