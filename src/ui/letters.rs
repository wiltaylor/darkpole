//! Each letter is recovered from one specific hall chest. Its collection
//! state is the chest's saved id, so reopening a journal never grants loot.
use super::*;

struct Letter {
    title: &'static str,
    address: &'static str,
    first: &'static str,
    last: &'static str,
    signature: &'static str,
}
const LETTERS: [Letter; TOWNS] = [
    Letter {
        title: "The morning shift",
        address: "Yrsa,",
        first: "You buried me with my good hand folded over the bad one. I could feel you tuck my thumb in. I could hear the mill all the way down.",
        last: "At the first bell we dug ourselves out. At the second they put a saw in my hand. I have the hour between bells to write this. If you see me on the road, please remember which hand shakes.",
        signature: "Your brother, Hal",
    },
    Letter {
        title: "A coat for the hunt",
        address: "For the cutter at Wolfcross,",
        first: "His lordship wants another coat. Use winter hide and leave the neck open to the shoulder. Those antlers came off with the skin last time. He made us sew them back on.",
        last: "Put a bright piece of brass on the chest. The beaters need something to aim at when the dogs turn. They will turn.",
        signature: "Siv, keeper of the hounds",
    },
    Letter {
        title: "The first stag",
        address: "Father,",
        first: "We found the stag you carved in the black pine. The tree has grown around its legs. With snow on its back it looks ready to step out of the wood.",
        last: "Garran marked it for the axe this morning. I took the nameplate from your door and nailed it over his mark. He cannot read, but he remembers who taught him to shoot.",
        signature: "Liv",
    },
    Letter {
        title: "The harbour watch",
        address: "Harbourmaster,",
        first: "Three ships came in on the night tide. The lake has been solid since harvest. We walked a lantern out to meet them and saw their keels cutting the ice from below.",
        last: "Mother Rime was on the foremost deck, wringing water from her hair. I heard my crew singing under my boots.",
        signature: "Mara, master of the Little Gull",
    },
    Letter {
        title: "The weight of salt",
        address: "My love,",
        first: "They paid us a silver piece for each barrel we packed. I did six a day. Then I saw your wedding band in the drain and I sat down in the brine.",
        last: "I have bought all six barrels back. I will open them when the sun comes up.",
        signature: "Egil",
    },
    Letter {
        title: "Keep a light",
        address: "To whoever takes the next watch,",
        first: "There is tallow under the stairs. One wick for every hand lost at sea. If a candle burns blue, take it to the window and say the name on the brass.",
        last: "The little one with no name is mine. Leave it beside the door. I am going out to cut a hole in the lake.",
        signature: "Inga",
    },
    Letter {
        title: "A change of mould",
        address: "Foreman,",
        first: "I kept the mould for the little tin soldier. It was my first good casting and you said I could keep it. I know what Voss pays for old brass.",
        last: "Tonight the presses stamped out three hundred jaws. Each had a little tin soldier standing in the gap where the tongue should go.",
        signature: "Apprentice No. 49",
    },
    Letter {
        title: "A bell without a tongue",
        address: "Ivar,",
        first: "The bellfounder has the King's heart in a jar on his bench. Every hour he takes it out and sets it on the scales. The left pan holds a letter from a child.",
        last: "When the heart weighed less, he poured it into the great bell. It rang before the metal cooled. I have been deaf since. I can still hear it.",
        signature: "Your old master, Frid",
    },
    Letter {
        title: "Returned to sender",
        address: "Dear Santa,",
        first: "I asked for my mam to come home. She came home on Tuesday. She stood in the yard all night with her apron full of snow.",
        last: "I think there has been a mistake. I am sending the wooden horse back too. Please let her lie down again.",
        signature: "Oli",
    },
    Letter {
        title: "The missing voice",
        address: "Choirmaster,",
        first: "We counted forty voices below the chapel. There are thirty-nine names in the book. I closed my mouth during the last verse. My part went on without me.",
        last: "The Bishop smiled and made a fortieth mark in the margin. I can no longer speak above a whisper. Tomorrow I will try to leave the hill.",
        signature: "Ansel, alto",
    },
    Letter {
        title: "Birds of the pass",
        address: "Rune,",
        first: "You were right about the rooks. They knew before we did. The last one flew south with a length of red thread wound round its foot.",
        last: "I tied that thread to a second bird this morning. It came back before dusk with a human tooth knotted into it. Nothing living flies over the Crown now.",
        signature: "Elsa, north tower",
    },
    Letter {
        title: "A stone left blank",
        address: "To the mason who follows me,",
        first: "The King brought me a list of everyone in Last Hearth. I sharpened the chisel while he watched. He said the names aloud and the dead in the valley answered for each of them.",
        last: "I turned the stone over. On the underside I cut one name. It is his own, the one he bore when he was still warm. When I finished, every bell in the valley missed a beat.",
        signature: "Orri",
    },
];

impl Ui {
    pub(super) fn letters(&mut self, c: &mut Canvas, w: &World, g: &Game) {
        let known = |i: usize| g.run.used.contains(&w.letters[i]);
        let count = (0..TOWNS).filter(|&i| known(i)).count();
        c.label(90., 176., "THE LAST POST", 18., GOLD);
        c.right(552., 176., &format!("{count} / {TOWNS} recovered"), 20., SILVER);
        c.edge(90., 201., 461., FAINT);
        for i in 0..TOWNS {
            let town = &SITES[1 + i + i / 3];
            let p = v(90., 212. + i as f32 * 50.);
            let active = self.selected == i;
            if active {
                c.fade(p, v(471., 48.), alpha(WINE, 0.94), alpha(WINE, 0.04), true);
                c.rect(p.x, p.y, 3., 48., GOLD);
            }
            let col = if active {
                IVORY
            } else if known(i) {
                TEAL
            } else {
                GREY
            };
            c.icon(if known(i) { Glyph::Letter } else { Glyph::Lock }, p + v(31., 24.), 12., col);
            c.heading(p.x + 62., p.y + 25., town.name, 21., col);
            c.right(p.x + 444., p.y + 25., &format!("{:02}", i + 1), 18., col);
            self.button(p, v(461., 48.), Action::Choice(i));
        }
        let k = self.selected;
        let site = SITES[1 + k + k / 3];
        let letter = &LETTERS[k];
        let body = 0x2f2219ff;
        let ink = 0x491d1aff;
        let x = 690.;
        c.rect(617., 172., 861., 651., alpha(INK, 0.8));
        c.rect(607., 162., 861., 651., 0xceba94ff);
        c.paper(607., 162., 861., 651., 0xd5bc89bc);
        c.outline(625., 180., 825., 615., alpha(ink, 0.51));
        c.label(
            x,
            231.,
            &format!("{}     /     {}", REGIONS[site.region].to_uppercase(), site.name.to_uppercase()),
            17.,
            ink,
        );
        c.edge(x, 258., 690., alpha(ink, 0.35));
        if known(k) {
            c.heading(x, 306., letter.title, 35., ink);
            c.bold(x, 374., letter.address, 23., body);
            let end = c.wrapped(x, 416., letter.first, 25., 686., body);
            let end = c.wrapped(x, end + 19., letter.last, 25., 686., body);
            c.heading(x, end + 38., letter.signature, 22., ink);
            let p = v(1356., 705.);
            c.disk(p, 41., 0x663026ff);
            c.disk(p - v(1., 2.), 39., 0x932c24ff);
            c.ring(p, 32., 2.1, 0x621919ff);
            c.crest(p, 23., 0xd17045ff);
        } else {
            c.heading(x, 306., "Letter missing", 35., ink);
            c.wrapped(
                x,
                387.,
                "Search the supply chests inside the two halls. Each town has a letter sealed in red wax.",
                25.,
                652.,
                body,
            );
            c.wrapped(
                x,
                533.,
                "Recover all twelve to earn 250 scrap and 240 XP from the postmaster at Last Hearth.",
                23.,
                627.,
                body,
            );
            self.command(c, v(x, 683.), 342., "E", "Mark the hall", Action::LetterPin, true);
        }
        self.command(c, v(358., 843.), 333., "Tab", "Return to contracts", Action::Archive, true);
        c.right(1506., 867., "W / S    Select a letter", 18., SILVER);
    }
}
