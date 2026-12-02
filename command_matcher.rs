use crate::moves::AttackButton;
use crate::simulation::{Direction, InputFrame};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandPattern {
    ElectricWindHookFist,
    DemonPaw,
    SavageSwordBound,
    Hellsweep,
}

pub fn matches_command(history: &[InputFrame], cmd: CommandPattern) -> bool {
    if history.is_empty() {
        return false;
    }

    match cmd {
        CommandPattern::ElectricWindHookFist => {
            if history.len() < 4 {
                return false;
            }
            let n = history.len();
            history[n - 4].direction == Direction::Forward
                && history[n - 3].direction == Direction::Neutral
                && history[n - 2].direction == Direction::Down
                && history[n - 1].direction == Direction::DownForward
                && history[n - 1].attack == Some(AttackButton::RightPunch)
        }
        CommandPattern::DemonPaw => {
            if history.len() < 2 {
                return false;
            }
            let n = history.len();
            history[n - 2].direction == Direction::Forward
                && history[n - 1].direction == Direction::Forward
                && history[n - 1].attack == Some(AttackButton::RightPunch)
        }
        CommandPattern::SavageSwordBound => {
            if history.len() < 2 {
                return false;
            }
            let n = history.len();
            history[n - 2].direction == Direction::Back
                && history[n - 2].attack == Some(AttackButton::RightPunch)
                && history[n - 1].attack == Some(AttackButton::LeftPunch)
        }
        CommandPattern::Hellsweep => {
            if history.len() < 4 {
                return false;
            }
            let n = history.len();
            history[n - 4].direction == Direction::Forward
                && history[n - 3].direction == Direction::Neutral
                && history[n - 2].direction == Direction::Down
                && history[n - 1].direction == Direction::DownForward
                && history[n - 1].attack == Some(AttackButton::LeftKick)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::match_system::{apply_stage_bounds_and_wall_splat, MatchState, RoundOutcome};
    use crate::moves::{move_ewhf, move_jin_b21, move_jin_ff2, move_kazuya_hellsweep, HitLevel};
    use crate::physics_ext::is_counter_hit;
    use crate::practice::try_low_parry;
    use crate::simulation::{step_simulation, Fighter, FighterState};
    use crate::stages::{check_floor_break, StageId};

    #[test]
    fn test_command_patterns() {
        let ewgf_seq = vec![
            InputFrame { frame: 1, direction: Direction::Forward, attack: None },
            InputFrame { frame: 2, direction: Direction::Neutral, attack: None },
            InputFrame { frame: 3, direction: Direction::Down, attack: None },
            InputFrame {
                frame: 4,
                direction: Direction::DownForward,
                attack: Some(AttackButton::RightPunch),
            },
        ];
        assert!(matches_command(&ewgf_seq, CommandPattern::ElectricWindHookFist));

        let ff2_seq = vec![
            InputFrame { frame: 10, direction: Direction::Forward, attack: None },
            InputFrame {
                frame: 11,
                direction: Direction::Forward,
                attack: Some(AttackButton::RightPunch),
            },
        ];
        assert!(matches_command(&ff2_seq, CommandPattern::DemonPaw));
    }

    #[test]
    fn test_rage_and_bound_and_floor_break() {
        let mut p1 = Fighter::new("Jin Kazama", 0.0, 0.0);
        let mut p2 = Fighter::new("Kazuya Mishima", 1.0, 0.0);
        p1.hp = 30.0;
        assert!(p1.is_in_rage());

        p1.execute_move(move_ewhf());
        for f in 1..=14 {
            step_simulation(f, &mut p1, &mut p2);
        }
        assert_eq!(p2.state, FighterState::Launched);

        p1.state = FighterState::Idle;
        p1.execute_move(move_jin_b21());
        for f in 15..=30 {
            step_simulation(f, &mut p1, &mut p2);
        }
        assert_eq!(p2.state, FighterState::Bound);

        let mut stage = StageId::FallenColony.config();
        check_floor_break(30, &mut stage, &mut p2);
        assert!(stage.floor_broken);

        p1.state = FighterState::Idle;
        p1.execute_move(move_jin_ff2());
        for f in 31..=45 {
            step_simulation(f, &mut p1, &mut p2);
        }
        assert!(p2.hp < 180.0);
    }

    #[test]
    fn test_wall_splat_and_round_win() {
        let mut ms = MatchState::new();
        let p1 = Fighter::new("Alisa Bosconovitch", 3.5, 0.0);
        let mut p2 = Fighter::new("Armor King", 4.5, 0.0);
        p2.hp = 10.0;
        p2.state = FighterState::Hitstun;
        p2.stun_remaining = 5;

        apply_stage_bounds_and_wall_splat(10, &mut p2);
        assert_eq!(p2.stun_remaining, 23);

        p2.hp = 0.0;
        assert_eq!(ms.evaluate_round(&p1, &p2), RoundOutcome::P1Win);
        assert_eq!(ms.p1_rounds_won, 1);
    }

    #[test]
    fn test_counter_hit_and_low_parry() {
        let mut attacker = Fighter::new("Kazuya Mishima", 0.0, 0.0);
        let mut defender = Fighter::new("Jin Kazama", 1.0, 0.0);

        attacker.execute_move(move_kazuya_hellsweep());
        assert!(is_counter_hit(&attacker));

        let parried = try_low_parry(20, &mut attacker, &mut defender, HitLevel::Low, true);
        assert!(parried);
        assert_eq!(attacker.state, FighterState::Hitstun);
    }
}
