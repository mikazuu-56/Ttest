use crate::moves::{move_ak_df2, move_ewhf, move_kazuya_hellsweep, move_low_kick};
use crate::simulation::{Fighter, FighterState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiDifficulty {
    Easy,
    Normal,
    UltraHard,
}

impl AiDifficulty {
    pub fn block_chance(&self) -> f32 {
        match self {
            AiDifficulty::Easy => 0.15,
            AiDifficulty::Normal => 0.50,
            AiDifficulty::UltraHard => 0.90,
        }
    }

    pub fn punish_window_frames(&self) -> u32 {
        match self {
            AiDifficulty::Easy => 4,
            AiDifficulty::Normal => 10,
            AiDifficulty::UltraHard => 14,
        }
    }
}

pub fn run_ai_tick(frame: u64, diff: AiDifficulty, ai: &mut Fighter, opp: &mut Fighter) {
    if ai.state != FighterState::Idle {
        ai.is_holding_back = false;
        return;
    }

    let dx = (opp.x - ai.x).abs();

    if opp.state == FighterState::Attacking && dx <= 1.7 {
        let trigger = ((frame % 100) as f32) / 100.0;
        if trigger < diff.block_chance() {
            ai.is_holding_back = true;
            return;
        }
    }

    ai.is_holding_back = false;

    if dx > 1.5 {
        ai.x += if opp.x > ai.x { 0.25 } else { -0.25 };
        return;
    }

    let cadence = match diff {
        AiDifficulty::Easy => 36,
        AiDifficulty::Normal => 22,
        AiDifficulty::UltraHard => 14,
    };

    if frame % cadence == 0 {
        if ai.is_in_rage() && matches!(diff, AiDifficulty::Normal | AiDifficulty::UltraHard) {
            ai.execute_move(move_ak_df2());
        } else if matches!(diff, AiDifficulty::UltraHard) && frame % (cadence * 2) == 0 {
            ai.execute_move(move_kazuya_hellsweep());
        } else {
            ai.execute_move(move_low_kick());
        }
    } else if matches!(diff, AiDifficulty::UltraHard) && frame % 42 == 0 {
        ai.execute_move(move_ewhf());
    }
}
