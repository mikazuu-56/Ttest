use crate::moves::{move_ewhf, move_jin_b21, move_jin_ff2, move_kazuya_hellsweep, HitLevel};
use crate::practice::{try_low_parry, ComboTracker};
use crate::simulation::{step_simulation, Fighter, FighterState};

pub fn run_practice_scenario() {
    let mut jin = Fighter::new("Jin Kazama", 0.0, 0.0);
    let mut kazuya = Fighter::new("Kazuya Mishima", 1.1, 0.0);
    let mut tracker = ComboTracker::new();

    println!("=== PRACTICE MODE: LOW PARRY -> JUGGLE -> BOUND -> ENDER ===");

    for frame in 1..=150 {
        if frame == 5 {
            kazuya.execute_move(move_kazuya_hellsweep());
        }

        let jin_low_parry_active = (15..=24).contains(&frame);
        if jin_low_parry_active && kazuya.state == FighterState::Attacking {
            if let Some(m) = kazuya.current_move {
                if kazuya.state_frame >= m.startup
                    && kazuya.state_frame < m.startup + m.active
                    && m.hit_level == HitLevel::Low
                {
                    let parried = try_low_parry(
                        frame,
                        &mut kazuya,
                        &mut jin,
                        m.hit_level,
                        jin_low_parry_active,
                    );
                    if parried {
                        tracker.reset_combo();
                        tracker.last_was_low_parry = true;
                    }
                }
            }
        }

        match frame {
            26 => jin.execute_move(move_ewhf()),
            62 => jin.execute_move(move_jin_b21()),
            100 => jin.execute_move(move_jin_ff2()),
            _ => {}
        }

        let hp_before = kazuya.hp;
        step_simulation(frame, &mut jin, &mut kazuya);
        let hp_after = kazuya.hp;

        if hp_after < hp_before {
            let dmg = hp_before - hp_after;
            tracker.register_hit(dmg, false, tracker.last_was_low_parry);
            println!(
                "F{:03} | [Combo Tracker] Hit #{} | +{:.1} dmg | Total Combo: {:.1} dmg",
                frame, tracker.active_hits, dmg, tracker.total_damage
            );
        }

        if kazuya.state == FighterState::Idle && tracker.active_hits > 0 {
            println!(
                "F{:03} | [Combo Selesai] Total: {} hits, {:.1} damage (Best: {:.1})",
                frame, tracker.active_hits, tracker.total_damage, tracker.highest_combo_damage
            );
            tracker.reset_combo();
        }
    }
}
