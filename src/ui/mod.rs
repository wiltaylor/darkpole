mod atlas;
mod biomes;
mod campaigns;
mod classes;
mod draw;
mod forge;
mod hud;
mod hunts;
mod keymap;
mod letters;
mod menus;
mod motor_pool;
mod opening;
mod quests;
mod symbols;
mod trade;
use crate::{game::*, math::*, render::Camera, save::Settings, world::*};
pub use draw::Canvas;
use draw::*;
use glam::{Vec2, vec2 as v};
use std::collections::HashSet;
use symbols::{Glyph, site_icon};
use winit::keyboard::KeyCode as Key;

fn danger_tint(run: &Run, level: u32) -> Color {
    match level.saturating_sub(run.level()) {
        0..=2 => TEAL,
        n if n < DANGEROUS_GAP => GOLD,
        _ => RED,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Title,
    Campaigns,
    Confirm,
    Play,
    Pause,
    Map,
    Biomes,
    Arsenal,
    Trade(usize),
    Outfit,
    Bench,
    Skills,
    Classes,
    Progression,
    Journal,
    Quests,
    Conversation(usize),
    Machinist,
    Hire(usize),
    Hunts,
    Help,
    Cook,
    Settings,
    Dead,
    Won,
}
use Page::*;
#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    ResumeCampaign,
    Restart(bool),
    Inspect,
    StockTab(bool),
    Checkout,
    FindShop(Option<usize>),
    FindSnowmobile(usize),
    Fit,
    NextGun(i32),
    Keymap,
    Choice(usize),
    Page(Page),
    Back,
    Slot(usize),
    Upgrade,
    Option(usize, i32),
    Travel,
    Mark,
    Reset,
    Clear,
    Archive,
    LetterPin,
    MarkHunt,
    MarkBiome,
    ConfirmQuest,
    HireMachine,
    ClassList,
    PreviewClass(usize),
    ChooseClass,
    QuestSites,
}
struct Button {
    pos: Vec2,
    size: Vec2,
    action: Action,
}
impl Button {
    fn contains(&self, p: Vec2) -> bool {
        (p - self.pos).min_element() >= 0. && (self.pos + self.size - p).min_element() >= 0.
    }
}
#[derive(Default)]
pub struct Pointer {
    pub pos: Vec2,
    pub moved: bool,
    pub click: bool,
    pub right: bool,
    pub middle: bool,
    pub held: bool,
    pub scroll: i32,
}
#[derive(Default)]
pub struct Commands {
    pub keys: HashSet<Key>,
    pub pointer: Pointer,
}
impl Commands {
    pub fn key(&self, k: Key) -> bool {
        self.keys.contains(&k)
    }
}
pub struct Ui {
    pub page: Page,
    pub touch: bool,
    forge: forge::Workbench,
    shop: trade::Display,
    pub selected: usize,
    pub campaigns: crate::save::Campaigns,
    restart: campaigns::Restart,
    pub in_game: bool,
    pub quit: bool,
    pub settings_due: bool,
    pub save_requested: bool,
    keys_open: bool,
    listening: Option<usize>,
    archive: bool,
    trail: Trail,
    pub map: atlas::Atlas,
    pub equipped: usize,
    pub time: f32,
    pub fps: u32,
    pub saved_timer: f32,
    pub error: Option<String>,
    hot: Vec<Button>,
    hovered: Option<Action>,
    previous: Page,
    guide_tab: usize,
    quest_parent: Page,
    feedback: Option<(String, f32)>,
}
impl Ui {
    pub fn new(campaigns: crate::save::Campaigns) -> Self {
        Self {
            page: Title,
            touch: false,
            forge: Default::default(),
            shop: Default::default(),
            selected: 0,
            campaigns,
            restart: Default::default(),
            in_game: false,
            quit: false,
            settings_due: false,
            save_requested: false,
            keys_open: false,
            listening: None,
            archive: false,
            trail: Trail::default(),
            map: atlas::Atlas::default(),
            equipped: 0,
            time: 0.,
            fps: 0,
            saved_timer: 0.,
            error: None,
            hot: vec![],
            hovered: None,
            previous: Title,
            guide_tab: 0,
            quest_parent: Journal,
            feedback: None,
        }
    }
    pub fn title_scene(&self) -> bool {
        !self.in_game
    }
    pub fn open(&mut self, page: Page, g: &mut Game) {
        if page == Quests && matches!(self.page, Map | Journal) {
            self.quest_parent = self.page;
        }
        if self.page == Settings {
            self.settings_due = true;
        }
        if page == Classes {
            if self.in_game || !matches!(self.page, Title | Campaigns) {
                return;
            }
            let destination = if self.page == Campaigns { self.selected } else { self.campaigns.active };
            self.restart = campaigns::Restart { destination, ..Default::default() };
        }
        if matches!(page, Help | Settings | Classes) {
            self.previous = self.page;
        }
        self.keys_open = false;
        self.listening = None;
        self.archive = false;
        self.page = page;
        self.selected = match page {
            Campaigns => self.campaigns.active,
            Quests => g
                .run
                .tracking()
                .or_else(|| g.site.and_then(town_number))
                .or_else(|| (0..TOWNS).find(|&n| g.run.quests[n].accepted))
                .unwrap_or_else(|| {
                    town_number(closest(g.run.pos.flat(), |site| {
                        town_number(site).is_some_and(|n| g.run.free[site] && g.run.quests[n].stage < CHAPTER)
                    }))
                    .unwrap_or(0)
                }),
            Hunts => match g.run.waypoint {
                Some(Waypoint::Hunt(r, _)) => r,
                _ => (0..4).find(|&r| !g.run.trophy(r)).unwrap_or(0),
            },
            Cook if g.run.crew_meal(BROTH) => BROTH,
            Arsenal => g.run.weapon(),
            Outfit => g.run.armour.worn as usize,
            Trade(_) => trade::initial_row(&g.run, false),
            Hire(_) => g.run.machine().and_then(|bike| TIERS.iter().position(|&t| t == bike.tier)).unwrap_or(0),
            Help => self.guide_tab,
            Skills => (0..SKILL_COUNT).find(|&i| g.run.can_learn(i)).unwrap_or(0),
            Biomes => g.biome as usize,
            _ => 0,
        };
        self.feedback = None;
        self.hovered = None;
        self.hot.clear();
        if matches!(page, Trade(_) | Outfit) {
            self.shop = trade::Display { suits: page == Outfit, ..Default::default() };
        }
        if matches!(page, Arsenal | Trade(_)) {
            self.equipped = g.run.selected;
        }
        if page == Map {
            self.map.enter(g);
        }
        if page == Play {
            self.in_game = true;
        }
        if page == Title {
            self.in_game = false;
        }
        if page == Pause {
            self.save_requested = true;
        }
        g.cue(Sound::Page);
    }
    pub fn signal(&mut self, g: &mut Game) {
        match g.signal {
            Signal::Cook => self.open(Cook, g),
            Signal::Shop(i) => self.open(Trade(i), g),
            Signal::Quest(n) => self.open(Conversation(n), g),
            Signal::Machinist => self.open(Machinist, g),
            Signal::Hire(id) => self.open(Hire(id), g),
            Signal::Death => self.open(Dead, g),
            Signal::Victory => self.open(Won, g),
            Signal::None => return,
        }
        g.signal = Signal::None;
    }
    fn back(&mut self, g: &mut Game) {
        if self.keys_open {
            self.show_keys(g);
            return;
        }
        if self.page == Bench {
            self.leave_bench(g);
            return;
        }
        let target = match self.page {
            Play => Pause,
            Title | Won | Dead => return,
            Confirm => {
                self.open(Campaigns, g);
                self.selected = self.restart.destination;
                return;
            }
            Campaigns => Title,
            Classes => {
                self.open(self.previous, g);
                if self.page == Campaigns {
                    self.selected = self.restart.destination;
                }
                return;
            }
            Progression => Skills,
            Biomes => Map,
            Hunts => Journal,
            Quests => self.quest_parent,
            Outfit => Arsenal,
            Help | Settings => self.previous,
            _ => Play,
        };
        self.open(target, g);
    }
    fn button(&mut self, p: Vec2, size: Vec2, a: Action) {
        self.hot.push(Button { pos: p, size, action: a });
    }
    fn hint(&mut self, text: impl Into<String>) {
        self.feedback = Some((text.into(), 2.86));
    }
    fn option(&mut self, i: usize, dx: i32, settings: &mut Settings) {
        let d = dx as f32;
        match i {
            0 => settings.difficulty = (settings.difficulty as i32 + dx).rem_euclid(3) as usize,
            1 => settings.sensitivity = (settings.sensitivity + d * 0.1).clamp(0.1, 4.),
            2 => settings.invert = !settings.invert,
            3 => settings.fov = (settings.fov + d * 2.).clamp(50., 94.),
            4 => settings.shake = (settings.shake + d * 0.1).clamp(0., 1.),
            5 => settings.volume = (settings.volume + d * 0.05).clamp(0., 1.),
            6 => settings.music = (settings.music + d * 0.05).clamp(0., 1.),
            7 => settings.brightness = (settings.brightness + d * 0.08).clamp(0.52, 1.85),
            8 => settings.detail = (settings.detail as i32 + dx).rem_euclid(3) as usize,
            9 => settings.fullscreen = !settings.fullscreen,
            10 => settings.hints = !settings.hints,
            11 => settings.show_fps = !settings.show_fps,
            12 => settings.render_scale = (settings.render_scale as i32 + dx * 10).clamp(50, 100) as u32,
            _ => (),
        }
        self.settings_due = true;
    }
    fn count(&self) -> usize {
        match self.page {
            Title => {
                if self.campaigns.current().is_some() {
                    5
                } else {
                    4
                }
            }
            Pause => 7,
            Campaigns => crate::save::SLOT_COUNT,
            Confirm | Dead | Won => 2,
            Journal if self.archive => TOWNS,
            Quests => TOWNS,
            Hunts => LEGENDS.len(),
            Hire(_) => TIERS.len(),
            Skills => SKILL_COUNT,
            Biomes => BIOMES.len(),
            Bench => OPTIONS,
            Arsenal => WEAPON_COUNT,
            Trade(_) | Outfit => {
                if self.shop.suits {
                    SUITS.len()
                } else {
                    SHOP_GUNS.len()
                }
            }
            Settings if self.keys_open => keymap::KEY_ROWS,
            Settings => 13,
            Cook => RECIPES.len(),
            Help => menus::GUIDE_PAGES.len(),
            _ => 1,
        }
    }
    pub fn input(&mut self, w: &World, g: &mut Game, settings: &mut Settings, input: &Commands, dt: f32) {
        self.time += dt;
        self.saved_timer = (self.saved_timer - dt).max(0.);
        if let Some((_, t)) = &mut self.feedback {
            *t -= dt;
            if *t <= 0. {
                self.feedback = None;
            }
        }
        if let Some(i) = self.listening {
            self.capture_key(i, g, settings, input);
            return;
        }
        let key = |k| input.key(k);
        if key(Key::F11) {
            settings.fullscreen = !settings.fullscreen;
            self.settings_due = true;
        }
        if key(Key::F3) {
            settings.show_fps = !settings.show_fps;
            self.settings_due = true;
        }
        if key(Key::Escape) || key(Key::F1) && self.page == Help {
            self.back(g);
            return;
        }
        let p = &input.pointer;
        if matches!(
            self.page,
            Play | Map
                | Biomes
                | Arsenal
                | Bench
                | Outfit
                | Skills
                | Progression
                | Journal
                | Hunts
                | Quests
                | Pause
        ) {
            for (k, page) in [
                (Key::KeyM, Map),
                (Key::KeyI, Arsenal),
                (Key::KeyK, Skills),
                (Key::KeyJ, Journal),
                (Key::F1, Help),
            ] {
                if key(k) {
                    self.open(if self.page == page { Play } else { page }, g);
                    return;
                }
            }
        }
        if self.page == Play {
            if key(Key::F5) {
                self.save_requested = true;
            }
            return;
        }
        if p.moved || p.click {
            self.hovered = self.hot.iter().rev().find(|b| b.contains(p.pos)).map(|b| b.action);
            // The cost button is below the kit list. Moving the pointer to it
            // must not replace the chosen preview with the last row.
            if !matches!(
                self.page,
                Bench | Trade(_) | Hire(_) | Outfit | Campaigns | Hunts | Quests | Classes | Biomes
            ) && let Some(Action::Choice(i) | Action::Option(i, _)) = self.hovered
            {
                self.selected = i;
            }
        }
        let mut action = if p.click { self.hovered } else { None };
        let confirm = key(Key::Enter) || key(Key::NumpadEnter) || key(Key::Space) || key(Key::KeyE);
        // A movement key can arrive with Enter while the first frame is
        // rendering. Confirm the visible choice before processing movement
        // so W cannot wrap Begin or Resume around to Quit.
        if confirm && matches!(self.page, Title | Pause | Confirm) {
            self.execute(w, g, settings, Action::Choice(self.selected));
            return;
        }
        let dx =
            (key(Key::ArrowRight) || key(Key::KeyD)) as i32 - (key(Key::ArrowLeft) || key(Key::KeyA)) as i32;
        let mut dy =
            (key(Key::ArrowDown) || key(Key::KeyS)) as i32 - (key(Key::ArrowUp) || key(Key::KeyW)) as i32;
        if self.page != Map {
            dy += p.scroll;
        }
        if dy != 0 || dx != 0 {
            self.hovered = None;
        }
        if dy != 0 {
            let step = match self.page {
                Arsenal => 2,
                Skills => 1,
                _ => 1,
            };
            if self.keys_open {
                let (first, len) = if self.selected < keymap::LEFT {
                    (0, keymap::LEFT)
                } else {
                    (keymap::LEFT, keymap::KEY_ROWS - keymap::LEFT)
                };
                self.selected = first + ((self.selected - first) as i32 + dy).rem_euclid(len as i32) as usize;
            } else if self.page == Skills {
                self.selected = self.selected / 5 * 5 + (self.selected as i32 % 5 + dy).rem_euclid(5) as usize;
            } else {
                self.selected = (self.selected as i32 + dy * step).rem_euclid(self.count() as i32) as usize;
            }
        }
        match self.page {
            Title if self.new_hunter() => {
                if let Some(i) = classes::class_key(input) {
                    action = Some(Action::PreviewClass(i));
                } else if key(Key::Tab) {
                    action = Some(Action::Page(Classes));
                }
            }
            Classes => {
                if let Some(i) = classes::class_key(input) {
                    action = Some(Action::PreviewClass(i));
                } else if dx != 0 || dy != 0 {
                    let step = if dx != 0 { dx } else { dy };
                    let from = self.restart.class.map_or(if step > 0 { -1 } else { 0 }, |k| k as i32);
                    let i = (from + step).rem_euclid(CLASSES.len() as i32);
                    action = Some(Action::PreviewClass(i as usize));
                } else if key(Key::Tab) {
                    action = Some(if self.restart.class.is_some() { Action::ClassList } else { Action::Back });
                } else if confirm && action.is_none() {
                    action = Some(Action::ChooseClass);
                }
            }
            Progression if key(Key::Tab) => action = Some(Action::Back),
            Campaigns => {
                self.selected = (self.selected as i32 + dx).rem_euclid(self.count() as i32) as usize;
                if key(Key::Tab) && self.campaigns.slots[self.selected].empty() {
                    action = Some(Action::Page(Classes));
                } else if key(Key::KeyN) {
                    action = Some(Action::Restart(false));
                } else if key(Key::KeyG) {
                    action = Some(Action::Restart(true));
                } else if confirm {
                    action = Some(Action::ResumeCampaign);
                }
            }
            Biomes => {
                self.selected = (self.selected as i32 + dx).rem_euclid(BIOMES.len() as i32) as usize;
                if key(Key::KeyN) {
                    action = Some(Action::Back);
                } else if confirm {
                    action = Some(Action::MarkBiome);
                }
            }
            Hunts => {
                if key(Key::KeyH) {
                    action = Some(Action::Back);
                } else if confirm {
                    action = Some(Action::MarkHunt);
                }
            }
            Journal => {
                if key(Key::KeyQ) {
                    action = Some(Action::Page(Quests));
                } else if !self.archive && key(Key::KeyB) {
                    action = Some(Action::FindSnowmobile(HOME));
                } else if key(Key::KeyH) {
                    action = Some(Action::Page(Hunts));
                } else if key(Key::Tab) {
                    action = Some(Action::Archive);
                }
                if self.archive && confirm {
                    action = Some(Action::LetterPin);
                }
            }
            Hire(_) => {
                let digit = [Key::Digit1, Key::Digit2, Key::Digit3, Key::Digit4].into_iter().position(key);
                // Navigation must never also pay for the newly selected machine.
                if let Some(i) = digit {
                    action = Some(Action::Choice(i));
                } else if dx != 0 || dy != 0 {
                    action = Some(Action::Choice(
                        (self.selected as i32 + dx).rem_euclid(TIERS.len() as i32) as usize
                    ));
                } else if confirm && action.is_none() {
                    action = Some(Action::HireMachine);
                }
            }
            Quests | Conversation(_) | Machinist => {
                if self.page == Quests && key(Key::KeyQ) {
                    action = Some(Action::Back);
                } else if confirm {
                    action = Some(Action::ConfirmQuest);
                }
            }
            Map => {
                if let Some(act) = self.map_input(g, w, input) {
                    action = Some(act);
                }
            }
            Bench => {
                if let Some(a) = self.forge_input(input, dx, confirm) {
                    action = Some(a);
                }
            }
            Trade(_) | Outfit => {
                // Direction and confirm arriving in the same frame should
                // only preview the new row, never buy it unseen.
                if let Some(a) = self.shop_input(input, dx, confirm && dy == 0 && !p.click) {
                    action = Some(a);
                } else if dy != 0 && action == Some(Action::Checkout) {
                    action = None;
                }
            }
            Arsenal => {
                if key(Key::KeyR) {
                    action = Some(Action::Page(Outfit));
                }
                if key(Key::KeyF) {
                    action = Some(Action::FindShop(None));
                }
                if key(Key::Tab) {
                    action = Some(Action::Inspect);
                }
                if dx != 0 {
                    self.selected ^= 1;
                }
                for (i, k) in [Key::Digit1, Key::Digit2, Key::Digit3, Key::Digit4].iter().enumerate() {
                    if key(*k) {
                        self.equipped = i;
                    }
                }
                if key(Key::KeyU) {
                    action = Some(Action::Upgrade);
                }
            }
            Skills => {
                self.selected = (self.selected as i32 + dx * 5).rem_euclid(SKILL_COUNT as i32) as usize;
                if key(Key::Tab) {
                    action = Some(Action::Page(Progression));
                }
            }
            Settings if self.keys_open => {
                if dx != 0 {
                    self.selected = if self.selected >= keymap::LEFT {
                        (self.selected - keymap::LEFT).min(keymap::LEFT - 1)
                    } else {
                        self.selected + keymap::LEFT
                    };
                }
                if key(Key::Tab) {
                    action = Some(Action::Keymap);
                }
                if key(Key::KeyR) {
                    action = Some(Action::Reset);
                }
            }
            Settings => {
                if key(Key::Tab) {
                    action = Some(Action::Keymap);
                }
                if dx != 0 {
                    action = Some(Action::Option(self.selected, dx));
                }
                if key(Key::KeyR) {
                    action = Some(Action::Reset);
                }
            }
            Help if dx != 0 => {
                self.guide_tab = (self.guide_tab as i32 + dx).rem_euclid(self.count() as i32) as usize;
                self.selected = self.guide_tab;
            }
            _ => (),
        }
        if confirm
            && !matches!(
                self.page,
                Map | Journal
                    | Bench
                    | Trade(_)
                    | Outfit
                    | Campaigns
                    | Hunts
                    | Biomes
                    | Conversation(_)
                    | Hire(_)
                    | Machinist
                    | Quests
                    | Classes
                    | Progression
            )
        {
            action = Some(Action::Choice(self.selected));
        }
        if let Some(a) = action {
            self.execute(w, g, settings, a);
        }
    }
    fn execute(&mut self, w: &World, g: &mut Game, settings: &mut Settings, a: Action) {
        match a {
            Action::ClassList => {
                self.restart.class = None;
                self.hot.clear();
                self.hovered = None;
            }
            Action::PreviewClass(i) => {
                if self.page == Title && self.new_hunter() {
                    self.open(Classes, g);
                }
                if self.page == Classes {
                    self.restart.class = Some(CLASSES[i]);
                    self.hovered = None;
                    self.hot.clear();
                    g.cue(Sound::Click);
                }
            }
            Action::ChooseClass => self.choose_class(w, g),
            Action::ResumeCampaign => self.resume_campaign(w, g),
            Action::Restart(plus) => self.request_restart(g, plus),
            Action::Inspect => self.inspect(g, self.selected),
            Action::StockTab(suits) => {
                if suits != self.shop.suits && matches!(self.page, Trade(_)) {
                    self.shop = trade::Display { suits, ..Default::default() };
                    self.selected = trade::initial_row(&g.run, suits);
                    self.feedback = None;
                    g.cue(Sound::Page);
                }
            }
            Action::Checkout => self.checkout(w, g),
            Action::QuestSites => {
                self.map.quest_sites = !self.map.quest_sites;
                g.cue(Sound::Page);
            }
            Action::ConfirmQuest => {
                match self.page {
                    Conversation(n) => {
                        g.dialogue = None;
                        if !g.speak_quest(w, n) {
                            g.message("Stand near the speaker to take this quest");
                        }
                    }
                    Machinist => {
                        if !g.speak_machinist(w) {
                            g.message("Stand near Rune to discuss Cold Start");
                        }
                    }
                    Quests => g.pin_quest(w, self.selected),
                    _ => return,
                }
                self.open(Play, g);
                self.save_requested = true;
            }
            Action::FindShop(site) => self.find_shop(w, g, site),
            Action::HireMachine => {
                let Hire(id) = self.page else { return };
                let tier = TIERS[self.selected];
                let spec = tier.specs();
                if g.hire_machine(w, id, tier) {
                    self.open(Play, g);
                    self.save_requested = true;
                } else if g.run.machine().is_some_and(|bike| bike.pristine(tier)) {
                    g.cue(Sound::Click);
                } else if g.run.scrap >= spec.price && g.run.level() >= spec.level {
                    self.hint("Stand near an available town snowmobile");
                } else {
                    g.cue(Sound::Click);
                }
            }
            Action::FindSnowmobile(site) => {
                if !g.run.cold_start.complete() {
                    g.track_cold_start();
                    self.open(Play, g);
                    self.save_requested = true;
                    return;
                }
                if !g.run.free[site] {
                    self.hint("Liberate this town to open its motor pool");
                    return;
                }
                let Some(p) = g.run.motor_pool_target(w, site) else { return };
                g.run.waypoint = Some(Waypoint::Snowmobile(site, p));
                let target = if g.run.driving_from(w, site) { "Motor pool" } else { "Snowmobile" };
                g.message(format!("{}    /    {target} marked", SITES[site].name));
                self.save_requested = true;
                self.open(Play, g);
            }
            Action::Fit => self.install(g),
            Action::NextGun(delta) => {
                let id = (self.forge.id as i32 + delta).rem_euclid(WEAPON_COUNT as i32) as usize;
                self.inspect(g, id);
            }
            Action::Page(Biomes) => {
                let area = self.map.area(w);
                self.open(Biomes, g);
                self.selected = area as usize;
            }
            Action::Page(page) => self.open(page, g),
            Action::Back => self.back(g),
            Action::Keymap => self.show_keys(g),
            Action::Option(i, d) => {
                self.option(i, d, settings);
                g.cue(Sound::Click);
            }
            Action::Slot(i) => {
                if matches!(self.page, Trade(_)) {
                    self.shop.slot = Some(i);
                } else {
                    self.equipped = i;
                }
                g.cue(Sound::Click);
            }
            Action::Upgrade => {
                let id = self.selected;
                if g.run.upgrade(id) {
                    self.hint(format!("{} improved to rank {}", g.run.issued(id).name, g.run.ranks[id]));
                    g.cue(Sound::Skill);
                    g.save_due = true;
                } else {
                    self.hint(if g.run.ranks[id] == 0 {
                        "Unlock this weapon first"
                    } else if g.run.ranks[id] == 3 {
                        "Maximum rank"
                    } else {
                        "You need more scrap or hides"
                    });
                    g.cue(Sound::Click);
                }
            }
            Action::Reset => {
                if self.keys_open {
                    settings.bindings = Default::default();
                } else {
                    *settings = crate::save::Settings::default();
                }
                self.settings_due = true;
                g.cue(Sound::Click);
            }
            Action::Archive => {
                self.archive = !self.archive;
                self.selected = g.run.last_letter.unwrap_or_default();
                if !self.archive {
                    self.selected = 0;
                }
                self.hovered = None;
                self.hot.clear();
                g.cue(Sound::Page);
            }
            Action::MarkHunt => {
                let id = self.selected;
                if g.run.mark_hunt(w, id) {
                    self.open(Play, g);
                    self.save_requested = true;
                    g.message(format!("{}    /    follow the trail", LEGENDS[id].name));
                } else {
                    self.hint("Trophy already claimed");
                }
            }
            Action::LetterPin => {
                let id = w.letters[self.selected];
                if !g.run.used.contains(&id) {
                    g.run.waypoint = Some(Waypoint::Pin(w.points[id].pos.flat()));
                    g.cue(Sound::Click);
                    self.hint("Hall marked on the atlas");
                }
            }
            Action::Travel => self.fast_travel(w, g),
            Action::MarkBiome => {
                let b = BIOMES[self.selected];
                g.run.waypoint = Some(Waypoint::Site(b.seat()));
                self.open(Map, g);
                self.map.focus_area(b);
                self.save_requested = true;
            }
            Action::Mark => self.mark(w, g),
            Action::Clear => {
                g.run.waypoint = None;
                self.map.enter(g);
                self.hint("Following a recommended objective");
            }
            Action::Choice(i) => {
                self.selected = i;
                match self.page {
                    Title => {
                        let saved = self.campaigns.current().is_some();
                        if i == 0 && saved {
                            self.open(Play, g);
                        } else if i == 0 && self.new_hunter() {
                            self.open(Classes, g);
                        } else {
                            match i - usize::from(saved) {
                                0 => self.open(Campaigns, g),
                                1 => self.open(Help, g),
                                2 => self.open(Settings, g),
                                _ => self.quit = true,
                            }
                        }
                    }
                    Campaigns | Hunts | Biomes | Hire(_) => g.cue(Sound::Click),
                    Confirm if i == 1 => self.restart_campaign(w, g),
                    Confirm => self.back(g),
                    Pause => match i {
                        0 => self.open(Play, g),
                        1 => self.open(Map, g),
                        2 => self.open(Arsenal, g),
                        3 => self.open(Help, g),
                        4 => self.open(Settings, g),
                        5 => {
                            self.save_requested = true;
                            self.open(Title, g);
                        }
                        _ => {
                            self.save_requested = true;
                            self.quit = true;
                        }
                    },
                    Dead | Won => {
                        if self.page == Dead {
                            g.respawn(w);
                        }
                        self.save_requested = true;
                        self.open(if i == 0 { Play } else { Title }, g);
                    }
                    Settings if self.keys_open => self.key_choice(i, g, settings),
                    Settings => {
                        self.option(i, 1, settings);
                        g.cue(Sound::Click);
                    }
                    Help => {
                        self.guide_tab = i;
                        g.cue(Sound::Click);
                    }
                    Arsenal => {
                        let name = g.run.issued(i).name;
                        if g.run.equip(i, self.equipped) {
                            g.weapon_changed();
                            g.save_due = true;
                            g.cue(Sound::Reload);
                            self.hint(format!("{name} equipped in slot {}", self.equipped + 1));
                        } else if i >= FIRST_RELIC {
                            self.hint(format!("Defeat {} to claim this weapon", WARDENS[i - FIRST_RELIC]));
                        } else {
                            self.hint("Loot enemies or buy at a town shop    /    F marks the nearest");
                        }
                    }
                    Skills => {
                        if g.run.can_learn(i) {
                            g.run.skills[i] = true;
                            if i == Skill::Toughness as usize {
                                g.run.hp += 35.;
                            }
                            self.hint(format!("Learned {}", TALENTS[i].name));
                            g.cue(Sound::Skill);
                            g.save_due = true;
                        } else if !g.run.skills[i] {
                            self.hint(if g.run.points() == 0 {
                                "Earn more XP for a skill point"
                            } else {
                                "Learn the skill above this one first"
                            });
                        }
                    }
                    Cook => {
                        let shared = g.run.crew_meal(i);
                        if g.prepare_meal(i) {
                            if shared {
                                self.open(Play, g);
                            } else {
                                self.hint(format!("Prepared {}", RECIPES[i].name));
                            }
                        } else {
                            self.hint("Check ingredients, health and medkit space");
                        }
                    }
                    _ => (),
                }
            }
        }
    }
    pub fn draw(&mut self, c: &mut Canvas, w: &World, g: &Game, settings: &Settings, cam: Camera) {
        self.hot.clear();
        let p = g.run.pos.flat();
        if (self.page == Map || self.page == Play && g.motion.mounted)
            && (self.trail.end.distance_squared(g.run.target()) > 9.
                || p.distance_squared(self.trail.start) > 9.
                || self.page == Map && self.trail.end != g.run.target())
        {
            self.trail = w.trail(p, g.run.target());
        }
        match self.page {
            Bench => self.draw_bench(c, g),
            Classes | Progression => self.classes(c, w, g, &settings.bindings),
            Biomes => self.biomes(c, g),
            Trade(_) | Outfit => self.draw_stock(c, w, g),
            Hunts => self.draw_hunts(c, g, &settings.bindings),
            Quests => self.quest_log(c, g, w),
            Machinist => self.machinist(c, g, w),
            Hire(id) => self.hire(c, g, w, id, settings.bindings.pool_button()),
            Conversation(n) => self.conversation(c, g, w, n),
            Play => self.hud(c, w, g, settings, cam),
            Title | Pause | Dead | Won => self.main_menu(c, g),
            Confirm => self.draw_confirm(c),
            Campaigns => {
                self.frame(c, g);
                self.draw_campaigns(c);
            }
            Map | Skills | Arsenal | Journal | Settings | Cook | Help => {
                self.frame(c, g);
                match self.page {
                    Map => self.atlas(c, w, g, &settings.bindings),
                    Skills => self.skills(c, g),
                    Arsenal => self.arsenal(c, g),
                    Journal if self.archive => self.letters(c, w, g),
                    Journal => self.journal(c, w, g, &settings.bindings),
                    Settings if self.keys_open => self.keymap(c, settings),
                    Settings => self.settings(c, settings),
                    Cook => self.cook(c, g),
                    Help => self.guide(c, &settings.bindings),
                    _ => (),
                }
            }
        }
        if let Some((text, _)) = &self.feedback {
            // Keep the action hints below the divider readable while the
            // message is displayed. Leave room for visible controls above it.
            let y = if self.page == Journal { 535. } else { 817. };
            let width = (c.width(text, Face::Body, 19., 0.) + 46.).clamp(284., 860.);
            c.rect(800. - width * 0.5, y - 16., width, 32., alpha(INK, 0.97));
            c.center(800., y, text, 19., GOLD);
        }
        if settings.show_fps {
            c.right(1574., 20., &format!("{} FPS", self.fps), 17., TEAL);
        }
        if let Some(e) = &self.error {
            c.center(800., 878., e, 20., RED);
        } else {
            #[cfg(target_arch = "wasm32")]
            if crate::save::temporary() {
                if self.page != Play || self.saved_timer > 0. {
                    c.center(
                        800.,
                        878.,
                        "Site data blocked    /    Saves last until you leave this page",
                        18.,
                        GOLD,
                    );
                }
                return;
            }
            if self.saved_timer > 0. && self.page == Play {
                c.right(1556., 875., &format!("Saved   /   Slot {}", self.campaigns.active + 1), 17., SILVER);
            }
        }
    }
}

#[cfg(test)]
mod tests;
