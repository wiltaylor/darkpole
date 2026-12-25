use super::*;

struct Harness {
    game: Game,
    ui: Ui,
    options: Settings,
}
impl Harness {
    fn new() -> Self {
        let w = test_world();
        Self {
            game: Game::new(w, Run::fresh(w)),
            ui: Ui::new(Default::default()),
            options: Settings::default(),
        }
    }
    fn start(&mut self) {
        self.press(Key::Enter);
        assert_eq!(self.ui.page, Classes);
        assert!(self.ui.restart.class.is_none());
        assert!(!self.ui.in_game && !self.ui.save_requested);
        self.press(Key::Digit1);
        self.press(Key::Enter);
        assert_eq!(self.ui.page, Play);
        assert_eq!(self.game.run.class(), Class::Soldier);
    }
    // Exercise town menus on the existing, pre-convoy checkpoint format.
    fn at_hearth(&mut self) {
        self.start();
        self.game = Game::new(test_world(), Run::outfitted(test_world(), Class::Soldier));
    }
    fn press(&mut self, key: Key) {
        let keys = [key].into_iter().collect();
        self.input(Commands { keys, ..Commands::default() });
    }
    fn input(&mut self, commands: Commands) {
        self.ui.input(test_world(), &mut self.game, &mut self.options, &commands, 1. / 60.);
    }
    fn point(&mut self, pos: Vec2, click: bool, held: bool, right: bool) {
        let pointer = Pointer { pos, click, held, right, moved: true, ..Default::default() };
        self.input(Commands { pointer, ..Default::default() });
    }
    fn visit_ivar(&mut self) {
        let w = test_world();
        let shop = w.shop(HOME).unwrap();
        self.game.travel(w, v(6.25, 2171.5), false);
        self.game.run.yaw = bearing(shop.counter().flat() - self.game.run.pos.flat());
        self.game.update_interactions(w, true);
        self.ui.signal(&mut self.game);
        assert_eq!(self.ui.page, Trade(HOME));
    }
}

#[test]
fn start_and_move_in_one_frame_cannot_wrap_to_quit() {
    let mut h = Harness::new();
    for expected in [Title, Pause] {
        assert_eq!(h.ui.page, expected);
        let keys = [Key::Enter, Key::KeyW].into_iter().collect();
        h.input(Commands { keys, ..Commands::default() });
        assert!(!h.ui.quit);
        if expected == Title {
            assert_eq!(h.ui.page, Classes);
            h.press(Key::Digit1);
            h.press(Key::Enter);
        }
        assert_eq!(h.ui.page, Play);
        h.press(Key::Escape);
    }
}

#[test]
fn title_help_controls_and_campaign_confirmation() {
    let mut h = Harness::new();
    h.press(Key::KeyS);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Help);
    h.press(Key::ArrowRight);
    assert_eq!(h.ui.guide_tab, 1);
    h.press(Key::F1);
    assert_eq!(h.ui.page, Title);
    h.at_hearth();
    assert_eq!(h.ui.page, Play);
    assert!(h.ui.in_game && h.ui.save_requested);
    h.ui.campaigns.slots[0].run = Some(h.game.run.clone());
    h.press(Key::Escape);
    h.press(Key::KeyW);
    h.press(Key::KeyW);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Title);
    let initial = h.game.run.scrap;
    h.game.run.scrap += 100;
    h.press(Key::KeyS);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Campaigns);
    h.press(Key::KeyN);
    assert_eq!(h.ui.page, Classes);
    h.press(Key::Digit2);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Confirm);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Campaigns);
    assert_eq!(h.game.run.scrap, initial + 100);
    for key in [Key::KeyN, Key::Digit3, Key::Enter, Key::KeyS, Key::Enter] {
        h.press(key);
    }
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.scrap, initial);
}

#[test]
fn settings_pause_and_hotkeys() {
    let mut h = Harness::new();
    h.at_hearth();
    h.press(Key::Escape);
    for _ in 0..4 {
        h.press(Key::KeyS);
    }
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Settings);
    h.press(Key::KeyD);
    assert_eq!(h.options.difficulty, 2);
    h.press(Key::F11);
    assert!(h.options.fullscreen);
    h.press(Key::KeyR);
    assert!(!h.options.fullscreen);
    assert_eq!(h.options.difficulty, 1);
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Pause);
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Play);
    h.game.run.scrap = 200;
    h.game.run.hides = 2;
    h.game.run.xp = 260;
    for key in [Key::KeyI, Key::Digit3, Key::KeyS, Key::KeyS, Key::Enter, Key::KeyU] {
        h.press(key);
    }
    assert_eq!(h.game.run.scrap, 200);
    assert_eq!(h.game.run.ranks[4], 0);
    h.press(Key::Escape);
    h.visit_ivar();
    for key in [Key::Digit3, Key::Enter, Key::Escape, Key::KeyI, Key::KeyU] {
        h.press(key);
    }
    assert_eq!(h.game.run.weapon(), 4);
    assert_eq!(h.game.run.selected, 2);
    assert_eq!(h.game.run.ranks[4], 2);
    h.press(Key::KeyK);
    h.press(Key::KeyD);
    h.press(Key::Enter);
    assert!(h.game.run.has(Skill::Runner));
    h.press(Key::KeyJ);
    h.press(Key::KeyJ);
    assert_eq!(h.ui.page, Play);
    h.press(Key::F1);
    h.press(Key::F1);
    assert_eq!(h.ui.page, Play);
}

#[test]
fn map_selection_drag_and_fast_travel_rules() {
    let mut h = Harness::new();
    let project = |p: Vec2| v(744., 483.) + p * (658. / (2. * LIMIT));
    h.at_hearth();
    h.press(Key::KeyM);
    h.point(project(SITES[5].pos), true, false, false);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Site(5)));
    h.press(Key::KeyF);
    assert_eq!(h.ui.page, Map, "cannot travel to an occupied town");
    h.press(Key::Equal);
    h.point(v(690., 420.), true, true, false);
    h.point(v(757., 485.), false, true, false);
    h.point(v(757., 485.), false, false, false);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Site(5)));
    h.press(Key::Delete);
    assert!(h.game.run.waypoint.is_none());
    h.press(Key::KeyR);
    h.game.run.free[2] = true;
    h.game.combat = 1.;
    let wolfcross = project(SITES[2].pos);
    h.point(wolfcross, false, false, true);
    assert_eq!(h.ui.page, Map, "cannot travel in combat");
    h.game.combat = 0.;
    h.point(wolfcross, false, false, true);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.site, Some(2));
    assert!(h.game.save_due);
    h.press(Key::KeyM);
    let w = test_world();
    let camp = w.camps[0];
    h.game.run.camps.insert(0);
    h.point(project(camp), true, false, false);
    h.press(Key::Enter);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Pin(camp)));
    h.press(Key::KeyF);
    assert_eq!(h.ui.page, Play);
    assert!(h.game.run.pos.flat().distance(camp) < 5.);
}

#[test]
fn archive_tracks_each_town_and_marks_missing_letters() {
    let mut h = Harness::new();
    let w = test_world();
    h.at_hearth();
    h.press(Key::KeyJ);
    assert!(!h.ui.archive);
    h.press(Key::Tab);
    assert!(h.ui.archive);
    h.press(Key::KeyW);
    assert_eq!(h.ui.selected, TOWNS - 1);
    h.press(Key::KeyE);
    let p = w.points[w.letters[TOWNS - 1]].pos.flat();
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Pin(p)));
    h.press(Key::Tab);
    h.press(Key::KeyJ);
    assert_eq!(h.ui.page, Play);
    // Visit every chest twice. Only a new letter and its original
    // supplies contribute rewards, even across a save and restore.
    h.game.run.free.fill(true);
    for (i, &id) in w.letters.iter().enumerate() {
        let chest = w.points[id];
        assert_eq!(chest.kind, PointKind::Cache);
        let center = chest.pos.flat() - Vec2::from_angle(chest.yaw) * 2.71;
        h.game.travel(w, center, false);
        h.game.run.yaw = bearing(chest.pos.flat() - center);
        assert_eq!(h.game.interaction(w), Some(Interaction::Point(id)));
        h.game.update_interactions(w, true);
        assert_eq!(h.game.run.last_letter, Some(i));
        assert_eq!(h.game.run.stats.caches, i as u32 + 1);
        let json = serde_json::to_string(&h.game.run).unwrap();
        let restored: Run = serde_json::from_str(&json).unwrap();
        assert!(restored.valid(w));
        h.game = Game::new(w, restored);
        h.game.update_interactions(w, true);
        assert_eq!(h.game.run.stats.caches, i as u32 + 1);
        h.press(Key::KeyJ);
        h.press(Key::Tab);
        assert_eq!(h.ui.selected, i);
        h.press(Key::Escape);
    }
    assert_eq!(h.game.run.scrap, 30 + 38 * TOWNS as u32 + 250);
}

#[test]
fn new_game_plus_is_optional_preserves_the_arsenal_and_restores_the_war() {
    let mut h = Harness::new();
    let w = test_world();
    h.game.run = Run::stationed(w, Class::Marksman);
    h.game.run.free.fill(true);
    h.game.run.acquire(11, 28);
    h.game.run.ranks[11] = 3;
    h.game.run.slots[0] = Some(11);
    h.game.run.xp = 780;
    h.game.run.skills[0] = true;
    h.game = Game::new(w, h.game.run.clone());
    assert!(h.game.actors.iter().all(|a| a.kind.wild() || !a.alive()));
    h.ui.campaigns.slots[0].run = Some(h.game.run.clone());
    for k in [Key::KeyS, Key::Enter, Key::KeyG, Key::Enter] {
        h.press(k);
    }
    assert!(h.game.run.free[CITADEL]);
    assert_eq!(h.ui.page, Page::Campaigns);
    // Choose a different slot and cancel once. The destination must stay
    // selected without changing which save the title's Continue loads.
    for k in [Key::KeyS, Key::KeyG, Key::Escape] {
        h.press(k);
    }
    assert_eq!(h.ui.page, Campaigns);
    assert_eq!(h.ui.selected, 1);
    assert_eq!(h.ui.campaigns.active, 0);
    for k in [Key::KeyG, Key::KeyS, Key::Enter] {
        h.press(k);
    }
    assert_eq!(h.ui.page, Page::Play);
    assert!(h.game.run.veteran);
    assert_eq!(h.game.run.class(), Class::Marksman);
    assert_eq!(h.ui.campaigns.active, 1);
    assert!(h.ui.campaigns.slots[0].run.as_ref().unwrap().free[CITADEL]);
    assert_eq!(h.game.run.weapon(), 11);
    assert!(h.game.run.has(Skill::FastHands));
    assert_eq!(h.game.run.towns(), 0);
    assert!(h.game.run.free[HOME]);
    assert!(h.game.actors.iter().any(|a| a.group == Group::Road(1) && a.alive()));
    assert_eq!(h.game.remaining(1), 8);
    for i in towns(1) {
        h.game.liberate(i);
    }
    h.game.liberate(keep(1));
    assert!(h.game.actors.iter().filter(|a| a.group == Group::Road(1)).all(|a| !a.alive()));
    assert!(h.game.actors.iter().any(|a| a.group == Group::Road(2) && a.alive()));
    assert_eq!(h.game.run.ranks[11], 3);
    assert!(h.game.run.valid(w));
}

#[test]
fn atlas_tracks_moving_tithe_sleds_without_allowing_fast_travel() {
    let mut h = Harness::new();
    h.at_hearth();
    h.press(Key::KeyM);
    for r in 0..4 {
        let p = h.game.run.tithes[r].pos.flat();
        h.point(v(744., 483.) + p * (658. / (2. * LIMIT)), true, false, false);
        assert_eq!(h.game.run.waypoint, Some(Waypoint::Tithe(r)));
        assert_eq!(h.game.run.target(), p);
        h.press(Key::KeyF);
        assert_eq!(h.ui.page, Map);
    }
}

#[test]
fn rebind_swap_reject_cancel_toggle_reset_and_exit() {
    use crate::controls::Bind::*;
    let mut h = Harness::new();
    h.ui.open(Settings, &mut h.game);
    h.press(Key::Tab);
    assert!(h.ui.keys_open);
    h.press(Key::Enter);
    assert_eq!(h.ui.listening, Some(0));
    h.press(Key::KeyM);
    assert_eq!(h.ui.listening, Some(0), "map stays available");
    h.press(Key::KeyE);
    assert_eq!(h.ui.listening, None);
    assert_eq!(h.options.bindings.name(Forward), "E");
    assert_eq!(h.options.bindings.name(Use), "W");
    assert_eq!(h.options.bindings.explain("Press {use} and {forward}."), "Press W and E.");
    h.press(Key::Enter);
    h.press(Key::Escape);
    assert!(h.ui.keys_open && h.ui.listening.is_none());
    h.press(Key::ArrowRight);
    h.press(Key::ArrowUp);
    h.press(Key::Enter);
    assert!(h.options.bindings.toggle_crouch);
    let saved = serde_json::to_vec(&h.options).unwrap();
    let read: Settings = serde_json::from_slice(&saved).unwrap();
    assert!(read.bindings.toggle_crouch);
    assert_eq!(read.bindings.name(Forward), "E");
    h.options.volume = 0.13;
    h.press(Key::KeyR);
    assert_eq!(h.options.bindings.name(Forward), "W");
    assert!(!h.options.bindings.toggle_crouch);
    assert_eq!(h.options.volume, 0.13);
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Settings);
    assert!(!h.ui.keys_open);
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Title);
}

#[test]
fn beacon_can_be_rebound_and_both_columns_wrap_after_the_extra_row() {
    use crate::controls::Bind::{Beacon, Scout};
    let mut h = Harness::new();
    h.ui.open(Settings, &mut h.game);
    h.press(Key::Tab);
    h.press(Key::ArrowRight);
    for _ in keymap::LEFT..Beacon as usize {
        h.press(Key::ArrowDown);
    }
    h.press(Key::Enter);
    assert_eq!(h.ui.listening, Some(Beacon as usize));
    h.press(Key::KeyT);
    assert_eq!(h.options.bindings.explain("{beacon} / {scout}"), "T / L");
    assert_eq!(h.options.bindings.name(Scout), "L");
    h.press(Key::ArrowDown);
    h.press(Key::Enter);
    assert_eq!(h.ui.listening, Some(crate::controls::Bind::Ability as usize));
    h.press(Key::KeyP);
    assert_eq!(h.options.bindings.explain("{ability}"), "P");
    for _ in 0..3 {
        h.press(Key::ArrowDown);
    }
    assert_eq!(h.ui.selected, keymap::KEY_ROWS - 1);
    h.press(Key::ArrowLeft);
    assert_eq!(h.ui.selected, keymap::LEFT - 1);
    h.press(Key::ArrowDown);
    assert_eq!(h.ui.selected, 0);
}

#[test]
fn inspecting_and_rotating_costs_nothing_and_crafting_preserves_slot() {
    let mut h = Harness::new();
    h.at_hearth();
    h.press(Key::KeyI);
    h.press(Key::Digit4);
    h.press(Key::Tab);
    assert_eq!(h.ui.page, Bench);
    let w = test_world();
    for id in 0..WEAPON_COUNT {
        assert_eq!(h.ui.forge.id, id);
        for _ in 0..OPTIONS {
            h.press(Key::KeyS);
            let scene = h.ui.scene(w, &h.game, Camera::new(glam::Vec3::ZERO, 16. / 9.));
            assert!(scene.moving.v.len() > 1400);
            assert!(scene.moving.v.iter().all(|v| v.pos.is_finite()));
        }
        h.press(Key::KeyR);
    }
    assert_eq!(h.game.run.scrap, 30);
    assert_eq!(h.game.run.slots, [0, 1, 2, 3].map(Some));
    h.point(v(550., 400.), true, true, false);
    h.point(v(760., 540.), false, true, false);
    h.point(v(906., 612.), false, false, false);
    h.ui.button(v(1076., 259.), v(449., 63.), Action::Choice(1));
    h.ui.button(v(1076., 474.), v(449., 64.), Action::Choice(4));
    h.ui.button(v(1081., 751.), v(439., 45.), Action::Fit);
    h.point(v(1159., 285.), true, true, false);
    h.point(v(1250., 497.), false, false, false);
    assert_eq!(h.ui.selected, 1);
    h.point(v(1274., 773.), true, true, false);
    assert_eq!(h.game.run.scrap, 30);
    assert_eq!(h.game.run.gun().kit, Kit::Standard);
    h.game.run.scrap = 100;
    h.point(v(1274., 773.), true, true, false);
    h.press(Key::Enter);
    assert_eq!(h.game.run.scrap, 50);
    assert_eq!(h.game.run.gun().kit, Kit::Hush);
    assert!(h.game.save_due);
    h.press(Key::Escape);
    assert_eq!((h.ui.page, h.ui.equipped), (Arsenal, 3));
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Play);
}

#[test]
fn campaign_picker_switches_only_on_commit_and_never_autoloads_a_broken_slot() {
    let mut h = Harness::new();
    h.ui.campaigns.slots[0].damaged = true;
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Campaigns);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Campaigns);
    h.press(Key::KeyG);
    assert_eq!(h.ui.page, Campaigns);
    assert!(!h.ui.save_requested);
    h.press(Key::ArrowRight);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Classes);
    assert!(h.ui.restart.class.is_none());
    h.press(Key::Digit2);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Play);
    assert!(h.ui.save_requested);
    assert_eq!(h.ui.campaigns.active, 1);
    h.game.run.scrap = 987;
    h.ui.campaigns.slots[1].run = Some(h.game.run.clone());
    h.ui.open(Title, &mut h.game);
    h.ui.save_requested = false;
    for k in [Key::KeyS, Key::Enter, Key::KeyS, Key::Escape] {
        h.press(k);
    }
    assert_eq!(h.ui.page, Title);
    assert_eq!(h.ui.campaigns.active, 1);
    assert!(!h.ui.save_requested);
    for k in [Key::KeyS, Key::Enter, Key::KeyS, Key::Enter, Key::Digit3, Key::Enter] {
        h.press(k);
    }
    assert_eq!(h.ui.campaigns.active, 2);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.scrap, 30);
    h.ui.campaigns.slots[2].run = Some(h.game.run.clone());
    h.ui.open(Title, &mut h.game);
    for k in [Key::KeyS, Key::Enter, Key::KeyW, Key::Enter] {
        h.press(k);
    }
    assert_eq!(h.ui.campaigns.active, 1);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.scrap, 987);
    assert_eq!(h.game.run.class(), Class::Marksman);
}
#[test]
fn old_hunt_tracks_each_new_sign_and_can_be_abandoned_and_resumed() {
    let mut h = Harness::new();
    let w = test_world();
    h.at_hearth();
    for key in [Key::KeyJ, Key::KeyH, Key::KeyW] {
        h.press(key);
    }
    assert_eq!(h.ui.page, Hunts);
    assert_eq!(h.ui.selected, 3);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Hunt(3, w.hunt_paths[3][0])));
    h.game.examine(w, 3);
    h.press(Key::KeyM);
    h.press(Key::Enter);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Hunt(3, w.hunt_paths[3][1])));
    h.press(Key::KeyF);
    assert_eq!(h.ui.page, Map);
    h.press(Key::Delete);
    assert!(h.game.run.waypoint.is_none());
    for key in [Key::KeyJ, Key::KeyH, Key::KeyW, Key::Enter] {
        h.press(key);
    }
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Hunt(3, w.hunt_paths[3][1])));
    for key in [Key::KeyJ, Key::KeyH, Key::Escape] {
        h.press(key);
    }
    assert_eq!(h.ui.page, Journal);
    assert!(!h.ui.archive);
    assert!(h.game.run.valid(w));
}

#[test]
fn lookout_atlas_travel_requires_a_climb_and_returns_to_the_launch_deck() {
    let mut h = Harness::new();
    let w = test_world();
    let id = w.points.iter().position(|pt| pt.kind == PointKind::Ladder).unwrap();
    let ladder = w.points[id];
    h.at_hearth();
    h.press(Key::KeyM);
    h.press(Key::KeyC);
    let pixel = v(744., 483.) + (ladder.pos.flat() - h.game.run.pos.flat()) * (5. * 658. / (LIMIT * 2.));
    h.point(pixel, true, false, false);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Pin(ladder.pos.flat())));
    h.point(pixel, false, false, true);
    assert_eq!(h.ui.page, Map);
    assert!(!h.game.run.discovered.contains(&id));
    h.press(Key::Escape);
    h.game.climb(w, id);
    let top = h.game.run.pos;
    h.game.travel(w, SITES[HOME].pos, true);
    h.game.run.waypoint = Some(Waypoint::Site(5));
    h.press(Key::KeyM);
    h.game.combat = 1.;
    h.point(pixel, false, false, true);
    assert_eq!(h.ui.page, Map);
    h.game.combat = 0.;
    h.point(pixel, false, false, true);
    assert_eq!(h.ui.page, Play);
    assert!(h.game.run.pos.distance(top) < 0.01);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Site(5)));
    assert_eq!(h.game.interaction(w), Some(Interaction::Launch));
}

#[test]
fn trade_requires_confirmation_and_the_armour_menu_only_changes_owned_suits() {
    let mut h = Harness::new();
    h.at_hearth();
    h.game.run.scrap = 950;
    h.visit_ivar();
    let w = test_world();
    let preview = |h: &Harness| {
        let scene = h.ui.scene(w, &h.game, Camera::new(glam::Vec3::ZERO, 16. / 9.));
        assert!(scene.moving.v.len() > 1400);
        assert!(scene.moving.v.iter().all(|v| v.pos.is_finite()));
    };
    for i in SHOP_GUNS {
        assert_eq!(h.ui.stock(), Stock::Gun(i));
        preview(&h);
        h.press(Key::KeyS);
    }
    h.press(Key::Tab);
    for i in 1..=SUITS.len() {
        assert_eq!(h.ui.stock(), Stock::Suit(SUITS[i % SUITS.len()]));
        preview(&h);
        h.press(Key::KeyS);
    }
    h.ui.button(v(61., 488.), v(427., 88.), Action::Choice(3));
    h.ui.button(v(61., 582.), v(427., 88.), Action::Choice(4));
    h.ui.button(v(1125., 727.), v(387., 45.), Action::Checkout);
    h.point(v(139., 510.), true, false, false);
    h.point(v(203., 605.), false, false, false);
    h.point(v(714., 407.), true, true, false);
    h.point(v(850., 456.), false, false, false);
    assert_eq!(h.ui.stock(), Stock::Suit(Armour::Gunner));
    assert!(h.ui.shop.yaw.is_some());
    assert_eq!(h.game.run.scrap, 950);
    assert_eq!(h.game.run.armour, Wardrobe::default());
    h.game.hands.reload = h.game.run.load_time() * 0.5;
    h.point(v(1291., 749.), true, false, false);
    assert_eq!(h.game.run.armour.worn, Armour::Gunner);
    assert_eq!(h.game.hands.reload, h.game.run.load_time() * 0.5);
    assert!(h.game.save_due);
    h.press(Key::Enter);
    let wallet = 950 - Armour::Gunner.stats().price;
    assert_eq!(h.game.run.scrap, wallet);
    h.press(Key::Escape);
    h.game.travel(w, SITES[HOME].pos, false);
    for key in [Key::KeyI, Key::KeyR, Key::KeyS, Key::KeyE] {
        h.press(key);
    }
    assert_eq!(h.ui.page, Outfit);
    assert!(!h.game.run.armour.has(Armour::Warden));
    assert_eq!(h.game.run.armour.worn, Armour::Gunner);
    for key in [Key::KeyS, Key::KeyS, Key::Enter] {
        h.press(key);
    }
    assert_eq!(h.game.run.armour.worn, Armour::Watch);
    for key in [Key::KeyS, Key::KeyS, Key::KeyS, Key::Enter] {
        h.press(key);
    }
    assert_eq!(h.game.run.armour.worn, Armour::Gunner);
    assert_eq!(h.game.run.scrap, wallet);
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Arsenal);
}

#[test]
fn locating_a_shop_marks_a_free_counter_without_travelling_or_buying() {
    let mut h = Harness::new();
    let w = test_world();
    let marker = |site| Some(Waypoint::Shop(site, w.shop(site).unwrap().counter().flat()));
    h.at_hearth();
    let origin = h.game.run.pos;
    for key in [Key::KeyI, Key::KeyF] {
        h.press(key);
    }
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.waypoint, marker(HOME));
    h.game.run.waypoint = Some(Waypoint::Site(1));
    h.press(Key::KeyM);
    h.press(Key::KeyG);
    assert_eq!(h.ui.page, Map);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Site(1)));
    h.game.run.free[1] = true;
    h.press(Key::KeyG);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.waypoint, marker(1));
    assert_eq!(h.game.run.pos, origin);
    assert_eq!(h.game.run.scrap, 30);
    assert!(h.game.run.valid(w));
    h.game.travel(w, SITES[1].pos, false);
    for key in [Key::KeyI, Key::KeyR, Key::KeyF] {
        h.press(key);
    }
    assert_eq!(h.game.run.waypoint, marker(1));
    let shop = w.shop(1).unwrap();
    h.game.run.pos = w.ground(shop.counter().flat() - heading(shop.yaw) * 1.9);
    h.game.scan(w);
    assert_eq!(h.game.run.waypoint, None);
}

#[test]
fn browsing_stock_and_confirming_in_one_frame_cannot_spend_scrap() {
    let mut h = Harness::new();
    h.at_hearth();
    h.game.run.scrap = 950;
    h.visit_ivar();
    let keys = [Key::KeyS, Key::KeyE].into_iter().collect();
    h.input(Commands { keys, ..Default::default() });
    assert_eq!(h.ui.stock(), Stock::Gun(SHOP_GUNS[1]));
    assert_eq!(h.game.run.scrap, 950);
    h.press(Key::Tab);
    h.ui.button(v(1125., 727.), v(387., 45.), Action::Checkout);
    let pointer = Pointer { pos: v(1265., 750.), click: true, scroll: 1, ..Default::default() };
    h.input(Commands { pointer, ..Default::default() });
    assert_eq!(h.ui.stock(), Stock::Suit(Armour::Veil));
    assert_eq!(h.game.run.scrap, 950);
    h.press(Key::KeyE);
    assert_eq!(h.game.run.armour.worn, Armour::Veil);
    assert_eq!(h.game.run.scrap, 950 - Armour::Veil.stats().price);
}

#[test]
fn towns_offer_jobs_in_person_and_journal_tracks_without_accepting() {
    let w = test_world();
    let mut h = Harness::new();
    h.at_hearth();
    h.press(Key::KeyJ);
    h.press(Key::KeyQ);
    assert_eq!(h.ui.page, Quests);
    assert_eq!(h.game.run.quest_state(w, 0), QuestState::Occupied);
    h.press(Key::Enter);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Site(1)));
    let siv = w.allies[w.speaker(0, 0)].pos;
    h.game.liberate(1);
    h.game.travel(w, siv + (SITES[1].pos - siv).normalize() * 2.2, false);
    h.game.run.yaw = bearing(siv - h.game.run.pos.flat());
    assert_eq!(h.game.field_target(w), siv);
    h.press(Key::KeyM);
    h.press(Key::KeyQ);
    assert_eq!(h.ui.page, Quests);
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Map);
    h.press(Key::KeyQ);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Quest(0, siv)));
    assert!(!h.game.run.quests[0].accepted);
    for key in [Key::Escape, Key::KeyE] {
        h.game.update_interactions(w, true);
        h.ui.signal(&mut h.game);
        assert_eq!(h.ui.page, Conversation(0));
        h.press(key);
        assert_eq!(h.ui.page, Play);
        assert_eq!(h.game.run.quests[0].accepted, key == Key::KeyE);
    }
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Quest(0, job(0).location.entrance)));
    assert!(h.ui.save_requested);
    h.press(Key::KeyJ);
    h.press(Key::KeyQ);
    h.press(Key::ArrowDown);
    assert_eq!(h.ui.selected, 1);
    h.press(Key::KeyQ);
    assert_eq!(h.ui.page, Journal);
    h.press(Key::KeyQ);
    assert_eq!(h.ui.selected, 0);
    h.press(Key::Enter);
    assert_eq!(h.game.run.quest_state(w, 0), QuestState::Underway);
}

#[test]
fn atlas_can_cycle_all_quest_sites_and_only_travel_to_havens() {
    let w = test_world();
    let mut h = Harness::new();
    h.at_hearth();
    let pos = h.game.run.pos;
    h.press(Key::KeyM);
    h.press(Key::KeyV);
    assert!(h.ui.map.quest_sites);
    for id in 0..LOCATIONS {
        h.press(Key::Tab);
        h.press(Key::Enter);
        assert_eq!(h.game.run.waypoint, Some(Waypoint::Location(id)));
        h.press(Key::KeyF);
        assert_eq!(h.ui.page, Map);
        assert_eq!(h.game.run.pos, pos);
    }
    h.press(Key::Tab);
    h.press(Key::Enter);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Location(0)));
    h.press(Key::KeyV);
    h.press(Key::KeyM);
    h.press(Key::F1);
    h.press(Key::ArrowLeft);
    assert_eq!(menus::GUIDE_PAGES[h.ui.guide_tab], "Town quests");
    h.press(Key::F1);
    assert_eq!(h.ui.page, Play);
    assert!(h.game.run.valid(w));
}

#[test]
fn journal_and_atlas_track_rune_before_unlock_and_only_mark_free_motor_pools_after() {
    let w = test_world();
    let mut h = Harness::new();
    h.at_hearth();
    for hotkey in [Key::KeyJ, Key::KeyM] {
        h.game.run.waypoint = Some(Waypoint::Site(HOME));
        h.press(hotkey);
        h.press(Key::KeyB);
        assert_eq!(h.ui.page, Play);
        assert_eq!(h.game.run.cold_start, ColdStart::Available);
        assert_eq!(h.game.run.waypoint, Some(Waypoint::ColdStart));
        assert!(h.game.run.valid(w));
    }
    h.game.run.cold_start = ColdStart::Complete;
    h.game.run.waypoint = Some(Waypoint::Site(1));
    h.press(Key::KeyM);
    h.press(Key::KeyB);
    assert_eq!(h.ui.page, Map);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Site(1)));
    assert!(!h.game.run.free[1]);
}

#[test]
fn motor_pool_requires_explicit_payment_and_permits_exchange_only_at_the_home_bay() {
    let w = test_world();
    let mut h = Harness::new();
    h.at_hearth();
    h.game.run.cold_start = ColdStart::Complete;
    h.game.run.scrap = 200;
    let bay = w.motor_pools[0];
    h.game.travel(w, bay.pos.flat() - heading(bay.yaw) * 2.3, false);
    h.game.run.yaw = bay.yaw;
    h.game.update_interactions(w, true);
    h.ui.signal(&mut h.game);
    assert_eq!(h.ui.page, Hire(0));
    h.press(Key::Digit4);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Hire(0));
    assert_eq!(h.game.run.scrap, 200);
    h.game.run.xp = 9 * XP_PER_LEVEL;
    let keys = [Key::Digit2, Key::Enter].into_iter().collect();
    h.input(Commands { keys, ..Default::default() });
    assert_eq!(h.ui.selected, 1);
    assert_eq!(h.game.run.scrap, 200);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.machine(), Some(Machine::new(Tier::Wolf)));
    assert_eq!(h.game.run.scrap, 145);

    let reload = Controls { reload: true, ..Default::default() };
    h.game.update(w, reload, 0.01);
    h.ui.signal(&mut h.game);
    assert_eq!(h.ui.page, Hire(0));
    assert_eq!(h.ui.selected, 1);
    h.press(Key::Enter); // No charge for accidentally confirming a pristine model.
    h.press(Key::Digit4);
    h.press(Key::Enter); // Not enough scrap.
    assert_eq!(h.ui.page, Hire(0));
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.machine(), Some(Machine::new(Tier::Wolf)));
    assert_eq!(h.game.run.scrap, 145);
    h.game.update(w, reload, 0.01);
    h.ui.signal(&mut h.game);
    h.press(Key::Digit3);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.machine(), Some(Machine::new(Tier::Harrier)));
    assert_eq!(h.game.run.scrap, 40);
    assert!(h.game.run.valid(w));
    h.game.run.pos = w.ground(bay.pos.flat() + heading(bay.yaw) * 12.);
    h.game.update(w, reload, 0.01);
    assert_eq!(h.game.signal, Signal::None);
    assert!(!h.game.hire_machine(w, 0, Tier::Rook));
    assert_eq!(h.game.run.scrap, 40);
    h.press(Key::KeyJ);
    h.press(Key::KeyB);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Snowmobile(HOME, bay.pos.flat())));
    assert!(h.game.run.valid(w));
    let parked = h.game.run.pos.flat();
    h.game.update_interactions(w, true);
    assert_eq!(h.game.run.waypoint, None);
    assert_eq!(h.game.run.motor_pool_target(w, HOME), Some(parked));
    assert!(h.game.run.valid(w));
}

#[test]
fn the_atlas_can_locate_each_snowmobile_even_after_parking_outside_a_vault() {
    let w = test_world();
    let mut h = Harness::new();
    h.at_hearth();
    let start = h.game.run.pos;
    h.game.run.cold_start = ColdStart::Complete;
    for m in &w.motor_pools {
        h.game.run.free[m.site] = true;
        h.game.run.waypoint = Some(Waypoint::Site(m.site));
        h.press(Key::KeyM);
        h.input(Commands {
            keys: [Key::KeyB].into_iter().collect(),
            pointer: Pointer { pos: v(428., 172.), moved: true, ..Default::default() },
        });
        assert_eq!(h.ui.page, Play);
        assert_eq!(h.game.run.waypoint, Some(Waypoint::Snowmobile(m.site, m.pos.flat())));
        assert_eq!(h.game.run.pos, start);
        assert!(h.game.run.valid(w));
    }
    let loc = job(0).location;
    let pos = w.ground(loc.at(-2.5, -4.1));
    h.game.run.snowmobiles[1] = Snowmobile::Parked { pos, yaw: loc.yaw() };
    h.game.run.waypoint = Some(Waypoint::Site(1));
    h.press(Key::KeyM);
    h.press(Key::KeyB);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Snowmobile(1, pos.flat())));
    assert!(h.game.run.valid(w));
    h.game.travel(w, SITES[1].pos, false);
    let bay = w.motor_pools[1];
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Snowmobile(1, bay.pos.flat())));
    assert!(h.game.run.valid(w));
    h.game.run.waypoint = Some(Waypoint::Snowmobile(1, pos.flat()));
    assert!(!h.game.run.valid(w));
    h.game.run.waypoint = Some(Waypoint::Snowmobile(usize::MAX, pos.flat()));
    assert!(!h.game.run.valid(w));
}

#[test]
fn a_fresh_campaign_requires_an_explicit_class_and_a_separate_commit() {
    for (i, key) in [Key::Digit1, Key::Digit2, Key::Digit3].into_iter().enumerate() {
        let mut h = Harness::new();
        h.press(key);
        assert_eq!(h.ui.page, Classes);
        assert_eq!(h.ui.restart.class, Some(CLASSES[i]));
        h.press(Key::Escape);
        assert_eq!(h.ui.page, Title);
        h.press(Key::Enter);
        for k in [Key::Enter, Key::Space, Key::KeyE, Key::NumpadEnter, Key::KeyK] {
            h.press(k);
            assert_eq!(h.ui.page, Classes);
            assert_eq!(h.ui.restart.class, None);
            assert!(!h.ui.save_requested && !h.ui.in_game);
        }
        h.input(Commands { keys: [key, Key::Enter].into_iter().collect(), ..Commands::default() });
        assert_eq!(h.ui.page, Classes);
        assert_eq!(h.ui.restart.class, Some(CLASSES[i]));
        assert!(!h.ui.save_requested && !h.ui.in_game);
        h.press(Key::Tab);
        assert_eq!(h.ui.restart.class, None);
        h.press(key);
        h.press(Key::Enter);
        assert!(h.ui.save_requested && h.ui.in_game);
        assert_eq!(h.ui.page, Play);
        assert_eq!(h.game.run.class(), CLASSES[i]);
        assert_eq!(h.game.run.opening, Opening::Truck);
        assert_eq!(h.game.site, None);
        assert!(h.game.run.valid(test_world()));
        assert_eq!(h.game.run.gun().scoped(), CLASSES[i] == Class::Marksman);
    }
}

#[test]
fn progression_is_read_only_including_in_town_and_continue_preserves_class() {
    let mut h = Harness::new();
    h.press(Key::Tab);
    h.press(Key::ArrowUp);
    h.press(Key::Enter);
    assert_eq!(h.game.run.class(), Class::Engineer);
    h.game.xp(932);
    h.ui.save_requested = false;
    for site in [HOME, 1] {
        h.game.run.free[site] = true;
        h.game.travel(test_world(), SITES[site].pos, false);
        let original = serde_json::to_value(&h.game.run).unwrap();
        for k in [Key::KeyK, Key::Tab, Key::KeyD, Key::Digit2, Key::Enter, Key::Space] {
            h.press(k);
        }
        assert_eq!(h.ui.page, Progression);
        h.ui.open(Classes, &mut h.game);
        assert_eq!(h.ui.page, Progression);
        assert_eq!(serde_json::to_value(&h.game.run).unwrap(), original);
        assert!(!h.ui.save_requested);
        h.press(Key::Escape);
        assert_eq!(h.ui.page, Skills);
        h.press(Key::Escape);
    }
    h.ui.campaigns.slots[0].run = Some(h.game.run.clone());
    h.ui.open(Title, &mut h.game);
    for key in [Key::Digit1, Key::Tab, Key::Enter] {
        h.press(key);
    }
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.run.class(), Class::Engineer);
    assert_eq!(h.game.run.xp, h.ui.campaigns.current().unwrap().xp);
}

#[test]
fn atlas_browses_the_selected_biome_and_marks_its_town_without_travel() {
    let mut h = Harness::new();
    h.at_hearth();
    let start = h.game.run.pos;
    h.game.run.waypoint = Some(Waypoint::Site(Biome::Glassfall.seat()));
    h.press(Key::KeyM);
    h.press(Key::KeyN);
    assert_eq!(h.ui.page, Biomes);
    assert_eq!(BIOMES[h.ui.selected], Biome::Glassfall);
    h.press(Key::ArrowDown);
    h.press(Key::Enter);
    assert_eq!(h.ui.page, Map);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Site(Biome::Leviathan.seat())));
    assert_eq!(h.ui.map.area(test_world()), Biome::Leviathan);
    h.press(Key::KeyN);
    for _ in 0..8 {
        h.press(Key::ArrowDown);
    }
    assert_eq!(BIOMES[h.ui.selected], Biome::Crown);
    h.press(Key::Enter);
    h.press(Key::KeyN);
    h.press(Key::ArrowDown);
    assert_eq!(BIOMES[h.ui.selected], Biome::Lanternwood);
    h.press(Key::Escape);
    assert_eq!(h.ui.page, Map);
    assert_eq!(h.game.run.waypoint, Some(Waypoint::Site(CITADEL)));
    assert_eq!(h.game.run.pos, start);
    assert!(!h.game.run.open(CITADEL));
}

#[test]
fn a_second_hunter_can_start_in_another_class_without_touching_slot_one() {
    for replace in [false, true] {
        let mut h = Harness::new();
        h.game.run = Run::stationed(test_world(), Class::Marksman);
        h.game.run.xp = 4217;
        h.ui.campaigns.slots[0].run = Some(h.game.run.clone());
        h.press(Key::ArrowDown);
        h.press(Key::Enter);
        assert_eq!(h.ui.page, Campaigns);
        if !replace {
            h.press(Key::ArrowDown);
        }
        for cancel in [true, false] {
            h.press(if replace { Key::KeyN } else { Key::Enter });
            assert_eq!(h.ui.page, Classes);
            assert_eq!(h.ui.restart.class, None);
            h.press(Key::Digit3);
            if replace {
                h.press(Key::Enter);
                assert_eq!(h.ui.page, Confirm);
            }
            assert_eq!(h.game.run.class(), Class::Marksman);
            assert_eq!(h.game.run.xp, 4217);
            assert!(!h.ui.save_requested && !h.ui.in_game);
            if cancel {
                h.press(Key::Escape);
                assert_eq!(h.ui.page, Campaigns);
                assert_eq!(h.ui.selected, usize::from(!replace));
                assert_eq!(h.ui.campaigns.active, 0);
            } else {
                if replace {
                    h.press(Key::ArrowDown);
                }
                h.press(Key::Enter);
            }
        }
        assert_eq!(h.ui.page, Play);
        assert_eq!(h.ui.campaigns.active, usize::from(!replace));
        assert_eq!(h.game.run.class(), Class::Engineer);
        assert_eq!(h.game.run.xp, 0);
        assert!(h.ui.save_requested);
    }
}

#[test]
fn the_atlas_cannot_skip_the_convoy_and_b_tracks_the_current_order() {
    let w = test_world();
    let mut h = Harness::new();
    h.start();
    assert_eq!(h.game.run.opening, Opening::Truck);
    for phase in [Opening::Truck, Opening::Ambush { fallen: 1 }, Opening::Escort { column: 143. }] {
        h.game.run.opening = phase;
        h.game.run.waypoint = Some(Waypoint::Site(HOME));
        let before = h.game.run.pos;
        h.press(Key::KeyM);
        h.press(Key::KeyF);
        assert_eq!(h.ui.page, Map);
        assert_eq!(h.game.run.pos, before);
        assert_eq!(h.game.run.opening, phase);
        h.press(Key::KeyB);
        assert_eq!(h.ui.page, Play);
        assert_eq!(h.game.run.waypoint, None);
        assert!(h.game.run.guiding_opening());
    }
    h.game.run.opening = Opening::Captain;
    h.game.run.waypoint = Some(Waypoint::Site(HOME));
    h.press(Key::KeyM);
    h.press(Key::KeyF);
    assert_eq!(h.ui.page, Play);
    assert_eq!(h.game.site, Some(HOME));
    for phase in [Opening::Captain, Opening::Supplies, Opening::Broth, Opening::Watch { lit: 2 }, Opening::Rune]
    {
        h.game.run.opening = phase;
        h.game.run.waypoint = Some(Waypoint::Site(1));
        h.press(Key::KeyJ);
        assert_eq!(h.ui.page, Journal);
        h.press(Key::KeyB);
        assert_eq!(h.ui.page, Play);
        assert_eq!(h.game.run.target(), h.game.run.opening_target());
        assert_eq!(h.game.run.waypoint, (phase == Opening::Rune).then_some(Waypoint::ColdStart));
        assert!(h.game.run.valid(w));
    }
}

#[test]
fn hot_rations_preselects_the_free_recipe_and_waits_for_confirmation() {
    let w = test_world();
    let mut h = Harness::new();
    h.at_hearth();
    h.game.run.opening = Opening::Broth;
    h.game.run.herbs = 0;
    h.game.run.meat = 0;
    let pot = SITES[HOME].pos + POT_OFFSET;
    h.game.travel(w, pot + v(1.7, 0.), false);
    h.game.run.yaw = bearing(pot - h.game.run.pos.flat());
    for key in [Key::Escape, Key::Enter] {
        h.game.update_interactions(w, true);
        h.ui.signal(&mut h.game);
        assert_eq!(h.ui.page, Cook);
        assert_eq!(h.ui.selected, BROTH);
        assert_eq!(h.game.run.opening, Opening::Broth);
        h.press(key);
        assert_eq!(h.ui.page, Play);
    }
    assert_eq!(h.game.run.opening, Opening::Guard);
    assert_eq!(h.game.run.stats.meals, 1);
    assert!(h.game.run.valid(w));
}
