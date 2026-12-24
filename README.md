# Darkpole — The Hollow King

**[Play Darkpole in your browser](https://wiltaylor.github.io/darkpole/)** · [Gameplay reel](docs/gameplay.mp4) · [Field guide](docs/FIELD_GUIDE.md)

> My brother stands watch at Briar's End. I buried him last spring.
>
> — Yrsa, captain of Last Hearth

![Last Hearth, the last free city of the living elves](docs/shots/fortress.jpg)

A single-player, open-world first-person shooter built in Rust. Santa has become a lich. His bells drag the dead out of the snow and send them back to work. The living elves have one city left.

[Quick start](docs/PLAY.txt) · [Build and testing](docs/DEVELOPMENT.md) · [Screenshots](docs/shots/)

## Play

### Browser

Open **[Darkpole on GitHub Pages](https://wiltaylor.github.io/darkpole/)** in a browser with hardware acceleration. Pick **Choose class** or start as a Soldier. Click **Begin campaign** and allow mouse capture. **Esc** pauses and releases the mouse. **F11** toggles fullscreen. Use **C** to crouch in the browser.

**Touchscreen** — Turn the device sideways. Move with the left stick and swipe on the right to look. Drag the bullet to fire and aim together. Tap **Use** to interact, **Sled** to ride, and **Pack** for equipment, skills and the journal. Touch controls are experimental. A physical keyboard and mouse give the most precise control.

The browser runs the Rust campaign as WebAssembly with WebGPU or WebGL 2. All three save slots and their backups live in this browser’s site data. Clearing that data removes them. Desktop saves are separate. If your browser has trouble with WebGPU, [use WebGL 2 directly](https://wiltaylor.github.io/darkpole/?renderer=webgl).

### Desktop

Install a recent stable Rust toolchain and [just](https://github.com/casey/just), then run the following in the repository root.

```sh
just run
```

You can also run `cargo run --release --locked`. For a smaller window and lighter GPU load, try `just run --windowed --size 1280x720 --scale 70`. The executable includes all game assets and plays offline with a keyboard, mouse and 3D graphics driver.

Linux builds need a C linker, pkg-config and ALSA development files. On Debian or Ubuntu, install `build-essential pkg-config libasound2-dev`. On Arch, install `base-devel` and `alsa-lib`. Play in an X11 or Wayland session with a working graphics driver.

### Host locally

Run `just web` and open [127.0.0.1:8000](http://127.0.0.1:8000/). The first build sets up the Rust WebAssembly target and matching binding generator. The [development guide](docs/DEVELOPMENT.md) covers prerequisites, publishing, tests, packaging for Linux and Windows, and regenerating the gameplay reel.

## First night

Press **Enter** to start. Walk over to Yrsa by the fire and press **E**. Open the supply chest across the street for 60 scrap. That brings you to 90, enough for **Courier mail** or an **Icicle machine pistol** at Ivar's stall. Take the snowmobile through the north gate towards Briar's End.

Hold **B** to tag the guards. Shoot the red horn box before its reinforcements arrive. Clear the garrison, then press **E** at the soul bell. If a sentry is missing, use the bell to reveal the last defenders.

### Choose a class

Press **Tab** before starting a fresh campaign, or **K → Tab** on foot at Last Hearth or a liberated town outside combat. Pick **1**, **2** or **3** and press **Enter**. Use **Y** for your power. On a touchscreen, tap the **Power** row at the top left or choose **Pack → Power**.

| Class | Specialty | Power |
|---|---|---|
| [Soldier](docs/shots/soldier.jpg) | Move faster while aiming any gun | **Rally** reloads from reserves, restores stamina, speeds up fire and cuts incoming damage. |
| [Marksman](docs/shots/marksman.jpg) | A scoped Vigil DMR and stronger headshots | **Dead calm** tags visible enemies. Aimed shots punch through shields and deal extra damage. |
| [Engineer](docs/shots/engineer.jpg) | More powerful grenades and rockets | **Sentry** plants a clockwork gun that covers a 48 m radius, even underground. |

Every **260 XP** raises your level. All your weapons hit harder and every suit gains health and protection. Class perks unlock at **5, 12, 25 and 40**. Look at your wrist guard to see how many you've earned. The insignia lights up while your power is active. Older saves start as Soldier with their existing XP, skills and equipment.

![The Engineer's sentry beside the bonfire at Last Hearth](docs/shots/sentry.jpg)

### Read the snow

All **13 biomes** stay snowbound. In Bloodthorn Weald, watch the red branches for the antlers of a charging Thorn hart. At Whalebone Strand, listen for a Keelhook winding its harpoon. In the Sulphur Gardens, the last cloud of spores comes when you kill the host.

| Bloodthorn Weald | Whalebone Strand | Sulphur Gardens |
|---|---|---|
| ![Crimson branches heavy with snow](docs/shots/bloodthorn.jpg) | ![A whale skeleton by the frozen coast](docs/shots/leviathan.jpg) | ![Glowing fungi on a snowfield](docs/shots/bloom.jpg) |

Press **M → N** to see the [biomes and their enemies](docs/FIELD_GUIDE.md#biomes-and-enemies). Pick one to see its local threat, how to counter it and what it pays. The first kill of each type earns **65 bonus XP** and a teal skull in your atlas. Press **Enter** to mark the town. Area levels stay fixed as you gain XP. You can ride into danger early or come back stronger.

![A Prism eye lines up its shot through the Marksman's scope](docs/shots/dead_calm.jpg)

### Ride a snowmobile

Last Hearth and all twelve towns have a drivable snowmobile. Look for the blue vehicle marker near the gate. You can even steal a ride from an occupied town. Open **M**, select the town and press **B** to mark its machine wherever you parked it.

Press **E** beside it, use **W/S** for forward and reverse, steer with the mouse or **A/D**, hold **Shift** to boost, brake with **C** and press **E** to get off. On touchscreens, tap **Use**, then drive with the stick and swipe to turn.

![A snowmobile waiting beside the gate in Briar's End](docs/shots/motor_pool.jpg)

### Town quests and dungeons

Once Briar's End is free, find the gold quill by the fire. Speak to **Siv** with **E** and choose **Accept quest**. Her mill ledger is in Sawtooth Vault. Walk down through the skull arch and follow the gold route on your floor plan. Take the ledger, follow the teal route back to the snow and bring it to Siv. Your ride waits outside. You can walk in and out without a loading screen.

![Siv asks for the ledger from the last shift at the mill](docs/shots/quest_offer.jpg)

Each liberated town has two quest givers and a five-part story. Across all **60 quests** you'll find **24 dungeons** and **24 outdoor sites**. Recover stolen goods, rescue captives, destroy bindings and hunt officers. The fifth quest sends you to liberate another town. Follow the stories in any order.

Press **J then Q** to track a story, or **M then V** to see all the locations. The [town guide](docs/FIELD_GUIDE.md#town-quests) lists the speakers, locations and rewards.

![Frozen galleries under the Pale Mere](docs/shots/ice_vault.jpg)

### Town shops

Look for the gold shop icon. **E** at the counter opens the shop. **Tab** switches between guns and armour. Use **W/S** or click a row to preview it, choose a gun slot with **1–4**, then press **E** to buy and equip. On touchscreens, tap **Use** at the counter, then tap the item and **Buy and equip**.

Ivar trades in Last Hearth from the start. Each of the twelve towns reopens its shop when you cut the bell. You can [compare all five suits](docs/FIELD_GUIDE.md#armour) and change owned gear in the field. **I → F** marks the nearest open counter.

![Black Bastion plate on display at Ivar's shop](docs/shots/armour.jpg)

### Call the Frostguard

On foot, press **L** and aim the laser at open ground 5–160 m away. A teal ring marks the stop and the arrows show the snowmobile's approach. **Left click** to confirm or press **L** again to cancel. On touchscreens, choose **Pack → Beacon**, swipe to aim and tap **Fire**.

Three elves ride in from Last Hearth, dismount and defend the marked position for **45 seconds**. They then ride out and start a **two-minute cooldown**. The team works alongside a rescued ranger. Silence the horn first if you want to avoid reinforcements.

![Three Frostguard riders approaching the laser mark at Briar's End](docs/shots/snowmobile.jpg)

### Quick controls

| Action | Default controls |
|---|---|
| Move, look, sprint, crouch | WASD, mouse, Shift, C (or Ctrl on desktop) |
| Shoot, aim, reload, switch | Left mouse, right mouse, R, 1–4 or wheel |
| Grenade, distraction, bait | G, Z or middle mouse, X |
| Class power, class perks and gear growth | Y, K then Tab |
| Biomes, local enemy guide and area levels | M then N |
| Aim or cancel beacon, call Frostguard | L, then left click |
| Interact, takedown, heal | E, E near an unaware enemy, Q |
| Drive or leave a town snowmobile | E near the vehicle, W/S to drive, A/D to steer, C to brake |
| Mount or leave sled, jump, glide | V, Space, Space again during a high fall |
| Climb a lookout, launch, dive | E at the ladder, E on the deck, Shift in flight |
| Atlas and fast travel | M, right click a haven, visited camp or surveyed lookout outside combat |
| Town quests, quest sites | J then Q to track a town, M then V to browse locations |
| Mark a shop | I then F for the closest shop, or M then G over a free town |
| Open shop, switch guns / armour, buy | E at counter, Tab, E |
| Change weapons, armour, gunsmith | I, then R for armour or Tab for the gunsmith |
| Skills, journal, legendary hunts | K, J, J then H |
| Help, save, fullscreen, pause | F1, F5, F11, Esc |

The game autosaves. Choose **Campaigns** on the title screen to switch between three slots. Each has an independent checkpoint and backup. The [field guide](docs/FIELD_GUIDE.md#saves-and-troubleshooting) covers locations, recovery, key rebinding and what survives a checkpoint.

## Take back the Pole

Ride, walk or glide across **6.4 × 6.4 km** of continuous country. The land and settlements have a fixed layout. No area transition interrupts a road trip. The atlas can guide you along the roads or mark a point of your choosing.

| Province | Towns | Warden |
|---|---|---|
| Thornwald | Briar's End, Wolfcross, Hallowpine | Garran the Huntsman |
| The Pale Mere | Glasswick, Saltwake, Widow's Rest | Mother Rime |
| Cinder March | Scoria, Blackflue, Ashen Row | Voss the Bellfounder |
| The White Spine | Choirfell, Rook Pass, Dirge Vale | The Starved Bishop |

Choose any order or move between provinces. Three freed towns expose a warden. Each warden yields a weapon and breaks one seal on Santa's heart. After the fourth, ride to the Crown of Midnight. You can keep exploring after the ending or carry your class, level, weapons, armour and skills into New Game +.

![Flying towards Mother Rime's ice rose at Shard Basilica](docs/shots/basilica.jpg)

Look for the eye icons on the zoomed atlas. Press **E** by the ladder to survey a valley. From the glowing circle at the top, face your destination and press **E** again. The updraft opens the glider and lifts you above the trees. Turn with the mouse and hold **Shift** to dive. Enemy sight and hearing account for altitude.

![Undead elves outside an occupied soul bell](docs/shots/legion.jpg)

- **Build a loadout.** Collect 14 weapons, carry four at once and fit interchangeable kits at the gunsmith. Spend earnings on upgrades and learn 15 skills across three branches.
- **Plan an ambush.** Tag patrols, cut alarm wires and use stones, silent weapons or knife takedowns. Lure wolves into a fight with meat. Free a ranger to get covering fire.
- **Leave the road.** The wilderness holds 119 camps, 120 outposts, 35 lookouts and 42 relics. Rescue 12 scouts, intercept four tithe sleds, collect the town letters and complete six contracts.
- **Hunt and cook.** Follow tracks, harvest hides and meat, gather redwort and use five recipes at the fire. Each of the four legendary hunts adds a trophy to Last Hearth and a lasting benefit to that campaign.

![The Old Hunt journal showing Kilnjaw, the wolf of Cinder March](docs/shots/kilnjaw.jpg)

## Presentation and credits

Rust builds the low-poly models, landscape, sky, snow and game interface. The live title scene, gunsmith, hunting journal and game use the same renderer. The stereo mixer combines the adaptive score and procedural effects with [16 embedded sound cues](assets/signals/) for regional attacks and class powers, generated with Sound and edited to match the animations.

The fonts are [Cinzel](https://fonts.google.com/specimen/Cinzel) and Fira Sans Condensed. Both are distributed under the SIL Open Font License. See the [Cinzel notice](assets/fonts/Cinzel-OFL.txt) and [Fira notice](assets/fonts/FiraSans-OFL.txt). The binary packages include a `notices` folder for third-party code and typefaces.
