# Building and checking Darkpole

## Local build

Use the directory containing `Cargo.toml`. The project uses Rust 2024 and was built with Rust and Cargo 1.97.1. The lockfile pins Rust dependencies. The first Cargo invocation needs a network connection or a populated local registry cache.

```sh
just run
# Equivalent Cargo invocation
cargo run --release --locked
```

On Linux you need a C toolchain, pkg-config, ALSA headers and libraries, a desktop display and GPU drivers. On Windows use the linker and SDK for your Rust toolchain. The game needs no separate asset folder at runtime. An unavailable audio output leaves the game playable in silence.

For a playtest separated from your saves, select a new data directory before launch. On a Unix shell you can run the following.

```sh
DARKPOLE_SAVE_DIR="$(mktemp -d)" cargo run --release --locked -- --windowed --size 1280x720
```

| Launch option | Effect |
|---|---|
| `--size 1440x810` | Initial window size in physical pixels. Accepts 800×450 through 7680×4320. Without this option the game fits a 16:9 window up to 1440×810 on the current display. Offscreen rendering defaults to 1600×900. |
| `--windowed` | Override saved fullscreen preference. |
| `--scale 70` | Render 3D at 70% per dimension, keeping interface text at display resolution. Accepts 50–100. |
| `--mute` | Skip audio device initialization. |
| `--capture DIR` | Write PNG files of staged scenes using the real renderer. No player saves, input grab or audio output. |
| `--scene title,fortress,bench` | Restrict capture or benchmarking to named scenes. The list is in `src/capture.rs`. |
| `--benchmark` | Measure offscreen rendering, with 3 warm-up frames and 150 measured frames per scene. |

## Browser build

Install stable Rust with rustup, [just](https://github.com/casey/just), Bash, awk and Python 3. The build script adds `wasm32-unknown-unknown` if needed. If the exact `wasm-bindgen` CLI specified by `Cargo.lock` is missing, it installs it under `target/web-tools` with Cargo. That first build needs a network connection and can take several minutes. You can also put a matching prebuilt CLI on your PATH.

```sh
just web
# Or choose a different local port
just web 9000
```

Visit [the default local server](http://127.0.0.1:8000/) or your chosen port. Stop the server with Ctrl+C. Run `just web-build` to produce only `target/site/`. Serve that directory over HTTPS or a loopback HTTP server, with `.wasm` served as `application/wasm`. Opening the HTML file directly from disk will fail.

The site uses relative URLs, includes fonts and third-party notices, and needs no account, server logic or external asset service. The generated index pairs the WASM and JavaScript with one build identifier. The browser builds terrain on one thread. It tries WebGPU first, with a WebGL 2 fallback. Append `?renderer=webgl` to test that path explicitly. The launcher uses the native renderer’s `hearth` capture for its background.

### GitHub Pages

`just publish` builds the site and pushes **only the generated files** to the `gh-pages` branch of `origin`. It uses a separate Git index, keeps the previous deployment as its parent and skips an identical build. It leaves your current branch and staged files in place. The source branch is pushed separately. Run this command only when you intend to deploy.

To set up a new fork, push its source and run `just publish`. Check the Pages source and deployment status with the authenticated GitHub CLI.

```sh
gh api 'repos/{owner}/{repo}/pages' --jq '[.html_url, .source, .status]'
```

If Pages is disabled, choose **Settings → Pages → Deploy from a branch → gh-pages → / (root)** in the GitHub repository. GitHub enabled the site on the first push of this project's `gh-pages` branch.

## Architecture

| Code | Responsibility |
|---|---|
| `src/main.rs`, `src/app.rs`, `src/controls.rs` | Entry point, shared frame loop, key bindings, input edges, autosave and settings. |
| `src/app/desktop.rs` | Desktop winit events, window, pointer capture and focus. |
| `src/app/browser.rs`, `web/` | WASM interface, browser presentation, input, mouse capture and Web Audio scheduling. |
| `src/world/` | The fixed-seed world, height field, settlement layouts, spatial tiles, solid geometry, roads, tithe routes and hunting trails. |
| `src/game/` | Persistent campaign data, movement, combat, AI, companion, travel, waypoints, loot, recipes, alarms, legendary hunts and bosses. |
| `src/render/` | wgpu scene preparation, mesh construction, actor poses, weapon models, particles, shadows, sky, snow and post-processing. |
| `src/ui/` | The font and terrain atlases, batched interface drawing, HUD, journal, campaign picker, settings, menus and keyboard navigation. |
| `src/audio.rs`, `src/audio/` | Stereo mixer for CPAL and Web Audio, directional attack warnings, class abilities and adaptive province themes. |
| `src/save.rs` | JSON validation, slots, file and browser storage, replacement and backup recovery. |
| `src/capture.rs`, `tools/reel.rs` | Repeatable screenshot setups and a scripted demonstration of game actions. |

`World` is built once. Terrain samples are four metres apart. A tile covers 128 metres. Four mesh resolutions share the terrain data and use skirts between levels. Extra terrain extends beyond the playable ±3,200 m boundary. The atlas, terrain, enemies and collision system use the same coordinates.

The shared game loop limits a frame's simulated duration to 120 ms, then divides it into steps of at most 10 ms. Mouse movement and key edges are consumed once per frame. Held controls carry through subsequent steps. Vehicle collision subdivides displacement again to keep a boosted snowmobile from passing through thin scenery.

`Run` is the checkpoint. `Game` carries active actors, effects, sounds and movement state. Opening a menu stops simulation. Some save fields refer to world point or actor indices. When editing generation order, preserve those identifiers or provide a save migration. New optional fields use Serde defaults. The first campaign slot is the original root data folder. Other slots have independent temporary files and backups.

`World::shops` uses the settlement index for each counter and preserves point and actor ordering. `Game::purchase` checks the live interaction again before spending scrap. `Run::equip` and `Run::wear` can only select owned gear. Old campaigns start with the Watch coat. Armour modifiers used by the shop, arsenal, HUD and simulation share the data in `src/game/armour.rs`.

### Biomes, enemies and progression

`src/world/biomes.rs` assigns the twelve snowfields to the twelve town indices in campaign order. King's Hollow surrounds the final stronghold. The dominant area drives the atlas, enemy roster and choice of province theme. Blended weights control light, fog, snow and sky. The dressing pass changes the models on existing scatter points and updates collision heights after generation. This keeps roads, quest entrances, random seeds and save identifiers stable.

`src/game/warbands.rs` defines the regional attacks, ranks, level adjustments and rewards. The field atlas looks up an actual garrison member to display the same numbers as the simulation. A local enemy replaces an existing guard in each settlement and at every quest site. The original roster order matters because saves remember defeated defenders. `src/render/warbands.rs` builds both in-game models and atlas portraits. `src/audio/signals.rs` plays the positional warning when the enemy commits to an attack.

The 16 cues in `assets/signals/` were generated with Sound, edited for timing and level, then embedded with `include_bytes!`. Use mono 24 kHz 16-bit PCM WAV files with a standard 44-byte header. The compiler checks the format. Tests check the onset and length of each warning at five playback rates. Both the native and browser game mix the cues before applying vault reflections and the master volume.

`Run::new` takes the hunter's permanent class. The title and campaign menus share the class picker. Previews leave all slots untouched. Creating a new campaign requires a selection and a separate confirmation, with an additional overwrite prompt for an occupied slot. Continue and New Game + retain the stored class. The in-game progression page only reads it.

`src/game/progression.rs` derives the hunter's level and perks from campaign XP. `Run::issued` applies the class to the base weapon, `Run::fitted` adds progression, weapon rank and kit, and `Run::armour_stats` computes health and protection. Use those methods for previews and combat. Class, power timers and a deployed sentry are checkpointed. Saves that predate classes default to Soldier. Old key layouts retain bindings when the vehicle shortcut is removed.

### Weapons and loot

Weapon IDs are stable save indices. `src/game/arsenal.rs` keeps shop rows in unlock order. `STOCK_LEVEL` is keyed by model ID. `src/game/loot.rs` rolls stock from an actor's original position and district. Captains can improve a previously claimed relic. A dropped gun includes the enemy's salvage and persists separately from the actor list. The save retains up to 64 drops. The four equipped slots hold optional IDs and the active slot must always refer to an owned weapon.

`Run::offer` computes the counter preview and price. `Game::purchase` verifies the counter and rechecks the offer. The shop, gunsmith and simulation use `Run::fitted_at` for final stats. Version 1 saves import into version 2 with the saved hunter level on every owned model. The migration runs when reading primary and backup files. The tests exercise three class conversions, empty slots, malformed drops, rank and kit retention, level gates and all thirteen districts.

### The Last Convoy and first orders

`Run::new` starts on the south road after class selection. `Run::stationed` initializes the preview, New Game + and checkpoints from before the convoy. The saved `Opening` phase in `src/game/opening.rs` drives the journal, compass, map, dialogue, crew positions and interaction prompts. A missing phase defaults to `Stationed` so earlier campaigns keep their progress and access to Rune.

`src/game/opening/convoy.rs` computes the moving chassis and passenger position from campaign time. The ride, scripted attack, combat and escort share the same world. Four ambushers spawn after the regular population. A bit per fallen raider preserves kills across checkpoints and deaths. During the walk, the saved column position keeps both crew members on the approach to the south gate. Normal encounters and fast travel resume inside the fortress. The renderer in `src/render/convoy.rs` shares the truck transform, crew offsets and watch fire state with the simulation.

Field Dressings uses the original supply chest’s persistent ID. Hot Rations uses the regular cooking menu with a one-meal allowance at Edda’s fire. The two watch fires can be lit in either order. After both burn, the journal tracks Cold Start. Completing it restores the regional campaign objective and opens the motor pools.

### Town quests and vehicles

Each entry in `src/world/quests.rs` has four orders and a rallying speech. A stable location ID combines the town number and the order's position. `src/game/quests.rs` records the current stage and the destination chosen for the fifth order. Defeated guards and used objects persist independently of acceptance. Append points after generating the original world so old saves still reference the right objects.

`src/world/dungeons.rs` defines both walkable space and the floor plans. A dungeon lowers the terrain under its stair and galleries. The roof and walls use the same solid geometry as the outdoor buildings. `Location::route` finds paths through the open aisles for both the radar and escaping captives. Above ground, captives continue to their town using the paths in `src/game/rescue.rs`. Terrain, actors, bullets and lighting stay in the same world throughout the descent.

`src/game/snowmobile.rs` defines the four steps of Cold Start, the tier specifications and hire rules. Old saves start with the quest available and the old free vehicles in their bays. A completed unlock carries into New Game +. Rune and the courier wreck are independent of the 60 town jobs.

`World::motor_pools` starts with Last Hearth followed by the twelve towns in story order. Corresponding `Run::snowmobiles` entries persist the parked position and heading, riding state or return to the original bay. `Run::fleet` keeps each model's hull, heat, cooldown and next barrel. The motor pool rechecks proximity, town control, quest, level and scrap before issuing a machine. An exchange requires a near stop at the original bay. Remounting keeps the existing machine. The Frostguard have a separate transport and cooldown.

## Verification

Run `just test` to run the release tests and type-check the WebAssembly build. The Rust target must be installed first. Use the commands below for individual checks.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown --bin darkpole -- -D warnings
cargo test --locked
cargo test --release --locked
cargo test --release --locked game::tests::opening
cargo test --release --locked journey_from_the_convoy_to_the_throne -- --nocapture
cargo test --release --locked from_first_tracks_to_a_trophy -- --nocapture
cargo test --release --locked lookout
cargo test --release --locked trade
cargo test --release --locked game::tests::levels
cargo test --release --locked game::tests::warbands
cargo test --release --locked world::biomes
```

The ordinary test suite needs no GPU, audio device or window. The progression test checks all 24 region orders, including the conditions that keep the final boss sealed. The hunting test begins at each trailhead with the starting rifle and follows the tracks through the harvest.

The journey test runs the campaign twice per class. It uses an automated navigator with knowledge of the world and the game's movement, combat and interaction controls. In a fresh campaign the navigator fights off the raiders, accompanies the two survivors, delivers the dressings, prepares broth and lights both fires. It visits Rune, retrieves the starter and pays for transport at free settlements. The first run leaves skill points unspent. After recovering the convoy rifle, the Soldier and Marksman buy higher-level rifles from shops. The Engineer fights the whole campaign using drops and warden rewards without buying guns. The Soldier also leaves Rally unused. After victory, the test spends the earned scrap at Ivar's shop, learns the skill tree and starts New Game +. The navigator can die and respawn. These tests do not predict human completion times.

### Browser verification

Start `just web` in another terminal. The following optional tests use Node.js and Playwright. Install them under the ignored target directory. Normal builds and gameplay need neither.

```sh
npm install --no-save --prefix target/browser-check playwright
target/browser-check/node_modules/.bin/playwright install chromium firefox
node tools/browser-check.cjs --headed
node tools/browser-check.cjs --headed --firefox
node tools/browser-check.cjs --headed --touch
node tools/browser-check.cjs --headed --beacon
node tools/browser-check.cjs --headed --shop
node tools/browser-check.cjs --headed --shop --touch
node tools/browser-check.cjs --headed --weapons
node tools/browser-check.cjs --headed --weapons --touch
node tools/browser-check.cjs --headed --weapons --firefox
node tools/browser-check.cjs --headed --quests
node tools/browser-check.cjs --headed --quests --touch
node tools/browser-check.cjs --headed --intro
node tools/browser-check.cjs --headed --intro --touch
node tools/browser-check.cjs --headed --intro --firefox
node tools/browser-check.cjs --headed --classes
node tools/browser-check.cjs --headed --classes --touch
node tools/browser-check.cjs --headed --classes --firefox
node tools/browser-check.cjs --headed --vehicles
node tools/browser-check.cjs --headed --vehicles --touch
node tools/browser-check.cjs --headed --vehicles --firefox
node tools/browser-check.cjs --headed --network --touch
node tools/browser-check.cjs --headed --levels
node tools/browser-check.cjs --headed --levels --touch
```

Pass a full URL as an additional argument to exercise a deployed build. Each run creates its own temporary browser profile. The desktop check moves, turns, shoots, opens the atlas, saves and reloads. It then damages its own primary checkpoint and verifies recovery of the previous one. The touch check uses Chromium's two-finger input emulation, opens the atlas and checks that rotating to portrait pauses play. Run without `--headed` on a machine that supports 3D rendering in a headless browser. Set `BROWSER_EXE` to select a compatible browser binary.

The touch check also opens the pack, cancels the beacon and calls the Frostguard. The optional `--beacon` check runs a complete deployment in real time. It reloads the game during both the deployment and the cooldown, then calls a second team when the beacon recharges. Keep the browser focused for about three minutes.

`--intro` begins in a clean slot, picks Engineer and uses public controls through Cold Start. It looks around on the truck, reloads the moving checkpoint, fights with the Rivet and sentry, reloads on foot, picks up and switches to the Vigil, and walks to every interaction. It checks both escorts’ progress, the paid transport unlock and the handoff to the town campaign. The touch variant uses a simulated swipe, touch actions and the on-screen stick for every walk and sprint. It uses F5 to sample the campaign between moves. The desktop, class, shop, beacon and vehicle checks import a pre-convoy save in their own temporary profiles to begin inside Last Hearth.

`--weapons` stages a level 17 hunter at Ivar's counter. It checks a locked model, buys a sniper rifle, upgrades the rank 2 starting pistol in its existing slot, confirms again and verifies the restored gear and scrap.

`--shop` walks from spawn to the chest, collects the scrap and trades with Ivar. The desktop version previews a suit, buys Courier mail and changes armour in the field. With `--touch`, it walks with keyboard input, taps Use, buys the Icicle for slot three and attempts an unaffordable second purchase. Both check the checkpoint after a reload.

`--quests` imports an older checkpoint and accepts Siv's order in a freed Briar's End. It stages a completed transport quest at the local bay to pay for a ride. A second checkpoint starts outside Sawtooth Vault with the sentries defeated. The test walks through the arch, checks the drop in elevation, recovers the ledger and walks out on the same canvas. It then returns to Siv, claims payment and reloads. The last section marks the snowmobile, tracks Torvi through the journal and uses staged positions to test the outdoor rescue and payment. The touch variant taps interactions and dialogue buttons while using the keyboard to walk a repeatable path.

`--classes` checks mandatory selection, chooses Engineer, deploys a sentry, uses the biome guide to mark the Crown and checks that progression is read-only. It reloads, checks cooldown, ammunition, scrap and waypoint, cancels a replacement, then starts a Marksman in slot two and compares slot one with the original.

`--vehicles` walks to Rune and the wreck, reloads with the starter, turns in the quest and pays for a Rook. It verifies locked previews, free remounts and cancelling a replacement. Staged high-level saves check the Harrier and Reaver, including a paid upgrade, firing, heat, personal ammo and reload. The touch test uses the keyboard to walk, then taps the action buttons and drives the Reaver with the touch stick.

`--network` interrupts game downloads inside the test browser. It checks recovery after temporary errors, a three-attempt limit during an outage, the connection message and the retry button with an existing save. The touch variant also interrupts the touch controls module.

`--levels` places a level four Engineer in Briar's End with the Lamp hunter still alive. The test deploys a sentry, waits for the kill, checks the base XP, first-kill bonus, level and unspent ammunition, then reloads to verify the saved result.

The Rust tests cover all 60 quests, every gallery and exit, a full walk home for all twelve rescued elves, postgame orders and driving through all thirteen gates. The combat test stages a player at each of the 48 approaches and uses a rifle at the district’s level against live defenders while walking to each objective and back. Isolated encounters check all 13 local attack patterns, timing and counterplay. The equipment tests cover all classes, weapon ranks, kits and suits at multiple player levels.

### Graphics verification

To exercise graphics and shaders on a machine with a GPU backend, run the following.

```sh
cargo run --release --locked -- --capture captures/check --size 1920x1080 --scene title,fortress,legion,bench,atlas,kilnjaw,spoor,king
cargo run --release --locked -- --capture captures/convoy --scene truck,volley,crash,skid,bail,landing,raiders,truck_wreck,escort,gate,report,dressings,medic,rations,first_watch,first_orders,watch_lit,convoy_handoff
cargo run --release --locked -- --capture captures/flight --scene wind,wind_map,launch,dive,court,basilica,vespers,choir,crown
cargo run --release --locked -- --capture captures/frostguard --scene beacon,blocked,snowmobile,dismount,frostguard,withdraw,cooldown
cargo run --release --locked -- --capture captures/shops --scene gun_drop,salvage,mercy,vesper,rivet,rearm,stall,counter,shut,trader,shop,courier,veil,gunner,warden_mail,armour,outfit,trade_map
cargo run --release --locked -- --capture captures/stories --scene quest_giver,quest_offer,town_quests,quest_sites,quest_map,quest_return,quest_guide,speaker_01,speaker_24
cargo run --release --locked -- --capture captures/vaults --scene barrow,stairs,gallery,ledger,ice_gate,coal_gate,choir_gate,ice_vault,coal_vault,choir_vault
cargo run --release --locked -- --capture captures/field --scene motor_pool,drive_town,snowmobile_gate,captive,rescue_run,rescue_home,fetters
cargo run --release --locked -- --capture captures/classes --scene class_picker,soldier,marksman,engineer,progression,rally,dead_calm,sentry,class_guide
cargo run --release --locked -- --capture captures/machines --scene cold_start,wreck,starter,cold_return,hire,hire_wolf,hire_harrier,hire_reaver,exchange,return_bay,harrier,reaver,parked_reaver
cargo run --release --locked -- --capture captures/biomes --scene lanternwood,bloodthorn,whitebark,glassfall,leviathan,drowned,basalt,rustwind,bloom,choirstones,rookery,marrow,hollow
cargo run --release --locked -- --capture captures/foes --scene foe_bloodthorn,duel_bloodthorn,foe_glassfall,duel_glassfall
cargo run --release --locked -- --benchmark --size 1920x1080 --scale 70
```

Prefix any biome scene name with `foe_` for the atlas portrait or `duel_` for an encounter with the local enemy. The benchmark draws a repeatable scene without desktop presentation, AI simulation, frame limiting or framebuffer readback. For the frame rate during play, press **F3**.

To regenerate the optional 68-second preview, install FFmpeg with H.264 and AAC encoding support, then run the ignored test explicitly.

```sh
cargo test --release --locked gameplay_reel -- --ignored --nocapture
```

The result is `captures/reel/gameplay.mp4` at 1600×900 and 60 frames per second. The film uses staged game states, simulated controls, rendered frames and the game's stereo synthesizer. Set `DARKPOLE_DRAFT=1` for a 960×540 preview. Rendering needs a GPU backend. The player campaign stays untouched.

## Packaging from Linux x86-64

The release script stages the executable, controls, field guide and third-party notices, then computes SHA-256 checksums. It uses Bash, Python 3, GNU tar, gzip, zip, binutils and the Rust toolchain. Keep the packaged build separate from active save folders.

| Command | Output in `dist/` |
|---|---|
| `tools/package.sh linux` | Native Linux archive and extracted standalone game. Requires the build host's libc baseline. |
| `tools/package.sh portable` | Linux archive and extracted game using cargo-zigbuild and Zig, targeting glibc 2.31. The recipient supplies ALSA and graphics drivers. |
| `tools/package.sh windows` | Windows x64 ZIP using the Rust `x86_64-pc-windows-gnu` target and a MinGW-w64 toolchain including windres and strip. |
| `tools/package.sh source` | Source, fonts and notices, manifests, guides, tools and example images. No saves, generated build directory, binaries or MP4. |
| `tools/package.sh all` | Portable Linux, Windows and source archives. |

The two Linux modes use the same output filename. Run the desired one last. After a complete build, verify the packages from the project root.

```sh
(cd dist && sha256sum -c SHA256SUMS)
```

Linux testing included desktop play on a GeForce RTX 4060 Laptop GPU using Vulkan, offscreen rendering on Intel Iris Xe using Vulkan and offscreen software OpenGL through Mesa. Forcing the NVIDIA OpenGL backend on this machine failed at device creation. Default selection used Vulkan. The renderer tries other compatible devices if creation fails. A `WGPU_BACKEND` override limits which devices it can try.

Windows builds were cross-compiled and checked under Wine. Native Windows and physical audio equipment remain outside that test setup.
