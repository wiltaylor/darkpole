//! Each row belongs to one hearth. Keep this order stable, the journal and
//! saves use the same town numbers as letters and captive scouts.
use super::dungeons::{dungeon, field};
use super::{Location, TOWNS};

pub const JOBS: usize = 4;
pub const CHAPTER: usize = JOBS + 1;
pub const LOCATIONS: usize = TOWNS * JOBS;

pub const fn town_site(n: usize) -> usize {
    1 + 4 * (n / 3) + n % 3
}

pub const fn town_number(site: usize) -> Option<usize> {
    if site > 0 && site <= 16 && !site.is_multiple_of(4) { Some(3 * (site / 4) + site % 4 - 1) } else { None }
}

pub fn job(id: usize) -> &'static Job {
    &STORIES[id / JOBS].jobs[id % JOBS]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Errand {
    Recover,
    Rescue,
    Slay,
    Sever,
}
use Errand::*;
impl Errand {
    pub fn verb(self) -> &'static str {
        match self {
            Recover => "Recover",
            Rescue => "Free",
            Slay => "Slay",
            Sever => "Break",
        }
    }
    pub const fn count(self) -> usize {
        if matches!(self, Sever) { 3 } else { 1 }
    }
}

pub struct Job {
    pub location: Location,
    pub place: &'static str,
    pub title: &'static str,
    pub kind: Errand,
    pub target: &'static str,
    pub request: &'static str,
    pub thanks: &'static str,
}

const fn order(
    location: Location,
    place: &'static str,
    title: &'static str,
    kind: Errand,
    target: &'static str,
    request: &'static str,
    thanks: &'static str,
) -> Job {
    Job { location, place, title, kind, target, request, thanks }
}

pub struct Story {
    pub contact: &'static str,
    pub line: &'static str,
    pub jobs: [Job; JOBS],
    pub homecoming: &'static str,
    pub rally: &'static str,
}

pub const STORIES: [Story; TOWNS] = [
    Story {
        contact: "Torvi  /  Millwright",
        line: "The millwheel stops when the dead come near. A better watchman than any of us.",
        jobs: [
            order(
                dungeon(-272, 2088, 0, 0),
                "Sawtooth Vault",
                "The last shift",
                Recover,
                "the mill ledger",
                "I can name the men who went below. I can't name the things that came up. Bring me the ledger before the King calls the roll again.",
                "Hal signed out. See the little cross by his name? His sister can stop waiting at the gate.",
            ),
            order(
                field(-96, 1568, 3),
                "Splinter Yard",
                "A voice in the logs",
                Rescue,
                "Bera",
                "Bera's been knocking out the watch code on a hollow trunk. The dead are stacking her wood for a pyre. Cut her loose.",
                "She came back with an axe on each shoulder. By dawn we'll have a gate.",
            ),
            order(
                dungeon(-256, 1404, 2, 1),
                "Redroot Mine",
                "Teeth in the dark",
                Slay,
                "Kroll the Splitter",
                "A saw still turns in Redroot. Kroll feeds it a finger for every plank we take. Go down there and put him under the teeth.",
                "Listen. For the first time in nine winters I can hear the wind in the rafters.",
            ),
            order(
                field(-596, 2168, 2),
                "Carrion Rise",
                "Sap and marrow",
                Sever,
                "sap fetters",
                "The King's men drove three fetters through the roots. Break all three before the forest marches on our town.",
                "The pines are bleeding amber again. Siv has a road for you.",
            ),
        ],
        homecoming: "I tapped the watch code all night. Now when I knock on a door someone knocks back.",
        rally: "We've sawn enough boards for a bridge. Give us someone alive to meet us on the other side.",
    },
    Story {
        contact: "Eydis  /  Trapper",
        line: "I used to set my traps for wolves. Now I set them for the men who wear their skins.",
        jobs: [
            order(
                field(-1552, 2544, 2),
                "Hide Rack Hill",
                "A coat of faces",
                Slay,
                "The Flayer",
                "I taught the Flayer to skin a wolf. I never taught him what he does now. End his trade.",
                "I know the stitches in that coat. I'll see every scrap buried with its own.",
            ),
            order(
                dungeon(-1040, 2532, 3, 2),
                "Kennel Deep",
                "The whistler",
                Rescue,
                "Odd",
                "Odd can call a hound off a fresh kill. They dragged him into the kennels to teach the dead that trick. Bring him out.",
                "The old fool whistled all the way home. Half our pack came with him.",
            ),
            order(
                field(-1828, 2416, 2),
                "The Gallows Run",
                "Winter fat",
                Recover,
                "the tallow seal",
                "Our vats are cold. The King's tax man took the seal that opens the tallow stores. Find it at his last stop.",
                "A dozen lamps from a single vat. Nobody sleeps in the dark tonight.",
            ),
            order(
                dungeon(-1000, 2148, 3, 3),
                "The Skin Pits",
                "Unmake the pack",
                Sever,
                "hound binds",
                "They chain dead hounds to three iron binds down in the pits. Break the binds and their spirits can run free.",
                "I counted seven sets of tracks leaving the pits. None led back.",
            ),
        ],
        homecoming: "The dogs came home before I did. Every one of them. I owe you for that.",
        rally: "Our hunters have found a safe pass. The tracks run both ways. Help us hold the far end.",
    },
    Story {
        contact: "Iri  /  Resin burner",
        line: "Smoke the colour of old blood means the King's wood is burning.",
        jobs: [
            order(
                dungeon(-2228, 1120, 1, 4),
                "The Heartwood",
                "A ring for each year",
                Sever,
                "root nails",
                "Every year the trees grow another ring around the King's nails. Break all three before the bark takes them.",
                "We cut a ring from the oldest pine. There was green under it.",
            ),
            order(
                field(-1732, 1084, 1),
                "Pitchblack Camp",
                "A stolen spark",
                Recover,
                "the pitch box",
                "The last living coals of Hallowpine are locked in a pitch box. Fetch it before the night watch changes.",
                "Still warm. Put your hand here. That's our winter, saved.",
            ),
            order(
                dungeon(-2112, 1548, 0, 5),
                "Moth Chapel",
                "The boy with the map",
                Rescue,
                "Sten",
                "Sten drew the old paths on his sleeves. Now the dead have him under their chapel. Loose his chains before they read the cloth.",
                "He ate the map. Says he remembers every turn.",
            ),
            order(
                field(-1912, 632, 0),
                "The Axe Circle",
                "The stump king",
                Slay,
                "Rauk Wood-Eater",
                "Rauk drove my crew from the cutting circle. Kill him and we'll have enough pitch to burn the dead out of the pass.",
                "The circle belongs to the living. Our torches are yours.",
            ),
        ],
        homecoming: "I've sewn the passes into my coat. This time I'm teaching the other runners where they lead.",
        rally: "There are other hearths under the same black sky. Carry one of our torches to the next.",
    },
    Story {
        contact: "Svala  /  Diver",
        line: "I tied a rope round my waist before my last dive. Something below tied one round my ankle.",
        jobs: [
            order(
                field(948, 2020, 1),
                "Widow's Mooring",
                "The knotted rope",
                Rescue,
                "Skuli",
                "My best rigger is tied to a post above the old mooring. Every knot is his own. Cut him down.",
                "He says the drowned tied him up with his eyes shut. Says they were singing.",
            ),
            order(
                dungeon(420, 1740, 1, 6),
                "Keelgrave",
                "Nine fathoms",
                Recover,
                "the brass plummet",
                "The plummet came up black the day our ships went under. I left it in the keel vault. I want to know what stained it.",
                "Bell metal. There was a foundry under our feet the whole time.",
            ),
            order(
                field(944, 2252, 3),
                "Broken Prow",
                "Unmoor the dead",
                Sever,
                "anchor seals",
                "Three seals hold the fleet to this shore. Break them. I would rather lose the ships than watch them sail for him.",
                "The ice moved. Just an inch, but the prows are pointing home.",
            ),
            order(
                dungeon(556, 1436, 2, 7),
                "The Chainwell",
                "Sink the admiral",
                Slay,
                "Admiral Draug",
                "The admiral fled below when the fleet turned. Follow the chains and make his last command a whisper.",
                "The rope around my ankle fell away. The lake has no master.",
            ),
        ],
        homecoming: "The dead kept tying the same two knots. I've taught the watch how to slip them in the dark.",
        rally: "A fleet needs a second harbour. Clear the way and I'll see our people safely across.",
    },
    Story {
        contact: "Vigdis  /  Brine keeper",
        line: "Keep a pinch of grey salt under your tongue. You'll taste a lie a mile off.",
        jobs: [
            order(
                dungeon(2016, 2424, 3, 8),
                "White Sump",
                "What salt keeps",
                Rescue,
                "Rolf",
                "I heard my husband's cough in the sump. They only take living men down there when the pickling vats run dry. Hurry.",
                "There's frost on his beard and he's asking for soup. It's him.",
            ),
            order(
                field(1852, 2128, 2),
                "The Vat Line",
                "Bitter harvest",
                Sever,
                "brine hearts",
                "Three beating hearts pump brine to the vats. Smash them before the King's men can raise another batch.",
                "The brine's gone still. They'll have to bury their dead like the rest of us.",
            ),
            order(
                dungeon(1496, 2584, 0, 9),
                "The Pale Larder",
                "Salt of the earth",
                Recover,
                "the mother crystal",
                "There was a time our salt kept fish sweet through the long night. Find the first crystal in the old larder. We'll start again.",
                "I remember the taste. Like summer on the tongue.",
            ),
            order(
                field(1284, 2428, 0),
                "Grey Scale House",
                "Short measure",
                Slay,
                "Tollman Nokk",
                "Nokk weighs every traveller against a sack of salt. Nobody has ever been heavy enough. Throw his scales out of balance.",
                "First cart through in years. Half the town came out to touch the wheels.",
            ),
        ],
        homecoming: "My wife burned the last of the salt to get the stink of the sump off me. First good fire I've seen in a year.",
        rally: "A cart full of salt will keep a town alive for a year. Find us a town that can take it.",
    },
    Story {
        contact: "Saga  /  Candle maker",
        line: "The widows light one candle each. I light the ones for the men who had no one.",
        jobs: [
            order(
                field(1364, 452, 0),
                "The Wick Stones",
                "Snuff the stars",
                Sever,
                "corpse lights",
                "Those three lights draw sailors out onto the thin ice. Break their frames and let our candles guide the way again.",
                "I saw a lantern turn towards us just now. Someone saw the change.",
            ),
            order(
                dungeon(1744, 764, 3, 10),
                "Waxen Hollow",
                "The wick thief",
                Slay,
                "Mother Tallow",
                "She weaves hair into wicks in the hollow. I know whose hair it is. Don't bring me her head. Just see it fall.",
                "Every stolen wick burned down at once. The house smells of lavender.",
            ),
            order(
                field(1044, 876, 0),
                "Dead Man's Quay",
                "A single survivor",
                Rescue,
                "Egil",
                "Egil walked in from the ice with a ship's bell on his back. The watch took him at the quay. Give him a second chance.",
                "He left the bell behind. Good man.",
            ),
            order(
                dungeon(1300, 1108, 0, 11),
                "The Sounding Tomb",
                "By his own hand",
                Recover,
                "the last logbook",
                "Find the captain's log in the tomb. I need the names of those who never made it to shore.",
                "Twenty-three names. Hand me that box of wicks.",
            ),
        ],
        homecoming: "They hung the ship's bell down by the quay. I'll pull the rope when the first boat comes in.",
        rally: "Leave one light for those who are lost. Take the others and show the next bell how to burn.",
    },
    Story {
        contact: "Orm  /  Pattern cutter",
        line: "We made tin soldiers before the winter. They were easier to put away.",
        jobs: [
            order(
                dungeon(996, -660, 2, 12),
                "The Tooth Press",
                "A mouth of iron",
                Slay,
                "Jarl Nine-Teeth",
                "Jarl has taken the press below. Every time it strikes, another little jaw opens. Send him through it.",
                "No more teeth. Tomorrow the press will stamp spoons.",
            ),
            order(
                field(848, -176, 2),
                "The Brass Fair",
                "A little soldier",
                Recover,
                "the tin pattern",
                "I hid my first pattern under the stalls at the old fair. Bring it back. I want to remember what my hands could do.",
                "Look at that little hat. I made a hundred like him for my daughter.",
            ),
            order(
                dungeon(1112, -196, 3, 13),
                "The Lower Dies",
                "Hands off the wheel",
                Sever,
                "drive seals",
                "Three seals drive the old presses without steam. Break them before the dies start stamping out soldiers of bone.",
                "The flywheels finally stopped. You can hear the drips in the cooling tanks.",
            ),
            order(
                field(480, -880, 1),
                "Copper Ridge",
                "An honest pair of hands",
                Rescue,
                "Yr",
                "Yr turned her tools on the foreman. His men have her on the ridge, waiting for him to grow a new head. Get her out.",
                "She brought his hammer. I don't think he'll come asking for it.",
            ),
        ],
        homecoming: "I've got my tools back. Leave your bent nails at the forge and I'll make them straight again.",
        rally: "Steel for the living again. Find us a garrison worth arming.",
    },
    Story {
        contact: "Tora  /  Chimney sweep",
        line: "When the smoke blows east I can see the outline of my first house.",
        jobs: [
            order(
                field(2024, -728, 2),
                "Black Rain Yard",
                "Stolen air",
                Recover,
                "the bellows key",
                "The King chained our bellows open. Find the key in the ash yard. My men are coughing up cinders.",
                "There's a patch of clean sky above the chimney. Small as a coin, but it's there.",
            ),
            order(
                dungeon(2488, -892, 3, 14),
                "Cinder Lung",
                "Breath of the hill",
                Sever,
                "smoke valves",
                "The smoke is coming back through the tunnels. Break all three valves before it finds the nursery.",
                "The children saw snow today. One of them asked why it wasn't black.",
            ),
            order(
                field(2472, -1372, 1),
                "The Slag Crown",
                "Paid in ash",
                Slay,
                "Master Varg",
                "Varg worked my shift until he burned up. Now he comes back every night for his wages. Give him his last pay.",
                "I left his share in the tin by the gate. It's still there.",
            ),
            order(
                dungeon(1888, -908, 1, 15),
                "The Soot Cellars",
                "Up the flue",
                Rescue,
                "Neri",
                "Neri went down the flue to find the missing shift. They chained him in the cellars for his trouble. Go in by the stairs.",
                "Even the whites of his eyes were black. He says the stairs are quicker.",
            ),
        ],
        homecoming: "There were six of us on that shift. I light six lamps each morning so nobody forgets.",
        rally: "The wind has changed. Move while the smoke still hides our tracks.",
    },
    Story {
        contact: "Ari  /  Courier",
        line: "Neither snow nor the dead. That used to sound like a joke.",
        jobs: [
            order(
                dungeon(1400, -1908, 0, 16),
                "The Dead Letter Office",
                "Return to sender",
                Recover,
                "the red mailbag",
                "One bag of letters never reached the fire. Find it beneath the sorting room. I promised to deliver every one.",
                "The first is addressed to me. I've been carrying the answer for ten years.",
            ),
            order(
                field(1164, -1932, 0),
                "Sealwax Ford",
                "The wrong address",
                Slay,
                "The Black Courier",
                "A rider in my old coat is delivering death warrants at the ford. I want the route back. He can keep the coat.",
                "The warrants were blank. They were going to take the whole row.",
            ),
            order(
                dungeon(1032, -2540, 2, 17),
                "Ember Archive",
                "The last reader",
                Rescue,
                "Solvi",
                "Solvi knows the names of every child who wrote to the King. His scribes have her under the archive. Loose her bonds.",
                "She's writing the list down, backwards. For every name she crosses out someone wakes up.",
            ),
            order(
                field(1788, -2388, 1),
                "Postman's Pyre",
                "No more letters",
                Sever,
                "wax brands",
                "Three wax brands still feed the furnace. Break them and the King will have to read his own mail.",
                "The fire's out. My bag is full. I haven't felt so light in years.",
            ),
        ],
        homecoming: "I can still tell you every name. Come sit by the fire one night and help me write them down.",
        rally: "I have a sack of letters for a town that can't receive them. Open the road.",
    },
    Story {
        contact: "Kelda  /  Organist",
        line: "There is a pipe in this organ no living breath can fill.",
        jobs: [
            order(
                field(-688, -932, 3),
                "The Empty Stalls",
                "A rest between notes",
                Rescue,
                "Oda",
                "Oda refused to sing the midnight verse. The Bishop left her bound in the stalls. Give her a reason to speak again.",
                "The first sound she made was a laugh. Half the choir joined in.",
            ),
            order(
                dungeon(-500, -404, 0, 18),
                "The Wind Chest",
                "Stop the pipes",
                Sever,
                "organ stops",
                "The pipes draw their breath from three stops in the chest. Break the stops. I can't hold the keys down much longer.",
                "My hands are shaking. I think I'll teach them a dance tune.",
            ),
            order(
                field(-532, -104, 1),
                "The Snow Choir",
                "The missing verse",
                Recover,
                "the torn hymnal",
                "One verse was cut from our hymn the night the King returned. His choirmaster has it out in the snow. Bring it home.",
                "A lullaby. Of course. We forgot how to let the dead sleep.",
            ),
            order(
                dungeon(-924, -924, 2, 19),
                "Cantor's Abyss",
                "The final note",
                Slay,
                "Precentor Kael",
                "Kael can raise a hundred throats with a single note. Find him underneath the choir and close his mouth for good.",
                "I played the lullaby all the way through. Not a single voice from below.",
            ),
        ],
        homecoming: "I sang the dawn verse this morning. Halfway through, the whole square joined in.",
        rally: "Sing if you lose your nerve. Let the living know you're coming.",
    },
    Story {
        contact: "Asdis  /  Rook keeper",
        line: "A black feather in the snow used to mean good news.",
        jobs: [
            order(
                dungeon(-2484, -988, 1, 20),
                "The Lower Roost",
                "A broken wing",
                Rescue,
                "Falk",
                "Falk broke his leg trying to cross the pass. The watch put him in irons below the roost. Bring my runner home.",
                "He'll walk again. Until then he can teach the birds to carry a message.",
            ),
            order(
                field(-1980, -952, 3),
                "Feather Pike",
                "A parliament of one",
                Slay,
                "The Rook Eater",
                "The birds won't come down while that thing is wearing their feathers on the pike. Put it in the snow.",
                "One came back. Just one. Then she called the others.",
            ),
            order(
                dungeon(-2056, -400, 0, 21),
                "The Blind Stair",
                "A watchman's eyes",
                Recover,
                "the watch glass",
                "They buried our watch glass with the old captain. He won't miss it. Find it at the foot of the stair.",
                "I can see a column moving beyond the ridge. Someone else is still fighting.",
            ),
            order(
                field(-2184, -1344, 1),
                "The Crooked Perch",
                "Fly north",
                Sever,
                "flight snares",
                "Three iron snares are dragging my messengers out of the sky. Break them and I'll send word through the pass.",
                "The birds have our orders. Erik has yours.",
            ),
        ],
        homecoming: "That leg will take a while. The rooks can carry my letters until I'm running again.",
        rally: "The rooks have gone ahead of you. Follow them and break the siege.",
    },
    Story {
        contact: "Hedda  /  Gravedigger",
        line: "People here sleep with a shovel by the door. Sometimes the family comes calling.",
        jobs: [
            order(
                field(-1256, -2396, 2),
                "The Name Quarry",
                "Erased in ice",
                Sever,
                "grave stamps",
                "Three stamps cut the names from our stones. Break them before the Bishop can claim our dead as his own.",
                "The letters are coming back through the ice, one stroke at a time.",
            ),
            order(
                dungeon(-1332, -1960, 0, 22),
                "The Chisel Vault",
                "The mason's hand",
                Recover,
                "the ivory chisel",
                "I left my mother's chisel down there when I heard the stones breathing. Get it back for Jorun. She has a name to carve.",
                "Still sharp. One more line of letters and I'll put it in the ground with her.",
            ),
            order(
                field(-1020, -1504, 1),
                "The Last Cairn",
                "A debt in stone",
                Rescue,
                "Helgi",
                "Helgi was hiding the smallest headstones. The watch took him to the cairn to fit him for his own. Free him.",
                "He's setting the stones back in the square. The little ones deserve a place in the sun.",
            ),
            order(
                dungeon(-1580, -2260, 1, 23),
                "Tomb of the Nameless",
                "No more digging",
                Slay,
                "The Sexton",
                "I buried the Sexton seven times. He keeps finding a way out. This time go down there and stay until he stops moving.",
                "The soil settled. I'll plant a tree over him when the ground thaws.",
            ),
        ],
        homecoming: "See the little stones? They have their names back now. I can read them from here.",
        rally: "I've left a space on the stone for a town that stood back up. Bring me its name.",
    },
];
