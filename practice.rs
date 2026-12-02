use crate::moves::HitLevel;
use crate::simulation::{Fighter, FighterState};

#[derive(Debug, Default)]
pub struct ComboTracker {
    pub active_hits: u32,
    pub total_damage: f32,
    pub highest_combo_damage: f32,
    pub last_was_counter_hit: bool,
    pub last_was_low_parry: bool,
}

impl ComboTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_hit(&mut self, damage: f32, counter_hit: bool, low_parry: bool) {
        self.active_hits += 1;
        self.total_damage += damage;
        self.last_was_counter_hit = counter_hit;
        self.last_was_low_parry = low_parry;
        if self.total_damage > self.highest_combo_damage {
            self.highest_combo_damage = self.total_damage;
        }
    }

    pub fn reset_combo(&mut self) {
        self.active_hits = 0;
        self.total_damage = 0.0;
        self.last_was_counter_hit = false;
        self.last_was_low_parry = false;
    }
}

pub fn try_low_parry(
    frame: u64,
    attacker: &mut Fighter,
    defender: &mut Fighter,
    hit_level: HitLevel,
    is_holding_df_parry_window: bool,
) -> bool {
    if hit_level == HitLevel::Low && is_holding_df_parry_window && !defender.is_airborne() {
        attacker.has_hit_this_move = true;
        attacker.state = FighterState::Hitstun;
        attacker.stun_remaining = 24;
        defender.state = FighterState::Idle;
        defender.stun_remaining = 0;

        println!(
            "F{:03} | LOW PARRY! {} menangkis serangan Low {} -> {} terkena stun 24f!",
            frame, defender.name, attacker.name, attacker.name
        );
        return true;
    }
    false
}
