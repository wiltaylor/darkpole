//! Town stories advance only at a living speaker or the next soul bell.
//! Physical evidence is independent of the story, so an early rescue,
//! recovered item or kill is still recognised when someone asks about it.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TownQuest {
    pub stage: usize,
    pub accepted: bool,
    /// The town chosen when the last order was accepted stays fixed.
    pub destination: Option<usize>,
    /// Bit zero is the named target. Other bits are the four sentries.
    /// Local identifiers stay stable regardless of veteran reinforcements.
    pub slain: [u8; JOBS],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestState {
    Occupied,
    Offer,
    Underway,
    Return,
    Complete,
}

impl Run {
    pub fn valid_quests(&self, w: &World) -> bool {
        self.quests.iter().enumerate().all(|(n, q)| {
            if q.stage > CHAPTER
                || q.stage == CHAPTER && q.accepted
                || !self.free[town_site(n)] && (q.accepted || q.stage > 0)
            {
                return false;
            }
            match q.destination {
                Some(i) if town_number(i).is_some_and(|m| m != n) => {
                    if !((q.stage == JOBS && q.accepted && !self.free[i])
                        || (q.stage == CHAPTER && self.free[i]))
                    {
                        return false;
                    }
                }
                Some(_) => return false,
                None if q.stage == CHAPTER || q.stage == JOBS && q.accepted => return false,
                None => {}
            }
            (0..JOBS).all(|k| {
                let id = n * JOBS + k;
                let mark = job(id).kind == Errand::Slay;
                q.slain[k] < (1 << (SENTRIES + 1))
                    && (mark || q.slain[k] & 1 == 0)
                    && (k >= q.stage || self.job_done(w, id))
            })
        })
    }
    pub fn quest_count(&self) -> usize {
        self.quests.iter().map(|q| q.stage).sum()
    }
    pub fn job_done(&self, w: &World, id: usize) -> bool {
        self.job_count(w, id) == job(id).kind.count()
    }
    pub fn job_count(&self, w: &World, id: usize) -> usize {
        if job(id).kind == Errand::Slay {
            usize::from(self.quests[id / JOBS].slain[id % JOBS] & 1 == 1)
        } else {
            w.quest_points[id].iter().filter(|p| self.used.contains(p)).count()
        }
    }
    pub fn quest_state(&self, w: &World, n: usize) -> QuestState {
        let q = self.quests[n];
        if !self.free[town_site(n)] {
            QuestState::Occupied
        } else if q.stage == CHAPTER {
            QuestState::Complete
        } else if !q.accepted {
            QuestState::Offer
        } else if q.stage < JOBS && self.job_done(w, n * JOBS + q.stage) {
            QuestState::Return
        } else {
            QuestState::Underway
        }
    }
    pub fn quest_title(&self, n: usize) -> &'static str {
        STORIES[n].jobs.get(self.quests[n].stage).map_or("The next bell", |j| j.title)
    }
    pub fn quest_reward(&self, n: usize) -> (u32, u32) {
        match self.quests[n].stage {
            JOBS => (95, 125),
            CHAPTER => (0, 0),
            k if job(n * JOBS + k).location.underground() => (75, 95),
            _ => (50, 65),
        }
    }
    pub fn next_town(&self, n: usize) -> usize {
        if let Some(dest) = self.quests[n].destination {
            return dest;
        }
        // Prefer the same valley and an order nobody else has issued.
        // The very last community can acknowledge an already free road.
        (1..TOWNS)
            .map(|delta| town_site((n + delta) % TOWNS))
            .filter(|&site| !self.free[site])
            .min_by_key(|&site| {
                let issued = self.quests.iter().any(|q| q.destination == Some(site));
                (issued, SITES[site].region != n / 3)
            })
            .unwrap_or_else(|| town_site((n + 1) % TOWNS))
    }
    pub fn job_goal(&self, w: &World, id: usize) -> String {
        let j = job(id);
        if j.kind == Errand::Sever {
            format!("Break {}   {}/3", j.target, self.job_count(w, id))
        } else {
            format!("{} {}", j.kind.verb(), j.target)
        }
    }
    pub fn quest_goal(&self, w: &World, n: usize) -> String {
        let stage = self.quests[n].stage;
        let speaker = || w.allies[w.speaker(n, stage)].given_name();
        match self.quest_state(w, n) {
            QuestState::Occupied => format!("Liberate {}", SITES[town_site(n)].name),
            QuestState::Complete => "All five quests complete".into(),
            QuestState::Offer => format!("Speak to {}", speaker()),
            QuestState::Return => format!("Return to {}", speaker()),
            QuestState::Underway if stage == JOBS => format!("Liberate {}", SITES[self.next_town(n)].name),
            QuestState::Underway => self.job_goal(w, n * JOBS + stage),
        }
    }
    pub fn giver(&self, w: &World, i: usize) -> Option<usize> {
        let n = town_number(w.allies[i].site)?;
        let q = self.quests[n];
        (self.free[town_site(n)] && q.stage < CHAPTER && w.speaker(n, q.stage) == i).then_some(n)
    }
    pub fn tracking(&self) -> Option<usize> {
        if let Some(Waypoint::Quest(n, _)) = self.waypoint { Some(n) } else { None }
    }
    pub fn active_job(&self, id: usize) -> bool {
        let q = self.quests[id / JOBS];
        q.stage == id % JOBS && q.accepted
    }
}

impl Game {
    pub fn local_quest(&self, w: &World) -> Option<usize> {
        if self.run.waypoint.is_some() || self.motion.mounted || self.motion.gliding {
            return None;
        }
        let n = town_number(self.site?)?;
        matches!(self.run.quest_state(w, n), QuestState::Offer | QuestState::Return).then_some(n)
    }
    /// Unmarked clearings can be explored before their town is freed.
    /// Keep deliberate pins while passing through on the way elsewhere.
    pub fn local_job(&self, w: &World) -> Option<usize> {
        if self.dungeon.is_some() || self.run.waypoint.is_some() || self.motion.gliding {
            return self.dungeon;
        }
        (0..LOCATIONS).find(|&id| {
            let loc = job(id).location;
            !loc.underground()
                && loc.entrance.distance_squared(self.run.pos.flat()) < 24. * 24.
                && !self.run.job_done(w, id)
        })
    }
    /// Keep the overland pin for the atlas while the compass and floor plan
    /// point to the remaining objective, then back out through the arch.
    pub fn field_target(&self, w: &World) -> Vec2 {
        if matches!(self.run.opening, Opening::Ambush { .. })
            && let Some(id) = self.nearest_raider()
        {
            return self.actors[id].pos.flat();
        }
        if let Some(id) = self.local_job(w) {
            if self.run.job_done(w, id) { job(id).location.entrance } else { self.job_target(w, id) }
        } else if let Some(n) = self.local_quest(w) {
            self.quest_target(w, n)
        } else {
            self.run.target()
        }
    }
    pub fn job_target(&self, w: &World, id: usize) -> Vec2 {
        let j = job(id);
        if j.location.underground() && self.dungeon != Some(id) {
            return j.location.entrance;
        }
        if j.kind == Errand::Slay {
            if let Some(a) = self.actors.iter().find(|a| a.group == Group::Detail(id, 0) && a.alive()) {
                return a.pos.flat();
            }
        } else if let Some(p) = w.quest_points[id]
            .iter()
            .filter(|p| !self.run.used.contains(p))
            .map(|&i| w.points[i].pos)
            .min_by(|a, b| a.distance_squared(self.run.pos).total_cmp(&b.distance_squared(self.run.pos)))
        {
            return p.flat();
        }
        j.location.entrance
    }
    pub fn quest_target(&self, w: &World, n: usize) -> Vec2 {
        let stage = self.run.quests[n].stage;
        match self.run.quest_state(w, n) {
            QuestState::Underway if stage == JOBS => SITES[self.run.next_town(n)].pos,
            QuestState::Underway => self.job_target(w, n * JOBS + stage),
            QuestState::Return | QuestState::Offer => w.allies[w.speaker(n, stage)].pos,
            _ => SITES[town_site(n)].pos,
        }
    }
    pub fn pin_quest(&mut self, w: &World, n: usize) {
        self.run.waypoint = Some(match self.run.quest_state(w, n) {
            QuestState::Complete | QuestState::Occupied => Waypoint::Site(town_site(n)),
            _ => Waypoint::Quest(n, self.quest_target(w, n)),
        });
    }
    pub(super) fn scan_quests(&mut self, w: &World) {
        let entered = w.dungeon_at(self.run.pos);
        if self.dungeon != entered {
            self.dungeon = entered;
            if let Some(id) = entered {
                self.announce(
                    job(id).place,
                    format!("DUNGEON     /     {}", SITES[town_site(id / JOBS)].name.to_uppercase()),
                );
            }
        }
        if let Some(n) = self.run.tracking() {
            self.pin_quest(w, n);
        }
        if let Some(Waypoint::Location(id)) = self.run.waypoint {
            let loc = job(id).location;
            if entered == Some(id) || !loc.underground() && w.ground(loc.entrance).distance(self.run.pos) < 16.
            {
                self.run.waypoint = None;
                if self.run.active_job(id) {
                    self.pin_quest(w, id / JOBS);
                }
            }
        }
    }
    /// Called from the conversation, never from the field journal.
    pub fn speak_quest(&mut self, w: &World, n: usize) -> bool {
        if n >= TOWNS || self.run.hp <= 0. || self.motion.air {
            return false;
        }
        let stage = self.run.quests[n].stage;
        let giver = w.speaker(n, stage);
        if self.interaction(w) != Some(Interaction::Talk(giver)) {
            return false;
        }
        match self.run.quest_state(w, n) {
            QuestState::Occupied | QuestState::Complete => return false,
            QuestState::Underway => self.pin_quest(w, n),
            QuestState::Return => {
                let j = job(n * JOBS + stage);
                self.say(w.allies[giver].name, j.thanks);
                self.pay_quest(n);
                self.pin_quest(w, n);
            }
            QuestState::Offer => {
                self.run.quests[n].accepted = true;
                if stage == JOBS {
                    let site = self.run.next_town(n);
                    self.run.quests[n].destination = Some(site);
                    if self.run.free[site] {
                        self.pay_quest(n);
                        self.announce("The next bell", "ALL TWELVE TOWNS ALREADY FREE");
                        self.run.waypoint = None;
                        return true;
                    }
                }
                self.pin_quest(w, n);
                self.announce(self.run.quest_title(n), self.run.quest_goal(w, n).to_uppercase());
                self.cue(Sound::Secret);
            }
        }
        // The King's death clears the roads. Only pursue the surviving
        // detachment if a speaker commissions a hunt for it after dawn.
        if self.run.free[CITADEL] && stage < JOBS {
            for a in &mut self.actors {
                if matches!(a.group, Group::Detail(id, _) if id == n * JOBS + stage) {
                    a.enabled = a.hp > 0. && !a.group.pacified(&self.run);
                }
            }
        }
        self.save_due = true;
        true
    }
    fn pay_quest(&mut self, n: usize) {
        let (scrap, xp) = self.run.quest_reward(n);
        let q = &mut self.run.quests[n];
        q.stage += 1;
        q.accepted = false;
        let label = if q.stage == CHAPTER { "Town story complete" } else { "Quest complete" };
        self.run.scrap += scrap;
        self.xp(xp);
        self.message(format!("{label}    +{scrap} scrap   +{xp} XP"));
        self.cue(Sound::Skill);
        self.save_due = true;
    }
    pub(super) fn quest_bell(&mut self, site: usize) {
        for n in 0..TOWNS {
            let q = self.run.quests[n];
            if q.accepted && q.stage == JOBS && q.destination == Some(site) {
                self.pay_quest(n);
            }
        }
    }
    fn job_progress(&mut self, w: &World, id: usize) {
        let n = id / JOBS;
        if self.run.active_job(id) {
            if self.run.job_done(w, id) {
                let target = self.run.quest_goal(w, n);
                self.announce(
                    job(id).title,
                    format!("{}     /     {}", target.to_uppercase(), SITES[town_site(n)].name.to_uppercase()),
                );
                self.cue(Sound::Secret);
            }
            if self.run.tracking() == Some(n) || self.run.waypoint.is_none() {
                self.pin_quest(w, n);
            }
        } else {
            self.message(format!("{}    /    {}", job(id).title, SITES[town_site(n)].name));
        }
        self.save_due = true;
    }
    pub(super) fn quest_kill(&mut self, w: &World, id: usize, member: usize) {
        self.run.quests[id / JOBS].slain[id % JOBS] |= 1 << member;
        self.save_due = true;
        if member == 0 {
            self.message(format!("{} slain", job(id).target));
            self.job_progress(w, id);
        }
    }
    pub(super) fn take_quest_point(&mut self, w: &World, index: usize) {
        let pt = w.points[index];
        let PointKind::Quest(id) = pt.kind else {
            return;
        };
        if !self.run.used.insert(index) {
            return;
        }
        let j = job(id);
        self.cue(Sound::Pickup);
        match j.kind {
            Errand::Sever => {
                self.burst(pt.pos + Vec3::Y * 1.42, vec3(5., 0.18, 0.1), 40, 0.1, 7.);
                self.sound(Sound::Bell, pt.pos);
                self.message(self.run.job_goal(w, id));
            }
            Errand::Recover => self.message(format!("Recovered {}", j.target)),
            Errand::Rescue => {
                self.release(w, id, pt.pos);
                self.message(format!("{} freed    /    {}", j.target, SITES[town_site(id / JOBS)].name));
                self.burst(pt.pos + Vec3::Y, vec3(0.26, 1.4, 1.), 13, 0.05, 1.4);
            }
            Errand::Slay => unreachable!("a named target is an actor"),
        }
        self.job_progress(w, id);
    }
}
