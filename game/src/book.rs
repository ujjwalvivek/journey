/**--------------------------------------------------------------------------------
 *!  The Listener's book (LORE.md): what is on its pages, and which of them are open.
 *?  A page opens once she has met what is on it, a boss's once he is beaten, and stays open
 *?  for good. The words are those of docs/BOOK.md, where Vivek read and approved them: they
 *?  are changed there first.
 *?  Six parts, a row of the book's left leaf each.
 *--------------------------------------------------------------------------------**/
use crate::animals::Species;
use crate::enemy::EnemyType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaf {
    Tower,
    Hall,
    Shafts,
    Furnaces,
    Casting,
    Pit,
    Ringer,
    Caster,
    Bearer,
    Rigger,
    Stoker,
    Moulder,
    TowerWarden,
    HallWarden,
    ShaftWarden,
    FurnaceWarden,
    Listener,
    Founder,
    Pigeons,
    Mouse,
    Moths,
    Bats,
    Cat,
    Rats,
    Shrines,
    Hammers,
    Ladles,
    GreatBell,
    Tuner,
}

pub struct Entry {
    pub leaf: Leaf,
    pub name: &'static str,
    pub words: &'static str,
}

//? How many of them lie in a row.
pub const ACROSS: usize = 6;

#[rustfmt::skip]
pub const ENTRIES: [Entry; 29] = [
    Entry { leaf: Leaf::Tower, name: "THE BELL TOWER", words: "I can hear the whole city from up here, and nothing from below. Forty bells, and I tuned most of them. The wind plays the small ones when I'm not looking." },
    Entry { leaf: Leaf::Hall, name: "THE TUNING HALL", words: "Rows of bells, mouth up, waiting to be shaved. I sang to one and nine others answered. The whole hall is a little sharp, and nobody down here could have told them." },
    Entry { leaf: Leaf::Shafts, name: "THE CHAIN SHAFTS", words: "It's a long way down. I dropped a nail and counted. I'm still not sure I heard it land." },
    Entry { leaf: Leaf::Furnaces, name: "THE FURNACES", words: "It doesn't roar, up close. It's one low note that never takes a breath. I had to stand a long time before I noticed I was humming it." },
    Entry { leaf: Leaf::Casting, name: "THE CASTING FLOOR", words: "No fire here. They've packed everything in sand to keep it quiet. It works. I can hear my own coat." },
    Entry { leaf: Leaf::Pit, name: "THE PIT", words: "A sound goes down here and doesn't come back. I've tried a few." },
    Entry { leaf: Leaf::Ringer, name: "THE RINGER", words: "He swings a hammer all day and has never heard it land. It rings a little above A. I told him so, and he watched my mouth and nodded." },
    Entry { leaf: Leaf::Caster, name: "THE CASTER", words: "The metal hisses in the ladle until it's ready. Then it goes quiet. She can't hear that, so she watches the colour instead. She's never wrong." },
    Entry { leaf: Leaf::Bearer, name: "THE BEARER", words: "He holds a bell in front of him all day like a door. I knocked on it. He felt that, and laughed. It was the first laugh I'd heard since the stairs." },
    Entry { leaf: Leaf::Rigger, name: "THE RIGGER", words: "Every chain has its own creak. He tells them apart with his palm. I tell them apart by ear. We tried it side by side for an hour and agreed on every one." },
    Entry { leaf: Leaf::Stoker, name: "THE STOKER", words: "She has a stove strapped to her chest, and I can hear it breathe. When she sleeps, the two of them breathe together." },
    Entry { leaf: Leaf::Moulder, name: "THE MOULDER", words: "He raps the mould with a knuckle and feels for hollows. He raps, stops, and waits. I could tell him where they are. He hasn't asked." },
    Entry { leaf: Leaf::TowerWarden, name: "THE TOWER WARDEN", words: "He carries his own bell on a chain. It's one of ours, an old one, with a good long hum. I don't think he knows it has a voice." },
    Entry { leaf: Leaf::HallWarden, name: "THE HALL WARDEN", words: "His bell was never finished. There's a wolf in it, two notes that won't agree. I offered to take a little off the lip. He put his hand over it." },
    Entry { leaf: Leaf::ShaftWarden, name: "THE SHAFT WARDEN", words: "He comes down out of the dark without a sound, apart from the chain. One link is cracked. It ticks. I haven't found a way to tell him." },
    Entry { leaf: Leaf::FurnaceWarden, name: "THE FURNACE WARDEN", words: "He stands in the metal up to his waist. It sings against his armour, high and thin, like a wet finger on glass. I couldn't stay long." },
    Entry { leaf: Leaf::Listener, name: "THE LISTENER", words: "They gave me wraps. I've hung them on a post. They gave me something red for my shoulders, and that I wear. It's quiet here, and I have my forks. I don't need the lamp." },
    Entry { leaf: Leaf::Founder, name: "THE FOUNDER", words: "He put his palm flat on the bronze and looked at me. He has a kind face. He was waiting." },
    Entry { leaf: Leaf::Pigeons, name: "PIGEONS", words: "They go up at the first stroke and come back by the last. Every day, the same stroke. After all these years you'd think they'd stay put." },
    Entry { leaf: Leaf::Mouse, name: "THE MOUSE", words: "It lives in the shavings under the third lathe. When the lathe turns it sits still and lets the floor shake it. I think it likes the low notes." },
    Entry { leaf: Leaf::Moths, name: "MOTHS", words: "They hit the lamp glass all night, the lightest bell there is. It's the only sound in the hall that nobody made." },
    Entry { leaf: Leaf::Bats, name: "BATS", words: "They're loud, if you still have the top of your hearing. I do. They go quiet when the hammers fall and start again in between. They've learned the gap." },
    Entry { leaf: Leaf::Cat, name: "THE CAT", words: "It sleeps through everything. At first I thought it was deaf like the others. Then I said its name from across the room and one ear turned. I won't tell anyone." },
    Entry { leaf: Leaf::Rats, name: "RATS", words: "They run from everyone's boots but mine. I think it's because I don't walk with the hammers any more." },
    Entry { leaf: Leaf::Shrines, name: "THE SHRINES", words: "A small bell in a frame, with a fork under it. Tuners hung them all the way down, to check their ears against. The first one has a dent. I dropped it. It's a shade flat, and I've grown fond of it." },
    Entry { leaf: Leaf::Hammers, name: "THE DROP HAMMERS", words: "You feel them in your teeth before you hear them. They've never been stopped, not once. People here walk in time with them and don't know it. By the second day, so did I." },
    Entry { leaf: Leaf::Ladles, name: "THE LADLES", words: "A bell went in today. Not a broken one. Going into the metal it rang once, very softly, the way they do in warm water. I asked what it was for. They pointed down." },
    Entry { leaf: Leaf::GreatBell, name: "THE GREAT BELL", words: "I was the first to strike it. Once, lightly, where he couldn't see. I've written down what I heard, and taken that page out." },
    Entry { leaf: Leaf::Tuner, name: "THE TUNER", words: "Some nights, between two hammers, I can hear a bell from the top of the tower. Very small, a shade flat. So somebody's up there. They haven't tuned it. I'm glad." },
];

//? Which pages are open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Open(u32);

impl Open {
    pub fn has(self, leaf: Leaf) -> bool {
        self.0 & (1 << leaf as u32) != 0
    }

    pub fn any(self) -> bool {
        self.0 != 0
    }

    //? Returns whether it was shut till now.
    pub fn open(&mut self, leaf: Leaf) -> bool {
        let shut = !self.has(leaf);
        self.0 |= 1 << leaf as u32;
        shut
    }

    pub fn to_text(self) -> String {
        let open = ENTRIES.iter().filter(|e| self.has(e.leaf));
        let names: Vec<_> = open.map(|e| format!("{:?}", e.leaf)).collect();
        names.join(",")
    }

    pub fn from_text(text: &str) -> Self {
        let mut open = Self::default();
        for name in text.split(',') {
            let named = |e: &&Entry| format!("{:?}", e.leaf) == name.trim();
            if let Some(e) = ENTRIES.iter().find(named) {
                open.open(e.leaf);
            }
        }
        open
    }

    //? What somebody must have met who finished so many floors, for a save from before the
    //? book was written.
    pub fn after(floors: u8) -> Self {
        use Leaf::*;
        let met: [&[Leaf]; 6] = [
            &[Tower, Ringer, TowerWarden, Pigeons, Shrines],
            &[Hall, Caster, Bearer, HallWarden, Mouse, Moths],
            &[Shafts, Rigger, ShaftWarden, Bats, Hammers],
            &[Furnaces, Stoker, FurnaceWarden, Cat, Ladles],
            &[Casting, Moulder, Listener, Rats, GreatBell, Tuner],
            &[Pit, Founder],
        ];
        let mut open = Self::default();
        for leaf in met.iter().take(usize::from(floors)).copied().flatten() {
            open.open(*leaf);
        }
        open
    }
}

pub fn place(floor: usize) -> Option<Leaf> {
    ENTRIES[..ACROSS].get(floor).map(|e| e.leaf)
}

//? Whoever has the last fight of a floor.
pub fn boss(floor: usize) -> Option<Leaf> {
    ENTRIES[2 * ACROSS..3 * ACROSS].get(floor).map(|e| e.leaf)
}

pub fn worker(kind: EnemyType) -> Option<Leaf> {
    Some(match kind {
        EnemyType::Ringer => Leaf::Ringer,
        EnemyType::Caster => Leaf::Caster,
        EnemyType::Bearer => Leaf::Bearer,
        EnemyType::Rigger => Leaf::Rigger,
        EnemyType::Stoker => Leaf::Stoker,
        EnemyType::Moulder => Leaf::Moulder,
        _ => return None,
    })
}

pub fn creature(species: Species) -> Leaf {
    match species {
        Species::Pigeon => Leaf::Pigeons,
        Species::Mouse => Leaf::Mouse,
        Species::Moth => Leaf::Moths,
        Species::Bat => Leaf::Bats,
        Species::Cat => Leaf::Cat,
        Species::Rat => Leaf::Rats,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_is_as_it_was_approved() {
        let approved = include_str!("../../docs/BOOK.md");
        for e in &ENTRIES {
            let page = format!("**{}** (", e.name);
            let after = approved.split(&page).nth(1).expect(e.name);
            let words = after.lines().nth(1).expect(e.name);
            assert_eq!(words, e.words, "{}", e.name);
        }
        assert_eq!(approved.matches("\n**").count(), ENTRIES.len());
    }

    #[test]
    fn the_pages_lie_in_order_and_the_save_keeps_them() {
        for (i, e) in ENTRIES.iter().enumerate() {
            assert_eq!(e.leaf as usize, i);
        }
        let mut open = Open::default();
        assert!(!open.any() && open.open(Leaf::Cat) && !open.open(Leaf::Cat));
        open.open(Leaf::Tuner);
        assert_eq!(Open::from_text(&open.to_text()), open);
        assert_eq!(Open::from_text(""), Open::default());
        assert!(ENTRIES.iter().all(|e| Open::after(6).has(e.leaf)));
        assert!(!Open::after(0).any());
    }

    #[test]
    fn who_is_met_has_a_page() {
        assert_eq!(boss(0), Some(Leaf::TowerWarden));
        assert_eq!(boss(5), Some(Leaf::Founder));
        assert_eq!((place(5), place(6)), (Some(Leaf::Pit), None));
        assert_eq!(worker(EnemyType::Moulder), Some(Leaf::Moulder));
    }
}
