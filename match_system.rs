use crate::simulation::{Fighter, FighterState};

pub const STAGE_MIN_X: f32 = -4.5;
pub const STAGE_MAX_X: f32 = 4.5;
pub const FRAMES_PER_SECOND: u32 = 60;
pub const ROUND_SECONDS: u32 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundOutcome {
    Ongoing,
    P1Win,
    P2Win,
    Draw,
}

#[derive(Debug)]
pub struct MatchState {
    pub round: u8,
    pub p1_rounds_won: u8,
    pub p2_rounds_won: u8,
    pub frames_remaining: u32,
}

impl Default for MatchState {
    fn default() -> Self {
        Self::new()
    }
}

impl MatchState {
    pub fn new() -> Self {
        Self {
            round: 1,
            p1_rounds_won: 0,
            p2_rounds_won: 0,
            frames_remaining: ROUND_SECONDS * FRAMES_PER_SECOND,
        }
    }

    pub fn seconds_left(&self) -> u32 {
        (self.frames_remaining + FRAMES_PER_SECOND - 1) / FRAMES_PER_SECOND
    }

    pub fn reset_round(&mut self, p1: &mut Fighter, p2: &mut Fighter) {
        self.round += 1;
        self.frames_remaining = ROUND_SECONDS * FRAMES_PER_SECOND;
        p1.hp = p1.max_hp;
        p2.hp = p2.max_hp;
        p1.x = -1.0;
        p2.x = 1.0;
        p1.z = 0.0;
        p2.z = 0.0;
        p1.state = FighterState::Idle;
        p2.state = FighterState::Idle;
        p1.combo_hits = 0;
        p2.combo_hits = 0;
        p1.bound_used = false;
        p2.bound_used = false;
    }

    pub fn evaluate_round(&mut self, p1: &Fighter, p2: &Fighter) -> RoundOutcome {
        if p1.hp <= 0.0 && p2.hp <= 0.0 {
            return RoundOutcome::Draw;
        }
        if p2.hp <= 0.0 {
            self.p1_rounds_won += 1;
            return RoundOutcome::P1Win;
        }
        if p1.hp <= 0.0 {
            self.p2_rounds_won += 1;
            return RoundOutcome::P2Win;
        }
        if self.frames_remaining == 0 {
            if p1.hp > p2.hp {
                self.p1_rounds_won += 1;
                return RoundOutcome::P1Win;
            } else if p2.hp > p1.hp {
                self.p2_rounds_won += 1;
                return RoundOutcome::P2Win;
            } else {
                return RoundOutcome::Draw;
            }
        }
        RoundOutcome::Ongoing
    }
}

pub fn apply_stage_bounds_and_wall_splat(frame: u64, defender: &mut Fighter) {
    let hit_wall = if defender.x < STAGE_MIN_X {
        defender.x = STAGE_MIN_X;
        true
    } else if defender.x > STAGE_MAX_X {
        defender.x = STAGE_MAX_X;
        true
    } else {
        false
    };

    if hit_wall
        && matches!(
            defender.state,
            FighterState::Hitstun | FighterState::Launched | FighterState::Bound
        )
    {
        defender.stun_remaining += 18;
        println!(
            "F{:03} | WALL SPLAT! {} menabrak dinding arena di x={:.1} (+18f kombo)",
            frame, defender.name, defender.x
        );
    }
}
