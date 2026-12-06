<a id="readme-top"></a>

<div align="center">
  <p><strong>English</strong> · <a href="README.ru.md">Русский</a></p>
  <h1>VAL</h1>
  <p><strong>Virtual Acoustic Laboratory</strong></p>
  <p>GPU simulation of acoustic energy transport through air and porous materials.</p>
</div>

---

## Contents

1. [About the project](#about-the-project)
   - [Built with](#built-with)
   - [Architecture](#architecture)
   - [Model and current limitations](#current-model-and-limitations)
2. [Getting started](#getting-started)
   - [Prerequisites](#prerequisites)
   - [Installation and running](#installation)
3. [Usage](#usage)
   - [Runtime editor](#runtime-editor)
   - [Configuration](#configuration)
   - [Controls](#controls)
4. [Audio import and virtual listener](#audio-and-listener)
5. [Acknowledgments](#acknowledgments)

<p align="right">(<a href="#readme-top">Back to top</a>)</p>

---

<a id="about-the-project"></a>
## About the project

**VAL (Virtual Acoustic Laboratory)** is an experimental desktop application for studying acoustic energy transport through air and porous materials such as felt. It combines a configurable 3D domain, GPU computation of energy-packet trajectories, a time history of energy and volumetric visualization.

The scene is not limited to one predefined object. A single world can hold several independent felt regions and several sound sources. Region geometry, transport coefficients, source position and directivity, timing parameters and visualization settings are stored in `val.toml` and can be edited in the application UI.

The current version uses a Monte Carlo energy-transport method. Each packet travels through air and material regions, accumulates propagation time and may lose energy or change direction. Packet contributions are written to a space-time voxel histogram with a separate channel per source/frequency. An absorbing virtual receiver placed behind the test volume records the energy of packets crossing it and terminates them. A separate offline analyzer processes a loaded audio recording per frequency band and computes an approximate signal at the receiver output.

This is an **energy-transport model, not a coherent acoustic wave model**. Pressure phase, diffraction and interference are not computed yet. Read [Model and current limitations](#current-model-and-limitations) before interpreting results quantitatively.

Project repository: <https://github.com/KilofSweet/NonWolenMaterialSoundEngine>

<a id="built-with"></a>
### Built with

- [Rust](https://www.rust-lang.org/) — application and computation logic.
- [wgpu](https://wgpu.rs/) and [WGSL](https://www.w3.org/TR/WGSL/) — GPU compute and rendering.
- [winit](https://github.com/rust-windowing/winit) — application window and input.
- [egui](https://github.com/emilk/egui) — configuration editing UI.
- [Serde](https://serde.rs/) and [TOML](https://toml.io/) — settings serialization.
- [glam](https://github.com/bitshifter/glam) — vector math and camera computation.

<a id="architecture"></a>
### Architecture

```text
VAL/
├── Cargo.toml                       # Cargo workspace members
├── val.toml                         # active scene, sources, materials and settings
├── configs/                         # presets (TOML)
├── examples/
│   └── serial-two-layer.toml        # example with two felt layers
└── crates/
    ├── val-core/                    # configuration, acoustic formulas and RNG
    ├── val-felt/                    # voxel media and material structure laws
    ├── val-view/                    # application, egui, wgpu and WGSL shaders
    └── val-ray/                     # legacy 2D experiment excluded from the workspace
```

The active Cargo workspace contains `val-core`, `val-felt` and `val-view`. `val-ray` is kept as a historical experiment in two-dimensional fibre tracing. It uses types from an earlier prototype and is intentionally excluded from the active workspace; building this library is not supported.

Main data flow:

1. `val-core` loads and validates the configuration.
2. `val-felt` generates independent material volumes and merges them into one world with an explicit air medium outside the material regions.
3. `val-view` uploads the medium to the GPU and runs a separate transport computation for each source. All sources write into one shared time-energy histogram.
4. A separate compute pass selects the history values for the current playback time. A fullscreen volumetric renderer visualizes energy in air and felt; the egui interface is drawn on top.

Energy transport is computed once at startup or after pressing **Apply & rebuild**. Playback does not re-run the simulation. While paused, the event loop waits for input or a repaint request from the UI. Camera movement uses the most recently computed energy texture.

<a id="current-model-and-limitations"></a>
### Model and current limitations

Keep the following in mind when interpreting parameters and visualization:

- **Monte Carlo energy transport.** Packets carry an energy weight and propagation time. There is no coherent field, so VAL does not yet model interference, diffraction, standing waves or the temporal shape of acoustic pressure.
- **Paths in air and material.** Air is explicitly segmented and accumulated in the same histogram as felt. Region-boundary crossings are handled separately: a packet cannot jump over a thin block or enter the next block without crossing the previous one. The virtual receiver is an absorbing circular aperture in air; a packet that hits it is recorded and stops.
- **Absorption and scattering.** `sigma_a_m_inv` reduces packet energy on segments inside a material. `sigma_s_m_inv` sets the probability of a scattering event and `anisotropy_g` shapes the distribution of new directions. The frequency exponents `absorption_frequency_exponent`, `scattering_frequency_exponent` and `air_absorption_frequency_exponent` scale the corresponding coefficients relative to 1 kHz; they are tunable power-law approximations, not measured spectral curves.
- **Medium boundaries.** Reflection and refraction use an approximate acoustic-impedance model for fluid-like media. It is not a full poroelastic or fibrous material model.
- **Density and porosity.** `effective_density_kg_m3` takes part in the approximate impedance calculation at the air/material boundary. `density_kg_m3` (bulk density) and `porosity` are currently metadata and do not affect packet transport on their own.
- **Frequency.** Each source has its own energy-history channel and its own receiver result. `frequency_hz` sets the computation frequency on which air and material absorption depend through the power-law coefficients. The displayed hue also follows the selected source.
- **Source radius and amplitude.** `radius_mm` sets the size of the visible marker and the clearance used in placement checks; packets are launched from the source centre. `amplitude` is a relative packet energy weight, not acoustic power in watts.
- **Material structure laws.** The gradient law changes local attenuation and sound speed relative to the centre of a given material region. The clump law adds a deterministic spatial variation based on the region seed.
- **Loaded audio recording.** The importer accepts MP3 and PCM/float WAV, downmixes channels to mono and keeps the original sample rate. The "Propagate recording through material → listener" action runs a CPU FFT analysis of the direct source→receiver path: it accounts for path length, frequency-dependent absorption/scattering as losses and approximate boundary transmission, then produces a delayed reconstructed WAV and a spectral-power table. It does not run the GPU Monte Carlo per audio sample: the offline pass does not model diffraction, interference or statistical multipath.
- **Rendering.** Visualization uses fullscreen volumetric ray marching. Geometry is not drawn as instanced cubes/voxels. The procedural material texture settings (felt, woven, smooth or random fibres) affect the visible structure of the volume but do not replace a physical model of a fibrous porous medium.
- **Number of regions.** Material boundary buffers are limited by the actual storage-buffer limits of the selected GPU. The configuration imposes no arbitrary fixed cap on the number of regions.

Presets and material coefficients are experimental values, not a verified measurement database. Replace them with measured data for quantitative work.

<p align="right">(<a href="#readme-top">Back to top</a>)</p>

---

<a id="getting-started"></a>
## Getting started

<a id="prerequisites"></a>
### Prerequisites

- A current stable Rust and Cargo. Install via [rustup.rs](https://rustup.rs/).
- A GPU and driver supporting `wgpu`, compute shaders and 3D textures.
- A windowing environment supported by `winit`.

VAL uses the dependency versions listed in the crate manifests. On Linux, the system libraries for the chosen `winit` backend must be installed and a working Vulkan or OpenGL driver configured. 3D-texture, storage-buffer and compute-workgroup limits are read from the selected GPU at startup.

<a id="installation"></a>
### Installation and running

1. Clone the repository:

   ```sh
   git clone https://github.com/KilofSweet/NonWolenMaterialSoundEngine.git VAL
   cd VAL
   ```

2. Review `val.toml`.

3. Build and run the desktop application:

   ```sh
   cargo run --release -p val-view
   ```

4. Run the tests of the active workspace:

   ```sh
   cargo test --workspace
   ```

On the first build Cargo resolves dependencies and creates `Cargo.lock`. No API keys or external services are required.

<p align="right">(<a href="#readme-top">Back to top</a>)</p>

---

<a id="usage"></a>
## Usage

<a id="runtime-editor"></a>
### Runtime editor

The **Properties** panel (right) edits the draft configuration; emitters and materials are selected in the **Scene** list on the left. The Properties panel can be freely resized and collapsed with the ▶ button. The interface language (English / Русский) is switched in the top bar and remembered in `val-lang.txt`. The viewport has two modes: **Packet paths** and **Wave field**.

| Section | Settings |
|---|---|
| Viewport overlays | World/material boundaries; packet-path debug mode. |
| Playback (timeline) | Pause/play, reset, timeline position, playback speed and displayed frequency. |
| Sound emitters | Add, remove and select sources; name, position, radius, frequency, amplitude, direction and cone angle. MP3/WAV import, waveform/spectrum view, building a set of frequency sources. |
| Felt materials | Add, remove and select regions; AABB bounds, absorption, scattering, anisotropy, sound speed, densities, porosity, frequency exponents, seed, gradient/clump laws, colour, opacity and fibre type/scale/contrast. |
| World listener | Position, normal and radius of the absorbing aperture; per-source/frequency report and CSV export. |
| Audio analysis | Offline processing of the decoded recording up to the receiver; input/received/lost power plots, spectrum CSV and reconstructed WAV export. |
| World and air | World size, voxel size, sound speed, density, absorption and absorption frequency exponent of air, world seed. |
| Camera | Look-at target, yaw, pitch, zoom limits and movement speed. |
| Transport and time | Packets per source, maximum path segments, step length, timeline rate and time-histogram resolution. |
| Visualization | Shell thickness, energy gain in air and material, source glow, image fade, opacity limits and high-energy colour. |
| Rendering | Internal resolution scale, render-target size, FPS cap and pause on focus loss. |

Numeric fields are clamped to the ranges accepted by validation (for example, positions stay inside the world, material bounds keep min below max and snap to the voxel grid, step length cannot exceed the voxel size).

**Scene overlays:**

- **Show world/material boundaries** independently toggles the world wireframe and the AABB wireframes of all material regions. It is a visual overlay only: simulation geometry does not change.
- **Packet paths** shows segments of the real packet trajectories recorded by the compute shader during the solve. For each source an index-uniform sample of up to 64 trajectories and up to 128 segments per trajectory is stored (the actual number may be reduced by GPU limits or `max_steps`). All packets still contribute to the energy histogram; only the diagnostic sample for drawing is limited. Line colour depends on the source index, brightness on the packet's remaining energy. This shows the full recorded path, not an animated current-position marker.

**Apply & rebuild** validates the draft, recreates the material field and GPU resources, then computes the packet history for each source. The timeline is reset. The computation currently runs synchronously in the application loop, so a large scene may make the window temporarily unresponsive.

**Save val.toml** validates and writes the draft to `val.toml` but does not apply it to the running simulation. To use the saved changes in the current session, also press **Apply & rebuild**.

Playback position, pause state, playback speed and the selected frequency are temporary session settings and are not saved to `val.toml`. After a rebuild the initial displayed frequency follows the active source, but the computed histories of all sources are already in the shared histogram.

| Session parameter | Initial value / range | Behaviour |
|---|---|---|
| `time_us` | `0.0` µs / `0..=(energy_time_bin_us × energy_time_bins)` | Current playback position in the recorded history. Stops at the end of the available range. |
| `speed` | `1.0×` / `0.05×..=16×` | Multiplies `timeline_rate_us_per_second` when advancing displayed time. |
| `paused` | `false` | Plays the history on start; pauses automatically at its end. |
| `frequency_hz` | Frequency of the selected source / `1..=200000` Hz | Affects the visualization hue. Does not re-run the computation or filter the history by frequency. |

On a validation error the interface shows a configuration or placement message and suggests a geometric correction when one can be computed. Material regions must match the voxel grid and must not overlap. Sources must fit inside the world and keep a clearance from material regions.

<a id="configuration"></a>
### Configuration

`val.toml` is the main configuration file. Unless stated otherwise, lengths are in millimetres. Material bounds define a half-open box: the minimum face is included, the maximum face is not.

Several sources are given as repeated `[[emitters]]` tables and several felt regions as repeated `[[materials]]` tables. Example:

```toml
[[emitters]]
name = "main-emitter"
position_mm = [18.0, 48.0, 48.0]
radius_mm = 3.2
frequency_hz = 20000.0
amplitude = 1.0
direction = [1.0, 0.0, 0.0]
cone_half_angle_degrees = 25.0

[[emitters]]
name = "upper-emitter"
position_mm = [18.0, 24.0, 48.0]
radius_mm = 3.2
frequency_hz = 8000.0
amplitude = 0.35
direction = [1.0, 0.0, 0.0]
cone_half_angle_degrees = 35.0

[[materials]]
name = "warm-felt"
bounds_min_mm = [64.0, 16.0, 16.0]
bounds_max_mm = [96.0, 80.0, 80.0]
sigma_a_m_inv = 60.0
sigma_s_m_inv = 8.0
anisotropy_g = 0.55
sound_speed_mps = 220.0
density_kg_m3 = 180.0
effective_density_kg_m3 = 1.8
porosity = 0.82
visual_color = [0.95, 0.43, 0.12]
visual_opacity = 0.012
gradient_axis = 1
gradient_strength = 0.5
clump_scale_per_m = 150.0
clump_strength = 0.8
```

Default values and the full set of fields are also given in `val.toml`. An example of two consecutive layers is in `examples/serial-two-layer.toml`: the second layer sits behind the first along positive X relative to the main source.

#### Full parameter reference

All serializable properties are listed below. Defaults are used when a parameter is absent from the TOML. The editor changes a draft: press **Apply & rebuild** to apply simulation parameters and **Save val.toml** to save.

##### Top-level structure

| TOML key | Type | Purpose |
|---|---|---|
| `[world]` | table | World grid and ambient air properties. |
| `[[emitters]]` | array of tables | One independent sound source per entry; all sources are computed on rebuild. |
| `[listener]` | table | Absorbing virtual receiver. |
| `[simulation]` | table | Common packet-transport and time-history parameters. |
| `[render]` | table | Internal rendering resolution and frame rate. |
| `[camera]` | table | Initial camera position, zoom limits and navigation speed. |
| `[visualization]` | table | Display of the precomputed energy history. |
| `[[materials]]` | array of tables | Non-overlapping AABB felt regions and material/appearance parameters. |

##### `[world]`

| Parameter | Type / default | Units and behaviour |
|---|---|---|
| `dimensions_mm` | `[128.0, 96.0, 96.0]` | World width, height and depth along X/Y/Z. The lower corner is at `[0, 0, 0]`. Each dimension must be finite, positive, fit the `u32` coordinate range and be an integer multiple of `voxel_size_mm`. |
| `voxel_size_mm` | `1.0` | Edge of a cubic voxel. Sets spatial resolution and memory use; must be finite and greater than zero. World sizes and material bounds must match this grid. |
| `air_speed_mps` | `343.0` | Speed of sound in air. Used for packet propagation time and boundary refraction; must be finite and positive. |
| `air_density_kg_m3` | `1.204` | Air density for the approximate air/material impedance; allowed range `0.1..=10.0` kg/m³. |
| `air_absorption_m_inv` | `0.0` | Energy attenuation coefficient in air, m⁻¹, range `0..=100`. Larger values reduce packet energy more as it propagates. |
| `air_absorption_frequency_exponent` | `0.5` | Power-law exponent of air absorption scaling relative to 1 kHz, range `-2..=4`. |
| `seed` | `7` | World seed. Used to derive deterministic seeds for materials without their own `seed`, and takes part in each source's transport seed. |

##### `[[emitters]]`

Repeat this table for each source. Names must be unique (case-insensitive).

| Parameter | Type / default | Units and behaviour |
|---|---|---|
| `name` | string / `emitter-1` | Unique non-empty name for the list and editor. |
| `position_mm` | `[18.0, 48.0, 48.0]` | Source centre in millimetres. All coordinates must be finite; the source must fit in the world including its radius and a half-voxel clearance. |
| `radius_mm` | `3.2` | Finite positive radius of the visible marker and placement clearance. Must fit in the world and keep at least one voxel of clearance to material AABBs. Packets are currently launched from the source centre; this is not a calibrated distributed emitter aperture. |
| `frequency_hz` | `20000.0` | Source frequency in hertz, range `1..=200000`. Defines the energy and receiver frequency channel; also scales air/material absorption and the visualization hue. |
| `amplitude` | `1.0` | Relative packet energy weight, range `0..=100`. Not acoustic power in watts or a calibrated sound pressure level. At least one source must have a positive amplitude. |
| `direction` | `[1.0, 0.0, 0.0]` | Finite non-zero emission-axis vector. The solver normalizes it before sampling directions inside the cone. |
| `cone_half_angle_degrees` | `25.0` | Emission cone half-angle in degrees, range `1..=180`. `180` is an omnidirectional source; a smaller angle concentrates packets around `direction`. |

Each source gets a separate deterministic GPU dispatch; all sources contribute to the shared energy histogram but occupy separate frequency channels. Selecting a source selects its visualization channel and the matching receiver result.

##### `[listener]`

| Parameter | Type / default | Units and behaviour |
|---|---|---|
| `position_mm` | `[120.0, 48.0, 48.0]` | Centre of the absorbing circular aperture in millimetres. The receiver must be inside the world and outside all material regions, usually in the air gap behind the test volume. |
| `normal` | `[-1.0, 0.0, 0.0]` | Non-zero plane normal pointing from the receiver back toward the source. Must face every source. |
| `radius_mm` | `12.0` | Finite positive radius of the circular aperture in millimetres. A packet counts if it crosses the plane inside this circle. |

When a packet crosses the aperture it is recorded in its source/frequency channel and terminated. The GPU result shows received energy, loss and relative transmission percentage; these are relative statistical quantities, not calibrated watts or dB SPL.

##### `[simulation]`

| Parameter | Type / default | Units and behaviour |
|---|---|---|
| `ray_count` | `131072` | Positive number of Monte Carlo energy packets launched by each source on rebuild. Total packets = `ray_count × number of sources`. |
| `max_steps` | `512` | Positive maximum number of spatial segments per packet trajectory. A limit on solver path length/complexity, not on frames or animation time steps. |
| `step_mm` | `0.75` | Nominal transport segment length in millimetres. Must be finite, positive and not exceed one voxel edge. |
| `timeline_rate_us_per_second` | `60.0` | Simulated microseconds per real second at 1× playback speed. Must be finite and positive. Changes viewing speed but does not recompute trajectories. |
| `energy_time_bin_us` | `20.0` | Width of one energy-history time bin in microseconds. Must be finite and positive. A smaller bin gives finer time resolution and uses more memory. |
| `energy_time_bins` | `24` | Positive number of time bins per voxel. Total recorded duration is `energy_time_bin_us × energy_time_bins`; the flat shader index must fit the `u32` range. |

Energy-history memory is proportional to `voxel_count × energy_time_bins × number_of_sources × 4 bytes`. If the configuration exceeds the selected GPU's limits, resource creation is rejected. Reduce voxels, bins or sources, or use a device with higher limits.

##### `[[materials]]`

Repeat this table for each felt region. Names must be unique and region AABBs must not overlap. Bounds are half-open: minimum faces included, maximum faces excluded. All values are in millimetres and must lie on the world voxel grid.

| Parameter | Type / default | Units and behaviour |
|---|---|---|
| `name` | string / `warm-felt` | Unique non-empty region name shown in the editor and scene (case-insensitive uniqueness). |
| `bounds_min_mm` | `[64.0, 16.0, 16.0]` | Included lower AABB corner along X/Y/Z in millimetres. |
| `bounds_max_mm` | `[112.0, 80.0, 80.0]` | Excluded upper AABB corner along X/Y/Z in millimetres. Each maximum must exceed its minimum; the default leaves an air gap before the receiver at X=120 mm. |
| `sigma_a_m_inv` | `60.0` | Finite absorption coefficient in m⁻¹, range `0..=10000`. Reduces packet energy on path segments inside the material. |
| `sigma_s_m_inv` | `8.0` | Finite scattering coefficient in m⁻¹, range `0..=10000`. Sets the probability of a scattering event on a segment inside the material. |
| `anisotropy_g` | `0.55` | Scattering-direction anisotropy, range `-0.99..=0.99`. Positive values bias the distribution forward, negative backward. |
| `sound_speed_mps` | `220.0` | Local speed of sound in m/s, range `40..=343`. Affects propagation time and approximate boundary refraction. |
| `density_kg_m3` | `180.0` | Positive finite bulk density in kg/m³. Currently stored as material metadata and not used by the transport solver. |
| `effective_density_kg_m3` | `1.8` | Effective dynamic density in kg/m³, range `0.1..=100`. Used in the approximate acoustic impedance at the air/material boundary; differs from bulk density. |
| `porosity` | `0.82` | Porosity fraction, range `0..=1`. Currently descriptive metadata and does not change packet transport on its own. |
| `absorption_frequency_exponent` | `0.5` | Power-law exponent of absorption scaling relative to 1 kHz, range `-2..=4`. |
| `scattering_frequency_exponent` | `0.7` | Power-law exponent of scattering scaling relative to 1 kHz, range `-2..=4`. |
| `visual_color` | `[0.95, 0.43, 0.12]` | Base RGB tint in linear colour space, each channel `0..=1`. Also sets the region boundary glow colour in the viewport. |
| `visual_opacity` | `0.012` | Base opacity of the material volume before energy-dependent opacity is added; range `0..=1`. |
| `texture_pattern` | `0` | Procedural pattern: `0` non-woven felt, `1` woven, `2` smooth, `3` random fibres. |
| `texture_scale_mm` | `0.9` | Visible fibre scale in millimetres, range `0.05..=50`. |
| `texture_strength` | `0.72` | Procedural pattern contrast, range `0..=1`. |
| `texture_direction_degrees` | `0.0` | Fibre orientation in the XY plane, degrees, range `-360..=360`. |
| `seed` | `null` | Optional unsigned integer region seed. If unset (`None`/`null`) it is derived deterministically from `world.seed` and the material's index. An explicit seed decouples the material structure from this derived value. |
| `gradient_axis` | `1` | Axis of the gradient law: `0` = X, `1` = Y, `2` = Z. |
| `gradient_strength` | `0.5` | Gradient coefficient, range `0..=5`. The multiplier is neutral at the centre of the local region and changes local absorption, scattering and sound speed along `gradient_axis`; `0` disables the gradient. |
| `clump_scale_per_m` | `150.0` | Finite positive spatial noise scale in m⁻¹ for the deterministic clump law. Larger values give finer spatial variation. |
| `clump_strength` | `0.8` | Strength of clump-noise modulation, range `0..=1`; `0` disables the law. |

Material boundaries are shown as glowing wireframe boxes while editing, including for changes not yet applied. Each region has edge glow and a label; the selected region is brighter. World bounds act as an extra spatial frame. Draft-bounds visualization stays available even when overlap/out-of-world validation fails, so the problematic geometry can be seen. Bulk density and porosity are currently metadata; do not interpret them as active transport coefficients.

##### `[camera]`

| Parameter | Type / default | Units and behaviour |
|---|---|---|
| `target_mm` | `[64.0, 48.0, 48.0]` | Initial point the orbit camera looks at, in millimetres of world coordinates. |
| `yaw_radians` | `-0.55` | Initial horizontal orbit angle in radians; must be finite. |
| `pitch_radians` | `0.35` | Initial vertical orbit angle in radians. The camera clamps it to `-1.5..=1.5`. |
| `distance_mm` | `240.0` | Initial camera distance from the target in millimetres. Must be positive and between the minimum and maximum distance. |
| `min_distance_mm` | `40.0` | Minimum zoom-in distance in millimetres; positive and not above `max_distance_mm`. |
| `max_distance_mm` | `750.0` | Maximum zoom-out distance in millimetres; not below `min_distance_mm`. |
| `movement_speed_mps` | `0.06` | Finite positive speed of camera-target movement in m/s with the navigation keys. |

Camera position, target and navigation change only the view, not the acoustic computation. Camera changes made in the panel take effect after the configuration is applied.

##### `[visualization]`

| Parameter | Type / default | Units and behaviour |
|---|---|---|
| `wave_shell_thickness_mm` | `2.5` | Positive thickness of the front-visualization shell in millimetres. Does not affect packet segment length. |
| `air_wave_gain` | `1200.0` | Non-negative factor mapping normalized packet energy to air brightness. A display parameter, not a physical simulation gain. |
| `source_glow_gain` | `1.0` | Non-negative brightness multiplier for the selected source glow. Other source markers stay visible in the editor. |
| `felt_energy_gain` | `1200.0` | Non-negative factor mapping packet energy deposited in material voxels to material brightness and response. |
| `felt_base_opacity_multiplier` | `1.0` | Non-negative multiplier of the material base opacity `visual_opacity`. |
| `voxel_fade_ms` | `0.008` | Finite positive time of exponential visual persistence/decay in milliseconds. Affects only energy display, not physical packet dwell time or absorption. |
| `felt_energy_max_opacity` | `0.10` | Maximum alpha of a felt voxel at maximum normalized energy response, range `0..=1`. |
| `air_wave_max_opacity` | `0.22` | Maximum alpha of energy samples in air, range `0..=1`. |
| `energy_hot_color` | `[1.0, 0.88, 0.42]` | Linear RGB colour a felt voxel approaches at high accumulated energy. Each channel in `0..=1`. |

##### `[render]`

| Parameter | Type / default | Units and behaviour |
|---|---|---|
| `resolution_scale` | `0.22` | Fraction of window width/height used for internal volumetric rendering; range `0.1..=1.0`. Lower values reduce ray-marching cost but soften the image. |
| `max_width` | `420` | Positive maximum width of the internal render target in pixels. The actual size is also limited by `resolution_scale` and window size. |
| `max_height` | `315` | Positive maximum height of the internal render target in pixels. The actual size is also limited by `resolution_scale` and window size. |
| `target_fps` | `60` | Target frame rate, range `5..=60` FPS. Controls repaint frequency, not the amount of already computed transport work. |
| `pause_when_unfocused` | `true` | Pauses timeline playback when the application window loses focus. The recorded energy history is kept. |

#### Scene preview and rebuild

Source markers and material AABB wireframes in the editor show the **draft** configuration. They are projected with the same aspect ratio as the reduced-resolution volumetric renderer and drawn over the upscaled scene, so they update while you change positions and bounds, before pressing Apply. The selected source is highlighted in amber, the others in cyan. Material bounds use the region's configured colour; the selected region is brighter.

The two overlay toggles are UI state and are not written to `val.toml`: boundaries are on by default and path debug is off. The boundary toggle hides or shows the world and material AABB wireframes without touching the simulation. Packet paths mode enables GPU line segments of the stored trajectories. The sample is recorded during the normal transport solve even while the lines are hidden; the toggle only controls drawing. Lines show the real computed paths and may pass over the material visualization: the scene has no separate depth buffer yet to hide lines behind volumetric objects.

**Apply & rebuild** validates the draft, rebuilds the material field, recreates GPU resources and computes the packet history for each source. The egui context and window-input state are recreated for the new renderer so that the new font texture is uploaded into the new texture set; UI memory is copied over, preserving panel state, scroll position and widget state. The timeline is reset. The computation is synchronous, so a large scene may block the window temporarily.

Energy-history memory is proportional to `voxel_count × energy_time_bins × number_of_sources × 4 bytes`. VAL sets no fixed world memory limit. The application checks arithmetic overflow, available host memory (when the OS allows querying it) and the real GPU limits for textures, buffers and compute dispatch. If the configuration exceeds the selected device, resource creation is rejected. Reduce voxels or time bins, or use a GPU with higher limits.

<a id="controls"></a>
### Controls

| Input | Action |
|---|---|
| Hold left mouse button and move | Orbit the camera. The drag must start over the scene area. |
| Mouse wheel | Zoom the camera in/out over the scene area. |
| `W` / `A` / `S` / `D` | Move the camera target. |
| `Q` / `E` | Move the camera target down/up. |
| `Space` | Pause/resume playback. |
| `R` | Reset the timeline to zero. |
| `[` / `]` | Decrease/increase playback speed. |
| `,` / `.` | Step the timeline by one configured bin. |
| `-` / `=` | Decrease/increase the displayed frequency. |

Camera input is routed by the scene-area rectangle: orbit and wheel work when the gesture starts over the scene, not over an editor panel. A drag that has started stays active even if the cursor crosses a panel and ends on button release. Keyboard navigation is disabled while an editor text field is receiving input; key releases are always tracked so movement does not stay stuck after a focus change or rebuild.

<p align="right">(<a href="#readme-top">Back to top</a>)</p>

<a id="audio-and-listener"></a>
## Audio import and virtual listener

The importer accepts MP3 and WAV (PCM 8/16/24/32-bit or IEEE-float 32-bit). Multichannel recordings are downmixed to mono for the current analysis; the sample rate is preserved. The window shows a miniature waveform of the source signal and a summary spectrum. **Create 8-band emitter set** builds up to eight logarithmically spaced frequency sources from the average spectrum. After **Apply & rebuild** the GPU computes a separate frequency channel for each such source.

The virtual receiver is configured in Properties → **World listener**. The GPU receiver is an absorbing circular aperture: when a packet crosses its plane inside the radius, the energy is added to the corresponding source's result and the packet stops. **GPU listener capture by emitter frequency** shows the received energy and transmission percentage for each source. The result can be exported to CSV.

For the loaded recording a separate command, **Propagate recording through material → listener**, is available. It uses a CPU FFT and the frequency response of the direct path from the selected source to the receiver, then builds a mono output recording with the estimated propagation delay. Plots show input, received and lost spectral power; CSV and WAV export are available.

**Audio analysis limitation:** this offline pass does not feed each audio sample into the GPU Monte Carlo solver. It estimates the direct path, frequency-dependent absorption/scattering and boundary transmission; it does not reconstruct coherent field phase, diffraction, interference or statistical multipath. Treat the result as an approximation for comparative analysis, not as an exact recording of a physically measured signal.

### Procedural material structure

Properties → **Felt materials → Appearance** sets the base colour and opacity, the pattern (non-woven felt, woven, smooth or random fibres), and fibre scale, contrast and direction. These parameters shape the visible procedural pattern of the volume and do not replace a microstructural acoustic model. **Gradient strength**, **Clump scale** and **Clump strength** separately change the local inhomogeneity of the medium.

---

<a id="acknowledgments"></a>
## Acknowledgments

- [Best-README-Template](https://github.com/othneildrew/Best-README-Template) — documentation structure.
- [wgpu](https://wgpu.rs/) — portable GPU compute and rendering.
- [egui](https://github.com/emilk/egui) — immediate-mode interface.
- [Rust](https://www.rust-lang.org/) and the community of open-source libraries in its ecosystem.

<p align="right">(<a href="#readme-top">Back to top</a>)</p>
