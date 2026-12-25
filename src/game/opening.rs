//! The southern convoy, and the first four assignments at Last Hearth.
//! A single saved phase drives the actors, interactions and field orders.
use super::*;
use serde::{Deserialize, Serialize};

mod convoy;
pub use convoy::*;

#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Opening {
    /// Existing saves and veteran runs start with access to Rune.
    #[default]
    Stationed,
    Truck,
    Ambush {
        fallen: u8,
    },
    Escort {
        column: f32,
    },
    Captain,
    Supplies,
    Medic,
    Cook,
    Broth,
    Guard,
    Watch {
        lit: u8,
    },
    Rune,
}

pub const CREW: [&str; 2] = ["Birke", "Halvor"];
pub const BROTH: usize = 2;
pub const ORDERS: [&str; 5] =
    ["The Last Convoy", "Field Dressings", "Hot Rations", "First Watch", "Cold Start"];
const WAGES: u32 = 10;
const JOB_XP: u32 = 25;
const MUSTER: f32 = 17.;
const CONVOY_END: f32 = 209.;

impl Opening {
    pub fn convoy(self) -> bool {
        matches!(self, Self::Truck | Self::Ambush { .. } | Self::Escort { .. })
    }

    pub fn rune_ready(self) -> bool {
        matches!(self, Self::Rune | Self::Stationed)
    }

    pub fn order(self) -> usize {
        match self {
            Self::Truck | Self::Ambush { .. } | Self::Escort { .. } => 0,
            Self::Captain | Self::Supplies | Self::Medic => 1,
            Self::Cook | Self::Broth => 2,
            Self::Guard | Self::Watch { .. } => 3,
            Self::Rune | Self::Stationed => 4,
        }
    }

    pub fn title(self) -> &'static str {
        ORDERS[self.order()]
    }

    pub fn goal(self) -> &'static str {
        match self {
            Self::Truck => "Ride to Last Hearth",
            Self::Ambush { .. } => "Repel the ambush",
            Self::Escort { .. } => "Escort both elves to the south gate",
            Self::Captain => "Report to Captain Yrsa",
            Self::Supplies => "Open the green supply chest",
            Self::Medic => "Take the dressings to Birke",
            Self::Cook => "Ask Edda for rations",
            Self::Broth => "Cook Hunters' broth at Edda's fire",
            Self::Guard => "Speak to Halvor",
            Self::Watch { lit: 0 } => "Light both watch fires",
            Self::Watch { .. } => "Light the last watch fire",
            Self::Rune | Self::Stationed => "Speak to Rune",
        }
    }

    pub fn fire_lit(self, id: usize) -> bool {
        self.rune_ready() || matches!(self, Self::Watch { lit } if lit & (1 << id) != 0)
    }

    pub fn speaker(self, ally: &Ally) -> bool {
        let at = match self {
            Self::Captain => CAPTAIN_OFFSET,
            Self::Cook => COOK_OFFSET,
            _ => return false,
        };
        ally.site == HOME && ally.pos.distance_squared(SITES[HOME].pos + at) < 0.01
    }

    pub fn crew_task(self, id: usize) -> bool {
        matches!((self, id), (Self::Medic, 0) | (Self::Guard, 1))
    }

    // Both elves follow a surveyed lane that fits inside the gate. Their
    // stagger closes as they reach their separate posts in the courtyard.
    pub fn crew_offset(self, id: usize) -> Vec2 {
        let at = match self {
            Self::Escort { column } => column,
            Self::Truck | Self::Ambush { .. } => CONVOY_END,
            _ => MUSTER,
        };
        let file = smooth(MUSTER, MUSTER + 10., at);
        let side = if id == 0 { -1. } else { 1. };
        let spread = smooth(CONVOY_END - 9., CONVOY_END, at);
        let x = mix(2.52, 1.56, file) + spread * if id == 0 { 0.61 } else { 2.16 };
        let ahead = if id == 0 { 0.65 - spread * 2.25 } else { 4.65 };
        vec2(side * x, at - file * ahead)
    }
}

impl Run {
    pub(super) fn valid_opening(&self) -> bool {
        if !self.opening.rune_ready() && self.cold_start != ColdStart::Available {
            return false;
        }
        match self.opening {
            Opening::Truck => self.seconds < DISEMBARK,
            Opening::Ambush { fallen } => fallen < ALL_RAIDERS,
            Opening::Escort { column } => (MUSTER..=CONVOY_END).contains(&column),
            Opening::Watch { lit } => lit < 3,
            _ => true,
        }
    }

    pub fn on_orders(&self) -> bool {
        self.opening != Opening::Stationed && !self.cold_start.complete()
    }

    pub fn guiding_opening(&self) -> bool {
        self.opening.convoy() || self.on_orders() && matches!(self.waypoint, None | Some(Waypoint::ColdStart))
    }

    pub fn order_goal(&self) -> &'static str {
        match self.opening {
            Opening::Rune | Opening::Stationed => self.cold_start.goal(),
            Opening::Escort { .. } if self.pos.z - SITES[HOME].pos.y <= 59. => "Reach the courtyard together",
            _ => self.opening.goal(),
        }
    }

    pub fn crew_meal(&self, id: usize) -> bool {
        id == BROTH
            && self.opening == Opening::Broth
            && self.pos.flat().distance_squared(SITES[HOME].pos + POT_OFFSET) < 16.
    }

    pub fn watch_target(&self) -> usize {
        let p = self.pos.flat() - SITES[HOME].pos;
        if self.opening.fire_lit(0)
            || !self.opening.fire_lit(1)
                && p.distance_squared(WATCH_FIRES[1]) < p.distance_squared(WATCH_FIRES[0])
        {
            1
        } else {
            0
        }
    }

    pub fn opening_target(&self) -> Vec2 {
        use Opening::*;
        let home = SITES[HOME].pos;
        home + match self.opening {
            Truck => vec2(0., 47.),
            Ambush { .. } => vec2(0., CONVOY_END),
            Escort { column } => {
                let p = self.pos.flat() - home;
                if self.convoy_warning().is_some() {
                    vec2(0., column)
                } else if p.y > 59. {
                    vec2(0., 47.)
                } else {
                    vec2(0., MUSTER)
                }
            }
            Captain => CAPTAIN_OFFSET,
            Supplies => SUPPLIES_OFFSET,
            Medic => self.opening.crew_offset(0),
            Cook => COOK_OFFSET,
            Broth => POT_OFFSET,
            Guard => self.opening.crew_offset(1),
            Watch { .. } => WATCH_FIRES[self.watch_target()],
            Stationed | Rune => return self.cold_start.target(),
        }
    }
}

impl Game {
    fn next_order(&mut self, next: Opening) {
        let last = self.run.opening;
        self.run.opening = next;
        self.run.waypoint = (next == Opening::Rune).then_some(Waypoint::ColdStart);
        self.save_due = true;
        if last.order() != next.order() {
            self.run.scrap += WAGES;
            self.xp(JOB_XP);
            if last.convoy() {
                // Arrival already brings up the Last Hearth banner.
                self.message(format!("{}    /    +{JOB_XP} XP    /    +{WAGES} scrap", last.title()));
            } else {
                self.announce(
                    last.title(),
                    format!("COMPLETE     /     +{JOB_XP} XP     /     +{WAGES} SCRAP"),
                );
            }
            self.cue(Sound::Secret);
        } else {
            self.cue(Sound::Pickup);
        }
    }

    pub(super) fn start_order(&mut self, w: &World) {
        match self.run.opening {
            Opening::Captain => {
                // Credit a hunter who opened the city's chest on arrival.
                let at = SITES[HOME].pos + SUPPLIES_OFFSET;
                let taken = w.near_points(at, 1.).any(|(id, pt)| {
                    pt.kind == PointKind::Cache
                        && pt.pos.flat().distance_squared(at) < 0.01
                        && self.run.used.contains(&id)
                });
                self.next_order(if taken { Opening::Medic } else { Opening::Supplies });
                self.say("Yrsa  /  Captain", if taken {
                    "You've got the dressings. Give them to Birke before her hands freeze."
                } else {
                    "Just three of you? Take the dressings from the green chest by the market. Birke needs them now."
                });
            }
            Opening::Cook => {
                self.next_order(Opening::Broth);
                self.say("Edda  /  Cook", "I saved the last meat for your truck. Stir up some Hunters' broth at my fire. Eat with them.");
            }
            _ => (),
        }
    }

    pub(super) fn take_dressings(&mut self, at: Vec2) {
        if self.run.opening == Opening::Supplies && at.distance_squared(self.run.opening_target()) < 0.01 {
            self.next_order(Opening::Medic);
            self.message("Field dressings    /    Return to Birke");
        }
    }

    pub(super) fn speak_crew(&mut self, id: usize) {
        match (id, self.run.opening) {
            (0, Opening::Medic) => {
                self.next_order(Opening::Cook);
                self.say("Birke  /  Medic", "That'll hold. Halvor hasn't eaten since the river. Ask Edda by the fire if she can spare a pot.");
            }
            (1, Opening::Guard) => {
                self.next_order(Opening::Watch { lit: 0 });
                self.say("Halvor  /  Rifleman", "Two watch fires went dark on the north street. Light both. Rune won't send anyone out blind.");
            }
            (0, _) => self.say(
                "Birke  /  Medic",
                "They put the names of the dead on the wall. I used to know every one.",
            ),
            _ => self.say("Halvor  /  Rifleman", "I kept the driver's gloves. His boy's on the north wall."),
        }
    }

    pub fn prepare_meal(&mut self, id: usize) -> bool {
        let shared = self.run.crew_meal(id);
        if !self.run.cook(id) {
            return false;
        }
        self.cue(Sound::Heal);
        self.save_due = true;
        if shared {
            self.next_order(Opening::Guard);
            self.say(
                "Edda  /  Cook",
                "Three bowls, three spoons. Take yours while it's hot. Halvor wants a word.",
            );
        }
        true
    }

    pub(super) fn light_watch(&mut self, w: &World, id: usize) {
        let Opening::Watch { lit } = self.run.opening else { return };
        if self.run.opening.fire_lit(id) {
            return;
        }
        let lit = lit | (1 << id);
        let p = w.ground(SITES[HOME].pos + WATCH_FIRES[id]) + Vec3::Y * 1.47;
        self.burst(p, vec3(4.5, 1.31, 0.21), 32, 0.081, 3.6);
        if lit == 3 {
            self.next_order(Opening::Rune);
            self.say("Halvor  /  Rifleman", "There. You can see the road again. Rune's by the forge. Ask him about a machine for Briar's End.");
        } else {
            self.next_order(Opening::Watch { lit });
            self.message("First Watch    /    1 of 2 fires lit");
        }
    }
}
