use crate::moves::{AttackButton, HitLevel, MoveData};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Neutral,
    Forward,
    Back,
    Down,
    DownForward,
    SidestepUp,
    SidestepDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
    Standing,
    Crouching,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FighterState {
    Idle,
    Sidestepping,
    Attacking,
    Hitstun,
    Blockstun,
    Launched,
    Bound,
    Thrown,
}

#[derive(Debug, Clone, Copy)]
pub struct InputFrame {
    pub frame: u64,
    pub direction: Direction,
    pub attack: Option<AttackButton>,
}

pub struct InputBuffer {
    pub history: VecDeque<InputFrame>,
    pub max_frames: usize,
}

impl InputBuffer {
    pub fn new(max_frames: usize) -> Self {
        Self {
            history: VecDeque::with_capacity(max_frames),
            max_frames,
        }
    }

    pub fn push(&mut self, input: InputFrame) {
        if self.history.len() == self.max_frames {
            self.history.pop_front();
        }
        self.history.push_back(input);
    }

    pub fn check_ewgf(&self) -> bool {
        let items: Vec<&InputFrame> = self.history.iter().collect();
        if items.len() < 4 {
            return false;
        }
        let n = items.len();
        items[n - 4].direction == Direction::Forward
            && items[n - 3].direction == Direction::Neutral
            && items[n - 2].direction == Direction::Down
            && items[n - 1].direction == Direction::DownForward
            && items[n - 1].attack == Some(AttackButton::RightPunch)
    }
}

#[derive(Debug)]
pub struct Fighter {
    pub name: &'static str,
    pub max_hp: f32,
    pub hp: f32,
    pub x: f32,
    pub z: f32,
    pub stance: Stance,
    pub state: FighterState,
    pub state_frame: u32,
    pub stun_remaining: u32,
    pub is_holding_back: bool,
    pub current_move: Option<MoveData>,
    pub has_hit_this_move: bool,
    pub combo_hits: u32,
    pub bound_used: bool,
    pub pending_throw: Option<MoveData>,
    pub last_pressed_attack: Option<AttackButton>,
}

impl Fighter {
    pub fn new(name: &'static str, x: f32, z: f32) -> Self {
        Self {
            name,
            max_hp: 180.0,
            hp: 180.0,
            x,
            z,
            stance: Stance::Standing,
            state: FighterState::Idle,
            state_frame: 0,
            stun_remaining: 0,
            is_holding_back: false,
            current_move: None,
            has_hit_this_move: false,
            combo_hits: 0,
            bound_used: false,
            pending_throw: None,
            last_pressed_attack: None,
        }
    }

    pub fn is_in_rage(&self) -> bool {
        self.hp > 0.0 && self.hp <= (self.max_hp * 0.20)
    }

    pub fn rage_multiplier(&self) -> f32 {
        if self.is_in_rage() { 1.05 } else { 1.0 }
    }

    pub fn combo_scaling(&self) -> f32 {
        match self.combo_hits {
            0 => 1.0,
            1 => 0.70,
            2 => 0.50,
            3 => 0.40,
            _ => 0.30,
        }
    }

    pub fn is_airborne(&self) -> bool {
        matches!(self.state, FighterState::Launched | FighterState::Bound)
    }

    pub fn can_block(&self, hit_level: HitLevel) -> bool {
        if self.state != FighterState::Idle || !self.is_holding_back {
            return false;
        }
        match (self.stance, hit_level) {
            (Stance::Standing, HitLevel::High | HitLevel::Mid) => true,
            (Stance::Crouching, HitLevel::Low | HitLevel::High) => true,
            _ => false,
        }
    }

    pub fn sidestep(&mut self, dir: Direction) {
        if self.state == FighterState::Idle && self.stance == Stance::Standing {
            self.state = FighterState::Sidestepping;
            self.state_frame = 0;
            match dir {
                Direction::SidestepUp => self.z -= 0.35,
                Direction::SidestepDown => self.z += 0.35,
                _ => {}
            }
        }
    }

    pub fn execute_move(&mut self, move_data: MoveData) {
        if matches!(self.state, FighterState::Idle | FighterState::Sidestepping) {
            self.state = FighterState::Attacking;
            self.state_frame = 0;
            self.current_move = Some(move_data);
            self.has_hit_this_move = false;
            println!("[{}] Memulai: {}", self.name, move_data.name);
        }
    }

    pub fn update(&mut self, frame: u64) {
        match self.state {
            FighterState::Idle => {
                self.state_frame += 1;
            }
            FighterState::Sidestepping => {
                self.state_frame += 1;
                if self.state_frame > 14 {
                    self.state = FighterState::Idle;
                    self.state_frame = 0;
                }
            }
            FighterState::Attacking => {
                self.state_frame += 1;
                if let Some(m) = self.current_move {
                    let total = m.startup + m.active + m.recovery;
                    if self.state_frame > total {
                        self.state = FighterState::Idle;
                        self.state_frame = 0;
                        self.current_move = None;
                    }
                }
            }
            FighterState::Thrown => {
                self.state_frame += 1;
                if let Some(throw_move) = self.pending_throw {
                    if self.state_frame <= 15 && self.last_pressed_attack == throw_move.break_button {
                        println!(
                            "F{:03} | {} melakukan THROW BREAK terhadap {}!",
                            frame, self.name, throw_move.name
                        );
                        self.state = FighterState::Idle;
                        self.state_frame = 0;
                        self.pending_throw = None;
                        self.x += 0.6;
                        return;
                    }
                    if self.state_frame > 15 {
                        self.hp = (self.hp - throw_move.damage).max(0.0);
                        println!(
                            "F{:03} | {} terbanting oleh {}! (-{:.1} dmg, HP: {:.1})",
                            frame, self.name, throw_move.name, throw_move.damage, self.hp
                        );
                        self.pending_throw = None;
                        self.state = FighterState::Idle;
                        self.state_frame = 0;
                    }
                }
            }
            FighterState::Hitstun
            | FighterState::Blockstun
            | FighterState::Launched
            | FighterState::Bound => {
                if self.stun_remaining > 0 {
                    self.stun_remaining -= 1;
                }
                if self.stun_remaining == 0 {
                    self.state = FighterState::Idle;
                    self.state_frame = 0;
                    self.combo_hits = 0;
                    self.bound_used = false;
                }
            }
        }
        self.last_pressed_attack = None;
    }
}

pub fn step_simulation(frame: u64, p1: &mut Fighter, p2: &mut Fighter) {
    p1.update(frame);
    p2.update(frame);

    resolve_attack(frame, p1, p2);
    resolve_attack(frame, p2, p1);
}

fn resolve_attack(frame: u64, attacker: &mut Fighter, defender: &mut Fighter) {
    if attacker.state != FighterState::Attacking || attacker.has_hit_this_move {
        return;
    }

    let Some(m) = attacker.current_move else {
        return;
    };

    let active_start = m.startup;
    let active_end = m.startup + m.active - 1;

    if attacker.state_frame < active_start || attacker.state_frame > active_end {
        return;
    }

    let dx = (defender.x - attacker.x).abs();
    let dz = (defender.z - attacker.z).abs();

    if !defender.is_airborne()
        && matches!(m.hit_level, HitLevel::High | HitLevel::Throw)
        && defender.stance == Stance::Crouching
    {
        return;
    }

    if m.hit_level == HitLevel::Throw && defender.is_airborne() {
        return;
    }

    if dx > m.range_x || dz > m.tracking_z {
        attacker.has_hit_this_move = true;
        return;
    }

    attacker.has_hit_this_move = true;

    if m.hit_level == HitLevel::Throw {
        defender.state = FighterState::Thrown;
        defender.state_frame = 0;
        defender.pending_throw = Some(m);
        println!(
            "F{:03} | {} menangkap {} dengan {}! (Jendela Break 15f)",
            frame, attacker.name, defender.name, m.name
        );
        return;
    }

    if defender.can_block(m.hit_level) {
        defender.state = FighterState::Blockstun;
        let remaining = (m.startup + m.active + m.recovery) - attacker.state_frame;
        defender.stun_remaining = (remaining as i32 - m.block_advantage).max(1) as u32;
        println!(
            "F{:03} | {} memblokir {} | Blockstun: {}f | Adv: {:+}",
            frame, defender.name, m.name, defender.stun_remaining, m.block_advantage
        );
        return;
    }

    let raw_dmg = m.damage * attacker.rage_multiplier() * defender.combo_scaling();
    defender.hp = (defender.hp - raw_dmg).max(0.0);
    defender.combo_hits += 1;

    let remaining = (m.startup + m.active + m.recovery) - attacker.state_frame;

    if defender.is_airborne() && m.causes_bound && !defender.bound_used {
        defender.state = FighterState::Bound;
        defender.bound_used = true;
        defender.stun_remaining = remaining + 30;
        println!(
            "F{:03} | BOUND! {} membanting {} dengan {} (-{:.1} dmg, Combo #{}) | HP: {:.1}",
            frame, attacker.name, defender.name, m.name, raw_dmg, defender.combo_hits, defender.hp
        );
    } else if m.launches || defender.is_airborne() {
        defender.state = FighterState::Launched;
        defender.stun_remaining = (remaining as i32 + m.hit_advantage.max(20)).max(1) as u32;
        println!(
            "F{:03} | JUGGLE HIT! {} mengenai {} dengan {} (-{:.1} dmg, Combo #{}) | HP: {:.1}",
            frame, attacker.name, defender.name, m.name, raw_dmg, defender.combo_hits, defender.hp
        );
    } else {
        defender.state = FighterState::Hitstun;
        defender.stun_remaining = (remaining as i32 + m.hit_advantage).max(1) as u32;
        println!(
            "F{:03} | HIT! {} mengenai {} dengan {} (-{:.1} dmg) | HP: {:.1}",
            frame, attacker.name, defender.name, m.name, raw_dmg, defender.hp
        );
    }
}
