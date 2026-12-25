//! Checkpoints are replaced only after a complete file has reached disk.
//! A previous good campaign can be recovered if the newest file is corrupt.
use crate::{game::Run, world::World};
#[cfg(not(target_arch = "wasm32"))]
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env,
    fs::{self, File},
    io::Write,
};
use std::{
    io,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Settings {
    pub bindings: crate::controls::Bindings,
    pub sensitivity: f32,
    pub fov: f32,
    pub shake: f32,
    pub brightness: f32,
    pub volume: f32,
    pub music: f32,
    pub difficulty: usize,
    pub fullscreen: bool,
    pub invert: bool,
    pub detail: usize,
    pub render_scale: u32,
    pub show_fps: bool,
    pub hints: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            bindings: Default::default(),
            sensitivity: 1.,
            fov: 66.,
            shake: 0.75,
            brightness: 1.,
            volume: 0.63,
            music: 0.58,
            difficulty: 1,
            fullscreen: false,
            invert: false,
            detail: if cfg!(target_arch = "wasm32") { 1 } else { 2 },
            render_scale: if cfg!(target_arch = "wasm32") { 80 } else { 100 },
            show_fps: false,
            hints: true,
        }
    }
}
impl Settings {
    fn sanitize(&mut self) {
        self.bindings.sanitize();
        self.sensitivity = self.sensitivity.clamp(0.1, 4.);
        self.fov = self.fov.clamp(50., 95.);
        self.shake = self.shake.clamp(0., 1.);
        self.brightness = self.brightness.clamp(0.52, 1.85);
        self.volume = self.volume.clamp(0., 1.);
        self.music = self.music.clamp(0., 1.);
        self.difficulty = self.difficulty.min(2);
        self.detail = self.detail.min(2);
        self.render_scale = self.render_scale.clamp(50, 100);
    }
    pub fn damage_factor(&self) -> f32 {
        [0.54, 1., 1.61][self.difficulty]
    }
    pub fn quality(&self) -> f32 {
        [0.48, 0.72, 1.][self.detail]
    }
}

fn campaign(data: &[u8], w: &World) -> Option<Run> {
    let mut run: Run = serde_json::from_slice(data).ok()?;
    if run.version == 1 {
        // Saves before weapon levels always had all four issued weapons
        // and pre-filled magazines even for guns the player did not own.
        if run.ranks[..4].contains(&0) || run.slots.contains(&None) {
            return None;
        }
        run.version = 2;
        for i in 0..run.ranks.len() {
            if run.ranks[i] > 0 {
                run.gun_levels[i] = run.stock_level();
                // The DMR used to share the automatic rifle's magazine.
                if run.mag[i] > crate::game::WEAPONS[i].mag || run.spare[i] > run.capacity(i) {
                    return None;
                }
                let extra = run.mag[i].saturating_sub(run.issued(i).mag);
                run.mag[i] -= extra;
                run.spare[i] = (run.spare[i] + extra).min(run.capacity(i));
            } else {
                run.mag[i] = 0;
                run.spare[i] = 0;
            }
        }
    }
    run.valid(w).then_some(run)
}

/// Rotate only a validated campaign. Pausing and then closing the tab or
/// window can write the same checkpoint twice. In that case keep an older
/// good backup, but still repair a missing or unreadable one.
fn should_back_up(path: &Path, previous: &[u8], next: &[u8], world: &World) -> bool {
    let valid = |data: &[u8]| campaign(data, world).is_some();
    valid(previous) && (previous != next || !read(path.with_extension("bak")).is_ok_and(|bytes| valid(&bytes)))
}
#[cfg(not(target_arch = "wasm32"))]
use fs::read;
#[cfg(not(target_arch = "wasm32"))]
pub fn location() -> PathBuf {
    if let Some(dir) = env::var_os("DARKPOLE_SAVE_DIR") {
        return PathBuf::from(dir);
    }
    ProjectDirs::from("", "Darkpole", "Darkpole")
        .map_or_else(|| PathBuf::from("save"), |p| p.data_local_dir().to_owned())
}
#[cfg(not(target_arch = "wasm32"))]
fn replace(dir: &Path, name: &str, data: &impl Serialize, world: Option<&World>) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let target = dir.join(name);
    let temp = target.with_extension("tmp");
    let value = serde_json::to_vec_pretty(data)?;
    let mut file = File::create(&temp)?;
    file.write_all(&value)?;
    file.sync_all()?;
    drop(file);
    if let Some(w) = world
        && let Ok(bytes) = read(&target)
        && should_back_up(&target, &bytes, &value, w)
    {
        let temp_backup = target.with_extension("bak.tmp");
        let mut backup = File::create(&temp_backup)?;
        backup.write_all(&bytes)?;
        backup.sync_all()?;
        drop(backup);
        fs::rename(temp_backup, target.with_extension("bak"))?;
    }
    fs::rename(temp, target)
}
#[cfg(target_arch = "wasm32")]
pub use browser::temporary;
#[cfg(target_arch = "wasm32")]
use browser::{read, replace};
#[cfg(target_arch = "wasm32")]
pub fn location() -> PathBuf {
    // Other games served from the same GitHub Pages account share the origin.
    PathBuf::from("darkpole")
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;

    thread_local! {
        // Stick to one store for this session. Enabling site data partway
        // through a temporary run must never overwrite a real checkpoint.
        static STORE: Option<web_sys::Storage> = web_sys::window()
            .and_then(|window| window.local_storage().ok().flatten())
            .filter(|s| s.length().is_ok());
    }

    pub fn temporary() -> bool {
        STORE.with(Option::is_none)
    }

    pub(super) fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
        STORE
            .with(Clone::clone)
            .ok_or(io::ErrorKind::NotFound)?
            .get_item(&path.as_ref().to_string_lossy())
            .map_err(|_| io::Error::other("Cannot access browser saves"))?
            .map(String::into_bytes)
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    pub(super) fn replace(
        dir: &Path,
        name: &str,
        data: &impl Serialize,
        world: Option<&World>,
    ) -> io::Result<()> {
        // Campaigns already retains the latest valid Run for each slot.
        let Some(storage) = STORE.with(Clone::clone) else { return Ok(()) };
        let value = serde_json::to_string(data)?;
        let target = dir.join(name);
        let put = |key: &Path, value: &str| {
            storage
                .set_item(&key.to_string_lossy(), value)
                .map_err(|_| io::Error::other("Browser storage is full or disabled"))
        };
        if let Some(w) = world
            && let Ok(Some(previous)) = storage.get_item(&target.to_string_lossy())
            && should_back_up(&target, previous.as_bytes(), value.as_bytes(), w)
        {
            put(&target.with_extension("bak"), &previous)?;
        }
        put(&target, &value)
    }
}

pub fn write_run(dir: &Path, run: &Run, world: &World) -> io::Result<()> {
    if !run.valid(world) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Incomplete campaign state"));
    }
    replace(dir, "campaign.json", run, Some(world))
}
pub fn write_settings(dir: &Path, settings: &Settings) -> io::Result<()> {
    replace(dir, "options.json", settings, None)
}
pub fn read_settings(dir: &Path) -> Settings {
    let mut settings: Settings =
        read(dir.join("options.json")).ok().and_then(|v| serde_json::from_slice(&v).ok()).unwrap_or_default();
    settings.sanitize();
    settings
}
pub const SLOT_COUNT: usize = 3;

#[derive(Default)]
pub struct Slot {
    pub run: Option<Run>,
    /// Primary file unreadable, or missing with an existing backup. Don't
    /// present an unreadable save as an empty slot that is safe to overwrite.
    pub damaged: bool,
}
impl Slot {
    pub fn empty(&self) -> bool {
        self.run.is_none() && !self.damaged
    }
}
pub fn read_slot(dir: &Path, w: &World) -> Slot {
    let mut slot = Slot::default();
    for name in ["campaign.json", "campaign.bak"] {
        let path = dir.join(name);
        match read(&path) {
            Ok(data) => {
                if let Some(run) = campaign(&data, w) {
                    slot.damaged |= name == "campaign.bak";
                    slot.run = Some(run);
                    break;
                }
                slot.damaged = true;
                eprintln!("Cannot read a valid campaign from {}", path.display());
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => {
                slot.damaged = true;
                eprintln!("Cannot read {}. {e}", path.display());
            }
        }
    }
    slot
}
/// The first slot is the original save location, so existing checkpoints
/// are usable immediately. Other slots have their own backup and temp files.
fn folder(root: &Path, id: usize) -> PathBuf {
    if id == 0 { root.to_owned() } else { root.join(format!("slot-{}", id + 1)) }
}
#[derive(Default)]
pub struct Campaigns {
    pub slots: [Slot; SLOT_COUNT],
    pub active: usize,
    remembered: Option<usize>,
}
impl Campaigns {
    pub fn read(dir: &Path, w: &World) -> Self {
        let slots: [Slot; SLOT_COUNT] = std::array::from_fn(|i| read_slot(&folder(dir, i), w));
        let remembered = read(dir.join("last-slot.json"))
            .ok()
            .and_then(|v| serde_json::from_slice::<usize>(&v).ok())
            .and_then(|n| n.checked_sub(1))
            .filter(|&i| i < SLOT_COUNT);
        let active = remembered
            .filter(|&i| slots[i].run.is_some())
            .or_else(|| slots.iter().position(|s| s.run.is_some()))
            .or_else(|| slots.iter().position(Slot::empty))
            .unwrap_or(0);
        Self { slots, active, remembered }
    }
    pub fn current(&self) -> Option<&Run> {
        self.slots[self.active].run.as_ref()
    }
    pub fn save(&mut self, root: &Path, run: &Run, w: &World) -> io::Result<()> {
        let path = folder(root, self.active);
        write_run(&path, run, w)?;
        self.slots[self.active] = Slot { run: Some(run.clone()), damaged: false };
        if self.remembered != Some(self.active) {
            replace(root, "last-slot.json", &(self.active + 1), None)?;
            self.remembered = Some(self.active);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pre_loot_campaigns_keep_gear_fittings_slots_and_spent_ammo() {
        use crate::game::*;
        let w = crate::world::test_world();
        for class in CLASSES {
            let mut old = Run::outfitted(w, class);
            old.xp = 23 * XP_PER_LEVEL;
            old.scrap = 750;
            old.hides = 5;
            old.acquire(8, 1);
            assert!(old.equip(8, 2) && old.upgrade(8));
            old.fit(8, Kit::Brace).unwrap();
            old.mag[0] = 27;
            old.spare[0] = 72;
            old.mag[8] = 41;
            old.spare[8] = 159;
            old.mag[9] = 1;
            old.spare[9] = 15;
            old.version = 1;
            let mut value = serde_json::to_value(&old).unwrap();
            for key in ["gun_levels", "drops"] {
                value.as_object_mut().unwrap().remove(key);
            }
            let loaded = campaign(&serde_json::to_vec(&value).unwrap(), w).unwrap();
            assert_eq!(loaded.version, 2);
            assert_eq!(loaded.ranks, old.ranks);
            assert_eq!(loaded.slots, old.slots);
            assert_eq!(loaded.weapon(), 8);
            assert_eq!(loaded.gun().kit, Kit::Brace);
            assert_eq!(loaded.gun_levels, old.ranks.map(|r| if r > 0 { 24 } else { 0 }));
            assert_eq!((loaded.mag[8], loaded.spare[8]), (41, 159));
            assert_eq!(loaded.mag[0] + loaded.spare[0], 99);
            assert_eq!(loaded.mag[0], if class == Class::Marksman { 12 } else { 27 });
            assert_eq!((loaded.mag[9], loaded.spare[9]), (0, 0));
            assert!(loaded.valid(w));
        }
    }

    #[test]
    fn separate_slots_remember_the_last_played_and_recover_independently() {
        let w = crate::world::test_world();
        let root = env::temp_dir().join(format!(
            "darkpole-slots-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        let mut run = Run::fresh(w);
        run.scrap = 905;
        // An installation with just the original campaign and no slot metadata.
        write_run(&root, &run, w).unwrap();
        let mut campaigns = Campaigns::read(&root, w);
        assert_eq!(campaigns.current().unwrap().scrap, 905);
        assert!(campaigns.slots[1].empty());
        for i in [2, 1] {
            campaigns.active = i;
            run.scrap = 100 + i as u32;
            campaigns.save(&root, &run, w).unwrap();
            run.scrap += 50;
            campaigns.save(&root, &run, w).unwrap();
            // Pause followed by a window close or pagehide saves the exact
            // same state twice. The previous distinct checkpoint must survive.
            campaigns.save(&root, &run, w).unwrap();
        }
        let mut restored = Campaigns::read(&root, w);
        assert_eq!(restored.active, 1);
        assert_eq!(restored.current().unwrap().scrap, 151);
        assert_eq!(restored.slots[2].run.as_ref().unwrap().scrap, 152);
        let second = folder(&root, 1);
        fs::write(second.join("campaign.json"), b"{").unwrap();
        restored = Campaigns::read(&root, w);
        assert_eq!(restored.current().unwrap().scrap, 101);
        assert!(restored.slots[1].damaged);
        assert!(!restored.slots[0].damaged);
        fs::write(second.join("campaign.bak"), b"{").unwrap();
        restored = Campaigns::read(&root, w);
        assert_eq!(restored.active, 0);
        assert!(restored.slots[1].damaged);
        assert!(!restored.slots[1].empty());
        assert_eq!(restored.current().unwrap().scrap, 905);
        fs::write(root.join("last-slot.json"), b"987654").unwrap();
        restored = Campaigns::read(&root, w);
        assert_eq!(restored.active, 0);
        restored.active = 2;
        restored.save(&root, &run, w).unwrap();
        assert_eq!(Campaigns::read(&root, w).active, 2);
        fs::remove_dir_all(root).unwrap();
    }
}
