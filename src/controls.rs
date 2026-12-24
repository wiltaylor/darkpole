//! Rebindings affect play only. Keep navigation, menu shortcuts, weapon
//! slots and the function keys available regardless of the player's layout.
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use winit::keyboard::KeyCode as Key;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bind {
    Forward,
    Left,
    Back,
    Right,
    Sprint,
    Crouch,
    Jump,
    Use,
    Bait,
    Reload,
    Heal,
    Knife,
    Grenade,
    Scope,
    Scout,
    Distract,
    Beacon,
    Ability,
}
use Bind::*;
pub const BINDS: [Bind; 18] = [
    Forward, Left, Back, Right, Sprint, Crouch, Jump, Use, Bait, Reload, Heal, Knife, Grenade, Scope, Scout,
    Distract, Beacon, Ability,
];
pub const CAPTIONS: [&str; BINDS.len()] = [
    "Move forward",
    "Move left",
    "Move back",
    "Move right",
    "Sprint / boost",
    "Crouch / slide / brake",
    "Jump / glider",
    "Interact / takedown",
    "Hunting bait",
    "Reload",
    "Use medkit",
    "Melee",
    "Grenade",
    "Binoculars",
    "Scout command",
    "Distract / throw stone",
    "Frostguard laser beacon",
    "Class ability",
];
const DEFAULTS: [Key; BINDS.len()] = [
    Key::KeyW,
    Key::KeyA,
    Key::KeyS,
    Key::KeyD,
    Key::ShiftLeft,
    // Ctrl+W closes the tab in most browsers.
    if cfg!(target_arch = "wasm32") { Key::KeyC } else { Key::ControlLeft },
    Key::Space,
    Key::KeyE,
    Key::KeyX,
    Key::KeyR,
    Key::KeyQ,
    Key::KeyF,
    Key::KeyG,
    Key::KeyB,
    Key::KeyT,
    Key::KeyZ,
    Key::KeyL,
    Key::KeyY,
];
const TOKENS: [&str; BINDS.len()] = [
    "{forward}",
    "{left}",
    "{back}",
    "{right}",
    "{sprint}",
    "{crouch}",
    "{jump}",
    "{use}",
    "{bait}",
    "{reload}",
    "{heal}",
    "{knife}",
    "{grenade}",
    "{scope}",
    "{scout}",
    "{distract}",
    "{beacon}",
    "{ability}",
];

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Bindings {
    // Only affects the labels used to explain prompts. The saved physical
    // keys stay available when switching between touch and keyboard.
    #[serde(skip)]
    pub touch: bool,
    #[serde(serialize_with = "write_keys", deserialize_with = "read_keys")]
    keys: [Key; BINDS.len()],
    pub toggle_aim: bool,
    pub toggle_crouch: bool,
    pub toggle_sprint: bool,
}
impl Default for Bindings {
    fn default() -> Self {
        Self { touch: false, keys: DEFAULTS, toggle_aim: false, toggle_crouch: false, toggle_sprint: false }
    }
}
// Store named actions. An 18-key list would otherwise be ambiguous with
// the old layout that had a sled button but no class power.
fn write_keys<S: serde::Serializer>(keys: &[Key; BINDS.len()], s: S) -> Result<S::Ok, S::Error> {
    s.collect_map(TOKENS.into_iter().zip(keys))
}
fn read_keys<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[Key; BINDS.len()], D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Layout {
        Named(std::collections::HashMap<String, Key>),
        Legacy(Vec<Key>),
    }
    let old = Layout::deserialize(d)?;
    let mut saved = match old {
        Layout::Named(keys) => {
            return Ok(std::array::from_fn(|i| keys.get(TOKENS[i]).copied().unwrap_or(DEFAULTS[i])));
        }
        Layout::Legacy(keys) if (15..=19).contains(&keys.len()) => keys,
        Layout::Legacy(_) => return Ok(DEFAULTS),
    };
    // All legacy layouts reserved index 8 for the summonable sled.
    saved.remove(8);
    let spare = |keys: &[Key], preferred: Key| {
        [preferred, Key::KeyL, Key::KeyO, Key::KeyP, Key::Insert, Key::PageUp, Key::PageDown]
            .into_iter()
            .chain(DEFAULTS)
            .find(|k| !keys.contains(k))
            .unwrap_or(preferred)
    };
    if saved.len() == 14 {
        saved.insert(Bait as usize, spare(&saved, Key::KeyX));
    }
    if saved.len() == 15 {
        saved.push(spare(&saved, Key::KeyZ));
    }
    if saved.len() == 16 {
        saved.push(spare(&saved, Key::KeyL));
    }
    if saved.len() == 17 {
        saved.push(spare(&saved, Key::KeyY));
    }
    Ok(saved.try_into().unwrap_or(DEFAULTS))
}
fn canonical(key: Key) -> Key {
    match key {
        Key::ShiftRight => Key::ShiftLeft,
        Key::ControlRight => Key::ControlLeft,
        _ => key,
    }
}
pub fn label(key: Key) -> Option<&'static str> {
    use Key::*;
    Some(match canonical(key) {
        KeyA => "A",
        KeyB => "B",
        KeyC => "C",
        KeyD => "D",
        KeyE => "E",
        KeyF => "F",
        KeyG => "G",
        KeyL => "L",
        KeyN => "N",
        KeyO => "O",
        KeyP => "P",
        KeyQ => "Q",
        KeyR => "R",
        KeyS => "S",
        KeyT => "T",
        KeyU => "U",
        KeyV => "V",
        KeyW => "W",
        KeyX => "X",
        KeyY => "Y",
        KeyZ => "Z",
        Digit0 => "0",
        Digit5 => "5",
        Digit6 => "6",
        Digit7 => "7",
        Digit8 => "8",
        Digit9 => "9",
        Space => "Space",
        ShiftLeft => "Shift",
        ControlLeft => "Ctrl",
        Tab => "Tab",
        CapsLock => "Caps",
        Comma => ",",
        Period => ".",
        Slash => "/",
        Quote => "'",
        Semicolon => ";",
        BracketLeft => "[",
        BracketRight => "]",
        Backslash => "\\",
        Minus => "-",
        Equal => "=",
        Backquote => "`",
        ArrowLeft => "Left",
        ArrowUp => "Up",
        ArrowRight => "Right",
        ArrowDown => "Down",
        Insert => "Ins",
        Home => "Home",
        End => "End",
        PageUp => "PgUp",
        PageDown => "PgDn",
        Delete => "Del",
        Numpad0 => "Num 0",
        Numpad1 => "Num 1",
        Numpad2 => "Num 2",
        Numpad3 => "Num 3",
        Numpad4 => "Num 4",
        Numpad5 => "Num 5",
        Numpad6 => "Num 6",
        Numpad7 => "Num 7",
        Numpad8 => "Num 8",
        Numpad9 => "Num 9",
        NumpadDivide => "Num /",
        NumpadMultiply => "Num *",
        NumpadAdd => "Num +",
        NumpadSubtract => "Num -",
        NumpadDecimal => "Num .",
        Enter => "Enter",
        Backspace => "Back",
        _ => return None,
    })
}
impl Bindings {
    #[cfg(target_arch = "wasm32")]
    pub fn key_for(&self, bind: Bind) -> Key {
        self.keys[bind as usize]
    }
    pub fn sanitize(&mut self) {
        self.keys = self.keys.map(canonical);
        if self.keys.iter().enumerate().any(|(i, k)| label(*k).is_none() || self.keys[..i].contains(k)) {
            self.keys = DEFAULTS;
        }
    }
    pub fn rebind(&mut self, bind: Bind, k: Key) -> bool {
        let k = canonical(k);
        if label(k).is_none() {
            return false;
        }
        if let Some(other) = self.keys.iter().position(|&v| v == k) {
            self.keys.swap(bind as usize, other);
        } else {
            self.keys[bind as usize] = k;
        }
        true
    }
    pub fn name(&self, bind: Bind) -> &'static str {
        if self.touch {
            return [
                "Forward", "Left", "Back", "Right", "Stick up", "Crouch", "Jump", "Use", "Bait", "Reload",
                "Heal", "Knife", "Grenade", "Scan", "Scout", "Stone", "Beacon", "Power",
            ][bind as usize];
        }
        self.key_name(bind)
    }
    pub fn key_name(&self, bind: Bind) -> &'static str {
        label(self.keys[bind as usize]).unwrap_or("?")
    }
    pub fn pool_button(&self) -> &'static str {
        if self.touch { "Pool" } else { self.key_name(Reload) }
    }
    pub fn alt_crouch(&self) -> bool {
        self.keys[Crouch as usize] == Key::ControlLeft && !self.keys.contains(&Key::KeyC)
    }
    pub fn active(&self, bind: Bind, key: impl Fn(Key) -> bool) -> bool {
        let k = self.keys[bind as usize];
        key(k)
            || k == Key::ShiftLeft && key(Key::ShiftRight)
            || k == Key::ControlLeft && key(Key::ControlRight)
            || bind == Crouch && self.alt_crouch() && key(Key::KeyC)
    }
    /// Resolve authored prompts at draw time. Existing dialogue should show
    /// the new keys immediately if the player changes them while paused.
    pub fn explain<'a>(&self, line: &'a str) -> Cow<'a, str> {
        if !line.contains('{') {
            return Cow::Borrowed(line);
        }
        let mut line = line.replace("{look}", if self.touch { "Swipe" } else { "Mouse" });
        if line.contains("{skills}") {
            line = line.replace("{skills}", if self.touch { "Pack / Skills" } else { "K" });
        }
        for (bind, token) in BINDS.into_iter().zip(TOKENS) {
            if line.contains(token) {
                line = line.replace(token, self.name(bind));
            }
        }
        Cow::Owned(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adding_an_action_keeps_the_players_previous_bindings() {
        let mut previous = Bindings::default();
        previous.rebind(Use, Key::KeyZ);
        previous.rebind(Scout, Key::KeyL);
        previous.toggle_sprint = true;
        previous.rebind(Heal, Key::KeyY);
        for n in [15, 16, 17, 18, 19] {
            let mut old = serde_json::to_value(&previous).unwrap();
            let mut keys = previous.keys.to_vec();
            keys.insert(8, Key::KeyV);
            keys.truncate(n.max(16));
            if n == 15 {
                keys.remove(9);
            }
            old["keys"] = serde_json::json!(keys);
            let mut next: Bindings = serde_json::from_value(old).unwrap();
            next.sanitize();
            assert!(next.toggle_sprint);
            assert_eq!(next.name(Use), "Z");
            assert_ne!(next.name(Distract), "Z");
            assert_eq!(next.name(Bait), "X");
            assert_eq!(next.name(Scout), "L");
            assert_ne!(next.name(Beacon), "L");
            assert_eq!(next.name(Heal), "Y");
            assert_ne!(next.name(Ability), "Y");
            assert!(!next.keys.contains(&Key::KeyV));
            let saved = serde_json::to_vec(&next).unwrap();
            assert_eq!(serde_json::from_slice::<Bindings>(&saved).unwrap().keys, next.keys);
        }
    }
}
