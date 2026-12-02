use crate::match_system::MatchState;
use crate::practice::ComboTracker;
use crate::simulation::Fighter;

#[derive(Debug, Clone, Copy)]
pub struct GameConfig {
    pub starting_hp: f32,
    pub round_time_seconds: u32,
    pub rounds_to_win: u8,
    pub input_buffer_frames: usize,
    pub rage_threshold_ratio: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            starting_hp: 180.0,
            round_time_seconds: 60,
            rounds_to_win: 2,
            input_buffer_frames: 15,
            rage_threshold_ratio: 0.20,
        }
    }
}

impl GameConfig {
    pub fn to_config_text(&self) -> String {
        format!(
            "starting_hp={}\nround_time_seconds={}\nrounds_to_win={}\ninput_buffer_frames={}\nrage_threshold_ratio={}\n",
            self.starting_hp,
            self.round_time_seconds,
            self.rounds_to_win,
            self.input_buffer_frames,
            self.rage_threshold_ratio
        )
    }

    pub fn from_config_text(text: &str) -> Self {
        let mut cfg = Self::default();
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k.trim() {
                    "starting_hp" => {
                        if let Ok(val) = v.trim().parse::<f32>() {
                            cfg.starting_hp = val;
                        }
                    }
                    "round_time_seconds" => {
                        if let Ok(val) = v.trim().parse::<u32>() {
                            cfg.round_time_seconds = val;
                        }
                    }
                    "rounds_to_win" => {
                        if let Ok(val) = v.trim().parse::<u8>() {
                            cfg.rounds_to_win = val;
                        }
                    }
                    "input_buffer_frames" => {
                        if let Ok(val) = v.trim().parse::<usize>() {
                            cfg.input_buffer_frames = val;
                        }
                    }
                    "rage_threshold_ratio" => {
                        if let Ok(val) = v.trim().parse::<f32>() {
                            cfg.rage_threshold_ratio = val;
                        }
                    }
                    _ => {}
                }
            }
        }
        cfg
    }
}

#[derive(Debug, Clone)]
pub struct HudSnapshot {
    pub p1_name: &'static str,
    pub p1_hp_percent: f32,
    pub p1_rage: bool,
    pub p1_wins: u8,
    pub p2_name: &'static str,
    pub p2_hp_percent: f32,
    pub p2_rage: bool,
    pub p2_wins: u8,
    pub round: u8,
    pub timer_seconds: u32,
    pub combo_hits: u32,
    pub combo_damage: f32,
}

pub fn build_hud_snapshot(
    p1: &Fighter,
    p2: &Fighter,
    match_state: &MatchState,
    combo: &ComboTracker,
) -> HudSnapshot {
    HudSnapshot {
        p1_name: p1.name,
        p1_hp_percent: ((p1.hp / p1.max_hp) * 100.0).clamp(0.0, 100.0),
        p1_rage: p1.is_in_rage(),
        p1_wins: match_state.p1_rounds_won,
        p2_name: p2.name,
        p2_hp_percent: ((p2.hp / p2.max_hp) * 100.0).clamp(0.0, 100.0),
        p2_rage: p2.is_in_rage(),
        p2_wins: match_state.p2_rounds_won,
        round: match_state.round,
        timer_seconds: match_state.seconds_left(),
        combo_hits: combo.active_hits,
        combo_damage: combo.total_damage,
    }
}

pub fn render_hud_text(hud: &HudSnapshot) -> String {
    let p1_rage_tag = if hud.p1_rage { " [RAGE]" } else { "" };
    let p2_rage_tag = if hud.p2_rage { " [RAGE]" } else { "" };

    let mut out = format!(
        "[R{:01} | {:02}s] {}: {:.1}%{} (W:{})  VS  {}: {:.1}%{} (W:{})",
        hud.round,
        hud.timer_seconds,
        hud.p1_name,
        hud.p1_hp_percent,
        p1_rage_tag,
        hud.p1_wins,
        hud.p2_name,
        hud.p2_hp_percent,
        p2_rage_tag,
        hud.p2_wins
    );

    if hud.combo_hits > 0 {
        out.push_str(&format!(
            " | COMBO: {} HITS ({:.1} DMG)",
            hud.combo_hits, hud.combo_damage
        ));
    }

    out
}
