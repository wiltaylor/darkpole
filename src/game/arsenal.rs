//! All firing, economy, menu comparisons and first-person models read this catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Rifle,
    Pistol,
    Scatter,
    Bow,
    Smg,
    Revolver,
    Long,
    Auto,
    Heavy,
    Launcher,
    Crossbow,
    Frost,
    Fire,
    Arc,
}
#[derive(Clone, Copy)]
pub struct Weapon {
    pub name: &'static str,
    pub class: &'static str,
    pub text: &'static str,
    pub style: Style,
    pub kit: super::Kit,
    pub damage: f32,
    pub pellets: usize,
    pub delay: f32,
    pub mag: u16,
    pub reserve: u16,
    pub load: f32,
    pub spread: f32,
    pub kick: f32,
    pub zoom: f32,
    pub price: u32,
}
use Style::*;
pub const WEAPON_COUNT: usize = 14;
pub const FIRST_RELIC: usize = 10;
/// The first four weapons are issued. The wardens guard everything after the shop stock.
pub const SHOP_GUNS: std::ops::Range<usize> = 4..FIRST_RELIC;

macro_rules! gun {
    ($name:literal,$class:literal,$text:literal,$style:ident,$damage:literal,$pellets:literal,$rate:literal,$mag:literal,$reserve:literal,$reload:literal,$spread:literal,$kick:literal,$zoom:literal,$price:literal) => {
        Weapon {
            kit: super::Kit::Standard,
            name: $name,
            class: $class,
            text: $text,
            style: $style,
            damage: $damage,
            pellets: $pellets,
            delay: $rate,
            mag: $mag,
            reserve: $reserve,
            load: $reload,
            spread: $spread,
            kick: $kick,
            zoom: $zoom,
            price: $price,
        }
    };
}
pub const WEAPONS: [Weapon; WEAPON_COUNT] = [
    gun!(
        "Vigil",
        "Service rifle",
        "A reliable automatic rifle from the last armoury of the living.",
        Rifle,
        30.,
        1,
        0.113,
        30,
        180,
        1.73,
        0.017,
        0.011,
        1.49,
        0
    ),
    gun!(
        "Mercy",
        "Silenced pistol",
        "A quiet sidearm. No alert beyond a few paces. Unlimited spare rounds.",
        Pistol,
        42.,
        1,
        0.216,
        12,
        96,
        1.24,
        0.014,
        0.013,
        1.35,
        0
    ),
    gun!(
        "Undertaker",
        "Pump shotgun",
        "Eight iron pellets in a wide cone. Devastating at the chapel door.",
        Scatter,
        21.,
        8,
        0.76,
        7,
        56,
        2.14,
        0.091,
        0.067,
        1.2,
        0
    ),
    gun!(
        "Yew",
        "Hunting bow",
        "Silent, recoverable arrows. An instant kill against most game.",
        Bow,
        116.,
        1,
        0.85,
        1,
        36,
        0.48,
        0.003,
        0.009,
        2.1,
        0
    ),
    gun!(
        "Icicle",
        "Machine pistol",
        "A short, brutal burst of winter. Full auto at very close range.",
        Smg,
        21.,
        1,
        0.063,
        40,
        240,
        1.51,
        0.027,
        0.008,
        1.25,
        85
    ),
    gun!(
        "Hangman",
        "Heavy revolver",
        "Hand-cast silver slugs. Twice the stopping power of the Mercy.",
        Revolver,
        92.,
        1,
        0.382,
        6,
        66,
        1.91,
        0.012,
        0.048,
        1.68,
        110
    ),
    gun!(
        "Black Glass",
        "Sniper rifle",
        "A long optic and match rounds. Aim for the skull through the snow.",
        Long,
        195.,
        1,
        1.08,
        5,
        45,
        2.28,
        0.033,
        0.071,
        5.4,
        155
    ),
    gun!(
        "Knell",
        "Auto shotgun",
        "A drum of buckshot for clearing streets. Hold the trigger.",
        Auto,
        15.,
        9,
        0.286,
        12,
        84,
        2.47,
        0.081,
        0.045,
        1.22,
        190
    ),
    gun!(
        "Furnace",
        "Belt-fed machine gun",
        "A hundred rounds on a belt. Crouch and aim to steady its weight.",
        Heavy,
        36.,
        1,
        0.092,
        100,
        400,
        3.94,
        0.036,
        0.016,
        1.37,
        245
    ),
    gun!(
        "Saint's Ruin",
        "Rocket launcher",
        "Explosive shells shatter tight formations. Keep clear of the blast.",
        Launcher,
        309.,
        1,
        1.25,
        1,
        15,
        1.95,
        0.007,
        0.053,
        1.69,
        290
    ),
    gun!(
        "Hartpiercer",
        "Repeating crossbow",
        "Garran's silent hunter. Bolts pass through several foes in a line.",
        Crossbow,
        126.,
        1,
        0.405,
        7,
        63,
        1.87,
        0.007,
        0.014,
        2.75,
        0
    ),
    gun!(
        "Winterbite",
        "Rime carbine",
        "Mother Rime's cold. Automatic rounds freeze the dead in their tracks.",
        Frost,
        38.,
        1,
        0.126,
        32,
        192,
        1.85,
        0.016,
        0.012,
        1.96,
        0
    ),
    gun!(
        "Brimstone",
        "Incendiary shotgun",
        "Voss's answer to the cold. Pellets ignite the survivors.",
        Fire,
        24.,
        9,
        0.587,
        9,
        72,
        2.14,
        0.069,
        0.053,
        1.24,
        0
    ),
    gun!(
        "Last Rites",
        "Arc rifle",
        "The Bishop's wrath leaps between nearby targets on impact.",
        Arc,
        83.,
        1,
        0.29,
        17,
        119,
        1.86,
        0.013,
        0.02,
        2.2,
        0
    ),
];
impl Weapon {
    pub fn quiet(&self) -> bool {
        self.kit == super::Kit::Hush || matches!(self.style, Pistol | Bow | Crossbow)
    }
    pub fn automatic(&self) -> bool {
        matches!(self.style, Rifle | Smg | Auto | Heavy | Frost | Arc)
    }
    pub fn scoped(&self) -> bool {
        self.kit == super::Kit::Lens || matches!(self.style, Long | Crossbow)
    }
    pub fn range(&self) -> f32 {
        match self.style {
            Scatter | Fire | Auto => 67.,
            Bow => 155.,
            Long => super::SIGHT_RANGE,
            _ => 312.,
        }
    }
    pub fn recoil(&self) -> f32 {
        self.kick * 22.
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Skill {
    FastHands,
    Rifleman,
    Deadeye,
    Bandolier,
    Executioner,
    Runner,
    Toughness,
    Medicine,
    Grit,
    SecondWind,
    Tracker,
    Butcher,
    Prowler,
    Saboteur,
    Ghost,
}
pub const SKILL_COUNT: usize = 15;
pub const BRANCHES: [&str; 3] = ["Marksman", "Survivor", "Stalker"];
pub struct Talent {
    pub name: &'static str,
    pub text: &'static str,
}
const fn skill(name: &'static str, text: &'static str) -> Talent {
    Talent { name, text }
}
pub const TALENTS: [Talent; SKILL_COUNT] = [
    skill("Quick hands", "Reload all weapons 32% faster."),
    skill("Tempered steel", "Deal 20% more weapon damage."),
    skill("Deadeye", "Headshots deal three times damage."),
    skill("Bandolier", "Carry 50% more spare ammunition."),
    skill("Executioner", "Deal 40% more damage to bosses."),
    skill("Windrunner", "Sprint faster and spend half stamina."),
    skill("Iron lungs", "Raise maximum health by 35."),
    skill("Field surgeon", "Medkits heal 90 and carry limit is 8."),
    skill("Black plate", "Reduce all damage taken by 24%."),
    skill("Second wind", "Recover to full health out of combat."),
    skill("Blood trail", "Mark game, herbs and relics within 90 m."),
    skill("Tanner", "Double meat and hides from all hunts."),
    skill("Soft boots", "Crouch faster and halve detection range."),
    skill("Sapper", "Wider blasts and double grenade capacity."),
    skill("Phantom", "Double damage on unaware targets."),
];
#[derive(Clone, Copy)]
pub struct Recipe {
    pub name: &'static str,
    pub effect: &'static str,
    pub meat: u32,
    pub herbs: u32,
}
pub const RECIPES: [Recipe; 5] = [
    Recipe { name: "Seared venison", effect: "Restore 65 health and pack one medkit.", meat: 1, herbs: 0 },
    Recipe { name: "Ember tea", effect: "Endless sprint for six minutes.", meat: 0, herbs: 2 },
    Recipe {
        name: "Hunters' broth",
        effect: "Heal fully and gain 40 health for eight minutes.",
        meat: 2,
        herbs: 1,
    },
    Recipe { name: "Berserker stew", effect: "Deal 30% more damage for five minutes.", meat: 3, herbs: 2 },
    Recipe { name: "Redwort poultice", effect: "Pack two medkits for the road.", meat: 0, herbs: 3 },
];
