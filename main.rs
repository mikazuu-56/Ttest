use tekken6_rs::ai_difficulty::{run_ai_tick, AiDifficulty};
use tekken6_rs::frame_audio::{AudioQueue, FrameDataOverlay, SfxEvent};
use tekken6_rs::hud_config::{build_hud_snapshot, render_hud_text, GameConfig};
use tekken6_rs::match_system::{apply_stage_bounds_and_wall_splat, MatchState, RoundOutcome};
use tekken6_rs::moves::{move_ewhf, move_jin_b21, move_jin_ff2};
use tekken6_rs::practice::ComboTracker;
use tekken6_rs::replay::ReplayRecorder;
use tekken6_rs::roster::CharacterId;
use tekken6_rs::simulation::step_simulation;
use tekken6_rs::stages::{check_floor_break, StageId};

fn main() {
    let config = GameConfig::default();
    let mut match_state = MatchState::new();
    let mut stage = StageId::FallenColony.config();
    let mut p1 = CharacterId::Jin.spawn(-0.5, 0.0);
    let mut p2 = CharacterId::Kazuya.spawn(0.8, 0.0);
    let mut combo = ComboTracker::new();
    let mut replay = ReplayRecorder::new();
    let mut audio = AudioQueue::new();

    println!("Config:\n{}", config.to_config_text());
    println!("Stage: {} (Floor Break: {})", stage.name, stage.has_breakable_floor);

    for frame in 1..=140 {
        if match_state.frames_remaining > 0 {
            match_state.frames_remaining -= 1;
        }

        run_ai_tick(frame, AiDifficulty::Normal, &mut p2, &mut p1);

        match frame {
            3 => {
                let m = move_ewhf();
                println!("{}", FrameDataOverlay::from_move(&m).format_bar());
                replay.record_move(frame, 1, m.name);
                p1.execute_move(m);
            }
            40 => {
                let m = move_jin_b21();
                replay.record_move(frame, 1, m.name);
                p1.execute_move(m);
            }
            80 => {
                let m = move_jin_ff2();
                replay.record_move(frame, 1, m.name);
                p1.execute_move(m);
            }
            _ => {}
        }

        let hp_before = p2.hp;
        step_simulation(frame, &mut p1, &mut p2);
        apply_stage_bounds_and_wall_splat(frame, &mut p2);
        check_floor_break(frame, &mut stage, &mut p2);

        if p2.hp < hp_before {
            let dmg = hp_before - p2.hp;
            combo.register_hit(dmg, false, false);
            audio.push(SfxEvent::HeavyLaunchHit);
        }

        if frame % 35 == 0 {
            let snap = build_hud_snapshot(&p1, &p2, &match_state, &combo);
            println!("{}", render_hud_text(&snap));
        }

        let outcome = match_state.evaluate_round(&p1, &p2);
        if outcome != RoundOutcome::Ongoing {
            audio.push(SfxEvent::RoundKo);
            println!("Round end at frame {}: {:?}", frame, outcome);
            break;
        }
    }

    println!("SFX drained: {:?}", audio.drain_frame());
    replay.print_summary();
}
