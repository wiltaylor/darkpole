use glam::{Vec2, vec2};

pub const HOME: usize = 0;
pub const CAPTAIN_OFFSET: Vec2 = vec2(-2.8, 9.5);
pub const COOK_OFFSET: Vec2 = vec2(-5.9, 3.9);
pub const POT_OFFSET: Vec2 = vec2(-4.2, 5.);
pub const SUPPLIES_OFFSET: Vec2 = vec2(4.6, 7.);
pub const WATCH_FIRES: [Vec2; 2] = [vec2(-3.95, -16.6), vec2(4.05, -17.8)];
pub const LORRY_OFFSET: Vec2 = vec2(-6.54, 206.);
pub const LORRY_YAW: f32 = -0.66;
pub const RUNE_OFFSET: Vec2 = vec2(-1.9, -2.);
pub const WRECK_OFFSET: Vec2 = vec2(-2.5, -82.);
pub const COURIER_HULL: Vec2 = vec2(WRECK_OFFSET.x - 2., WRECK_OFFSET.y);
pub const COURIER_YAW: f32 = 0.52;
pub const CITADEL: usize = 17;
pub const SITE_COUNT: usize = CITADEL + 1;
pub const TOWNS: usize = 12;
pub const SCOUTS: [&str; TOWNS] =
    ["Astrid", "Leif", "Una", "Mikkel", "Runa", "Knut", "Asta", "Folke", "Dag", "Livna", "Finn", "Ylva"];
pub const REGIONS: [&str; 4] = ["Thornwald", "The Pale Mere", "Cinder March", "The White Spine"];
pub const WARDENS: [&str; 4] =
    ["Garran the Huntsman", "Mother Rime", "Voss the Bellfounder", "The Starved Bishop"];
pub const SANTA: &str = "Santa, the Hollow King";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteKind {
    Fortress,
    Town,
    Keep,
    Throne,
}

#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub name: &'static str,
    pub pos: Vec2,
    pub kind: SiteKind,
    pub region: usize,
    pub description: &'static str,
}

impl Site {
    const fn new(
        name: &'static str,
        x: f32,
        z: f32,
        region: usize,
        kind: SiteKind,
        description: &'static str,
    ) -> Self {
        Self { name, pos: vec2(x, z), region, kind, description }
    }
    pub fn radius(&self) -> f32 {
        match self.kind {
            SiteKind::Fortress => 66.,
            SiteKind::Town => 51.,
            SiteKind::Keep => 57.,
            SiteKind::Throne => 77.,
        }
    }
    pub fn boss(&self) -> Option<&'static str> {
        match self.kind {
            SiteKind::Keep => Some(WARDENS[self.region]),
            SiteKind::Throne => Some(SANTA),
            _ => None,
        }
    }
}
use SiteKind::*;
pub const SITES: [Site; SITE_COUNT] = [
    Site::new(
        "Last Hearth",
        0.,
        2160.,
        0,
        Fortress,
        "The last city of the living elves. Its great brazier has burned for nine hundred winters.",
    ),
    Site::new(
        "Briar's End",
        -252.,
        1820.,
        0,
        Town,
        "The old lumber road. The dead still come to the mill for the morning shift.",
    ),
    Site::new(
        "Wolfcross",
        -1320.,
        2450.,
        0,
        Town,
        "Skin houses and drying racks. Hunters here once fed half the Pole.",
    ),
    Site::new(
        "Hallowpine",
        -1990.,
        1100.,
        0,
        Town,
        "A village built from the same black pines that now crowd its streets.",
    ),
    Site::new(
        "The Antler Court",
        -2610.,
        2020.,
        0,
        Keep,
        "Garran wears the skull of the first stag. Keep moving when the antlers drop.",
    ),
    Site::new(
        "Glasswick",
        670.,
        1850.,
        1,
        Town,
        "A frozen harbour. Beneath the ice the fishing fleet still burns.",
    ),
    Site::new("Saltwake", 1770., 2410., 1, Town, "The salt houses preserve the dead for the King's march."),
    Site::new(
        "Widow's Rest",
        1510.,
        740.,
        1,
        Town,
        "There is a candle for each drowned sailor. No one remembers who lights them.",
    ),
    Site::new(
        "Shard Basilica",
        2570.,
        1360.,
        1,
        Keep,
        "Mother Rime sings the lake to pieces. Watch for the places the ice begins to glow.",
    ),
    Site::new(
        "Scoria",
        790.,
        -500.,
        2,
        Town,
        "The engineers turned the toy presses into mills for teeth and bone.",
    ),
    Site::new(
        "Blackflue",
        2290.,
        -900.,
        2,
        Town,
        "The foundry chimneys have painted the snow black for a century.",
    ),
    Site::new(
        "Ashen Row",
        1340.,
        -2180.,
        2,
        Town,
        "A row of hearths fuelled by the last letters sent to the King.",
    ),
    Site::new(
        "Iron Vespers",
        2540.,
        -2480.,
        2,
        Keep,
        "Voss casts the bells that bind the dead. Get clear of his falling embers.",
    ),
    Site::new(
        "Choirfell",
        -710.,
        -600.,
        3,
        Town,
        "Under the chapel, a choir of empty mouths counts the hours to midnight.",
    ),
    Site::new(
        "Rook Pass",
        -2250.,
        -850.,
        3,
        Town,
        "The rooks fled south. The watchmen remained at their posts.",
    ),
    Site::new(
        "Dirge Vale",
        -1170.,
        -2050.,
        3,
        Town,
        "The stonecutters carved names into the ice until they ran out of room.",
    ),
    Site::new(
        "The Ossuary",
        -2430.,
        -2450.,
        3,
        Keep,
        "The Starved Bishop feeds on his congregation. Put his summoned flock to rest.",
    ),
    Site::new(
        "Crown of Midnight",
        0.,
        -1010.,
        3,
        Throne,
        "Santa keeps his stolen heart in the great midnight bell. Break all four seals and end his winter.",
    ),
];
pub fn towns(r: usize) -> std::ops::Range<usize> {
    1 + 4 * r..4 + 4 * r
}
pub fn keep(r: usize) -> usize {
    4 + 4 * r
}
pub fn region(p: Vec2) -> usize {
    match (p.x > 0., p.y < 0.) {
        (false, false) => 0,
        (true, false) => 1,
        (true, true) => 2,
        (false, true) => 3,
    }
}
pub fn closest(p: Vec2, predicate: impl Fn(usize) -> bool) -> usize {
    (0..SITE_COUNT)
        .filter(|i| predicate(*i))
        .min_by(|&a, &b| p.distance_squared(SITES[a].pos).total_cmp(&p.distance_squared(SITES[b].pos)))
        .unwrap_or(HOME)
}
/// Roads connect neighbouring settlements in loops. Their bends are generated once,
/// then used for both the terrain and the player's map.
pub const LINKS: &[(usize, usize)] = &[
    (0, 1),
    (0, 2),
    (0, 6),
    (1, 2),
    (2, 4),
    (4, 3),
    (3, 1),
    (3, 14),
    (1, 13),
    (0, 5),
    (5, 6),
    (5, 7),
    (6, 8),
    (8, 7),
    (7, 10),
    (7, 9),
    (9, 10),
    (10, 12),
    (11, 12),
    (9, 11),
    (11, 17),
    (9, 17),
    (13, 14),
    (14, 16),
    (15, 16),
    (13, 15),
    (15, 17),
    (13, 17),
    (1, 5),
    (9, 13),
    (1, 7),
    (11, 15),
];

/// The person keeping the hearth at each reclaimed town.
pub(super) fn shopkeeper(i: usize) -> (&'static str, &'static str) {
    match i {
        HOME => ("Ivar", "I file their names off the steel. Sometimes the letters grow back."),
        1 => ("Halla", "I still hear the mill at dawn. We took the wheel off yesterday."),
        2 => ("Bodil", "The wolves brought me this coat. It was still buttoned up."),
        3 => ("Gunnar", "Three winters in the pines taught me the worth of a quiet gun."),
        5 => ("Ragna", "Hold a shell to your ear. You can hear the fleet burning."),
        6 => ("Idun", "Wash the salt from your seams. It draws the dead like blood."),
        7 => ("Ketil", "Every sale keeps a candle lit for someone lost at sea."),
        9 => ("Aslak", "I used to stamp little tin soldiers. Now I melt them down for buckles."),
        10 => ("Synn", "All our steel bears the mark of a bell we never meant to cast."),
        11 => ("Ulf", "I keep the children's letters in the lining. The fire has had enough."),
        13 => ("Brynja", "If the choir sings your name, keep walking."),
        14 => ("Einar", "They stood so still the frost took their boots. I kept their rifles."),
        15 => ("Aud", "There is room for one last name in the ice. Make it his."),
        _ => unreachable!("only towns and Last Hearth have shops"),
    }
}

pub fn survivor(i: usize) -> (&'static str, &'static str) {
    match i {
        1 => (
            "Siv  /  Sawyer",
            "Yrsa's brother kept the mill running after he died. I took his boots home. Tell her he can sleep now.",
        ),
        2 => (
            "Olin  /  Tanner",
            "Take hides to the arsenal. The oils keep a rifle working in this cold. Even a hare will do.",
        ),
        3 => (
            "Maren  /  Forester",
            "Garran lowers his crown before he charges. Don't run away from him. Wait for him to commit, then slip to the side.",
        ),
        5 => (
            "Frey  /  Boatwright",
            "Our boats sank where the lake froze. Take your sled across the ice. It goes fast, but turns like a barge.",
        ),
        6 => (
            "Hilde  /  Salter",
            "The bell made us pack the dead in salt. Some of them still had letters to Santa in their pockets.",
        ),
        7 => (
            "Njal  /  Lamplighter",
            "I saw the Mother walk on the water once. When she sang, blue rings formed under the boats. Then the boats were gone.",
        ),
        9 => (
            "Liv  /  Moulder",
            "They wanted a thousand iron teeth by morning. I melted the moulds. Now there'll be iron enough for our guns.",
        ),
        10 => (
            "Arne  /  Stoker",
            "The powder kegs still have fuses. Light one and get clear. A single bullet will set them off, too.",
        ),
        11 => (
            "Gerd  /  Postmaster",
            "Voss made us burn the children's letters to keep his furnace hot. Watch for the red circles when he calls down the sparks.",
        ),
        13 => (
            "Vera  /  Chorister",
            "The Bishop calls back those who died hungry. Every time he sang, another empty place at our table filled itself.",
        ),
        14 => (
            "Erik  /  Watchman",
            "From a lookout you can survey the valley. Leap from the platform, open your wings and let the wind carry you over the patrols.",
        ),
        15 => (
            "Jorun  /  Mason",
            "We carved the King's epitaph before the first frost. I've kept the last line blank for you.",
        ),
        _ => unreachable!("only towns have a keeper of the hearth"),
    }
}
