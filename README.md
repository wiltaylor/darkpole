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

Open **[Darkpole on GitHub Pages](https://wiltaylor.github.io/darkpole/)** in a browser with hardware acceleration. Choose **New campaign**, pick a class and confirm your choice. Allow mouse capture to look around. **Esc** pauses and releases the mouse. **F11** toggles fullscreen. Use **C** to crouch in the browser.

**Touchscreen** — Turn the device sideways. Move with the left stick and swipe on the right to look. Drag the bullet to fire and aim together. Tap **Use** to interact or hire a snowmobile. When riding, tap **Park** to get off. Open **Pack** for equipment, skills and the journal. Touch controls are experimental. A physical keyboard and mouse give the most precise control.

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

**The Last Convoy** begins on the back of a truck headed for Last Hearth. Look around as the fortress comes into view. When the truck is hit, you jump clear. Fight off four undead elves with your class pistol. One of the musketeers drops a **Vigil**. Look for the gold gun marker, approach it and press **E** or tap **Use**. Switch to slot **2** or tap the opposing arrows. Walk with Halvor and Birke through the south gate.

![Birke and Halvor in the truck on the road to Last Hearth](docs/shots/truck.jpg)

Press **E** or tap **Use** to help the living elves get through the night. **J → B** puts your current order back on the compass.

1. **Field Dressings** — Report to Captain Yrsa. Open the green chest beside Ivar’s stall and bring the dressings to Birke.
2. **Hot Rations** — Speak to Edda and cook Hunters’ broth at her fire. She supplies the ingredients.
3. **First Watch** — Find Halvor in the courtyard. Light the two watch fires on the road to the north gate.
4. **[Cold Start](#ride-a-snowmobile)** — Recover a brass starter for Rune. This last job unlocks the motor pools and puts **Briar’s End** on your compass.

![The last watch fire on Last Hearth’s north street](docs/shots/watch_lit.jpg)

The convoy and each of the three short jobs pay **25 XP and 10 scrap**. The chest holds another 60 scrap. Stop by Ivar’s shop to buy Courier mail or an Icicle machine pistol, then ride or walk northwest to Briar’s End. [See the full route](docs/FIELD_GUIDE.md#the-last-convoy).

**Returning players** can start a new campaign in an empty slot to play the intro. Earlier saves keep their position, loadout, ranks and kits. Owned guns start at the saved hunter’s level, up to 150. New Game + starts inside Last Hearth.

Hold **B** to tag the guards. Shoot the red horn box before its reinforcements arrive. Clear the garrison, then press **E** at the soul bell. If a sentry is missing, use the bell to reveal the last defenders.

### Choose a class

Pick **1**, **2** or **3** to inspect a class, then press **Enter** to begin. **Your class is permanent**, including in New Game +. Start a different character in another slot under **Campaigns**. During play, **K → Tab** shows your perks and gear growth. Use **Y** for your power. On a touchscreen, tap the **Power** row at the top left or choose **Pack → Power**.

![The three classes on the campaign selection screen](docs/shots/class_picker.jpg)

| Class | Starting pistol | Specialty | Power |
|---|---|---|---|
| [Soldier](docs/shots/soldier.jpg) | Mercy · rapid fire | Move faster while aiming any gun | **Rally** reloads from reserves, restores stamina, speeds up fire and cuts incoming damage. |
| [Marksman](docs/shots/marksman.jpg) | Vesper · 2.4× optic | Stronger headshots and a scoped DMR conversion for the Vigil | **Dead calm** tags visible enemies. Aimed shots punch through shields and deal extra damage. |
| [Engineer](docs/shots/engineer.jpg) | Rivet · quick reload | More powerful grenades and rockets | **Sentry** plants a clockwork gun that covers a 48 m radius, even underground. |

Every **260 XP** raises your level. Training gives a small damage bonus and every suit gains health and protection. **Guns keep their own level.** Loot or buy higher-level copies for bigger improvements. Class perks unlock at **5, 12, 25 and 40**. Look at your wrist guard to see how many you've earned. The insignia lights up while your power is active. Existing characters keep their saved class. Saves that predate classes use Soldier.

![The Engineer's sentry beside the bonfire at Last Hearth](docs/shots/sentry.jpg)

### Read the snow

All **13 biomes** stay snowbound. In Bloodthorn Weald, watch the red branches for the antlers of a charging Thorn hart. At Whalebone Strand, listen for a Keelhook winding its harpoon. In the Sulphur Gardens, the last cloud of spores comes when you kill the host.

| Bloodthorn Weald | Whalebone Strand | Sulphur Gardens |
|---|---|---|
| ![Crimson branches heavy with snow](docs/shots/bloodthorn.jpg) | ![A whale skeleton by the frozen coast](docs/shots/leviathan.jpg) | ![Glowing fungi on a snowfield](docs/shots/bloom.jpg) |

Press **M → N** to see the [biomes and their enemies](docs/FIELD_GUIDE.md#biomes-and-enemies). Pick one to see its local threat, how to counter it and what it pays. The first kill of each type earns **65 bonus XP** and a teal skull in your atlas. Press **Enter** to mark the town. Area levels stay fixed as you gain XP. You can ride into danger early or come back stronger.

![A Prism eye lines up its shot through the Marksman's scope](docs/shots/dead_calm.jpg)

### Ride a snowmobile

After **First Watch**, talk to Rune near the forge in Last Hearth to accept **Cold Start**. Go through the north gate, salvage the brass starter by the wreck on the left, then bring it back. Rune pays **25 scrap and 65 XP** and opens the motor pools in Last Hearth and every town you liberate.

Press **E** beside a town machine. Preview the models with **1–4** and confirm the price with **Enter**. Every new machine costs scrap. You can park and remount the same one for free.

| Snowmobile | Level | Scrap | Boost speed | Hull | Guns |
|---|---:|---:|---:|---:|---|
| Rook | 1 | 25 | 120 km/h | 100 | None |
| Winter Wolf | 3 | 55 | 152 km/h | 165 | None |
| Harrier | 6 | 105 | 184 km/h | 235 | Machine gun |
| Reaver | 10 | 170 | 216 km/h | 330 | Twin guns |

![Reaver in the Last Hearth motor pool](docs/shots/hire_reaver.jpg)

Drive with **W/S**, steer with the mouse or **A/D**, hold **Shift** to boost and press **C** to brake. Hold **Fire** to shoot from the two armed models. Watch the heat gauge and fire in bursts. Press **E** to park. On touchscreens, tap **Use** to ride, drive with the stick, swipe to turn and tap **Park** to get off.

Open **M**, select the home town and press **B** to find your machine. While you're riding, the same shortcut marks the original bay. Stop there and press **R** or tap **Pool** to trade up. A replacement costs full price. See the [field guide](docs/FIELD_GUIDE.md#driving-a-snowmobile) for hull damage, parking and returns.

### Town quests and dungeons

Once Briar's End is free, find the gold quill by the fire. Speak to **Siv** with **E** and choose **Accept quest**. Her mill ledger is in Sawtooth Vault. Walk down through the skull arch and follow the gold route on your floor plan. Take the ledger, follow the teal route back to the snow and bring it to Siv. Your ride waits outside. You can walk in and out without a loading screen.

![Siv asks for the ledger from the last shift at the mill](docs/shots/quest_offer.jpg)

Each liberated town has two quest givers and a five-part story. Across all **60 quests** you'll find **24 dungeons** and **24 outdoor sites**. Recover stolen goods, rescue captives, destroy bindings and hunt officers. The fifth quest sends you to liberate another town. Follow the stories in any order.

Press **J then Q** to track a story, or **M then V** to see all the locations. The [town guide](docs/FIELD_GUIDE.md#town-quests) lists the speakers, locations and rewards.

![Frozen galleries under the Pale Mere](docs/shots/ice_vault.jpg)

### Guns and enemy loot

Start with one suppressed pistol and three empty slots. Every class has unlimited spare pistol rounds. **Hold Fire** to keep shooting and **R** to reload. Look for gold weapons after a fight. A new model fills an empty slot or goes into the arsenal if all four are full. Press **I** to manage the loadout.

![The first dropped Vigil on the road to Last Hearth](docs/shots/gun_drop.jpg)

Each higher-level gun hits harder and handles better. A stronger copy replaces your existing one and keeps its workshop ranks and fittings. Pick up duplicates for ammo and scrap. The weapon level above your ammo turns red when your gun falls six levels behind. The late districts punish outdated gear. [Compare weapons and unlock levels](docs/FIELD_GUIDE.md#guns-and-skills).

### Town shops

Look for the gold shop icon. **E** at the counter opens the shop. **Tab** switches between guns and armour. Use **W/S** or click a row to preview it, choose a gun slot with **1–4**, then press **E** to buy and equip. On touchscreens, tap **Use** at the counter, then tap the item and **Buy and equip**.

The shop lists ten models. More unlock as you earn XP. **Upgrade** shows the cost of replacing an owned gun and the damage gain. Your current slot is preserved unless you choose another one.

![Comparing a level 23 Black Glass to an older rifle at Ivar’s counter](docs/shots/rearm.jpg)

Ivar trades in Last Hearth as soon as you reach the city. Each of the twelve towns reopens its shop when you cut the bell. You can [compare all five suits](docs/FIELD_GUIDE.md#armour) and change owned gear in the field. **I → F** marks the nearest open counter.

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
| Track first orders or motor pool, hire or park, replace at home bay | J then B, E, R while stopped |
| Drive, steer, boost, brake, fire mounted guns | W/S, mouse or A/D, Shift, C, left click |
| Jump, glide | Space, Space again during a high fall |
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
