use crate::moves::AttackButton;
use crate::replay::{ReplayEvent, ReplayRecorder};
use crate::simulation::Direction;

pub fn export_replay_to_text(recorder: &ReplayRecorder) -> String {
    let mut out = String::new();
    for ev in &recorder.events {
        let dir_str = match ev.direction {
            Some(d) => format!("{:?}", d),
            None => "None".to_string(),
        };
        let btn_str = match ev.button {
            Some(b) => format!("{:?}", b),
            None => "None".to_string(),
        };
        let move_str = ev.move_name.unwrap_or("None");
        out.push_str(&format!(
            "{}|{}|{}|{}|{}\\n",
            ev.frame, ev.player, move_str, dir_str, btn_str
        ));
    }
    out
}

pub fn import_replay_from_text(raw: &str) -> ReplayRecorder {
    let mut rec = ReplayRecorder::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() != 5 {
            continue;
        }
        let Ok(frame) = parts[0].trim().parse::<u64>() else {
            continue;
        };
        let Ok(player) = parts[1].trim().parse::<u8>() else {
            continue;
        };

        let move_name: Option<&'static str> = match parts[2].trim() {
            "Electric Wind Hook Fist (f,n,d,df+2)" => Some("Electric Wind Hook Fist (f,n,d,df+2)"),
            "Savage Sword / Bound Ender (b+2,1)" => Some("Savage Sword / Bound Ender (b+2,1)"),
            "Demon Paw (f,f+2)" => Some("Demon Paw (f,f+2)"),
            "Dragon Uppercut / Hellsweep (f,n,d,df+4)" => {
                Some("Dragon Uppercut / Hellsweep (f,n,d,df+4)")
            }
            _ => None,
        };

        let direction = match parts[3].trim() {
            "Neutral" => Some(Direction::Neutral),
            "Forward" => Some(Direction::Forward),
            "Back" => Some(Direction::Back),
            "Down" => Some(Direction::Down),
            "DownForward" => Some(Direction::DownForward),
            "SidestepUp" => Some(Direction::SidestepUp),
            "SidestepDown" => Some(Direction::SidestepDown),
            _ => None,
        };

        let button = match parts[4].trim() {
            "LeftPunch" => Some(AttackButton::LeftPunch),
            "RightPunch" => Some(AttackButton::RightPunch),
            "LeftKick" => Some(AttackButton::LeftKick),
            "RightKick" => Some(AttackButton::RightKick),
            "BothPunches" => Some(AttackButton::BothPunches),
            _ => None,
        };

        rec.events.push(ReplayEvent {
            frame,
            player,
            move_name,
            direction,
            button,
        });
    }
    rec
}
