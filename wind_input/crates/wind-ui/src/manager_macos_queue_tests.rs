use super::*;
use std::sync::mpsc;

fn update(preedit: &str) -> UiCommand {
    UiCommand::UpdateCandidates {
        preedit: preedit.into(),
        preedit_caret: 0,
        preedit_host_owned: false,
        composing: true,
        mode_label: String::new(),
        candidates: Vec::new(),
        selected: 0,
        hover: -1,
        page: 1,
        total_pages: 1,
        grid: None,
        caret_x: 0,
        caret_y: 0,
        caret_height: 0,
        caret_valid: false,
        fixed: false,
        fixed_x: 0,
        fixed_y: 0,
    }
}

/// 合并连续更新时，隐藏与随后开始的新组合仍按原顺序处理。
#[test]
fn keeps_latest_update_before_hide() {
    let (tx, rx) = mpsc::channel();
    tx.send(update("ni")).unwrap();
    tx.send(update("nih")).unwrap();
    tx.send(UiCommand::HideCandidates).unwrap();
    tx.send(update("h")).unwrap();

    let (cmd, next) = coalesce_candidate_updates(update("n"), &rx);
    assert!(matches!(cmd, UiCommand::UpdateCandidates { preedit, .. } if preedit == "nih"));
    assert!(matches!(next, Some(UiCommand::HideCandidates)));
    let (cmd, next) = coalesce_candidate_updates(next.unwrap(), &rx);
    assert!(matches!(cmd, UiCommand::HideCandidates));
    assert!(next.is_none());
    assert!(
        matches!(rx.try_recv().unwrap(), UiCommand::UpdateCandidates { preedit, .. } if preedit == "h")
    );
}

/// 持续来帧时有限地合并一批，后面的帧留给下一轮。
#[test]
fn bounds_each_batch() {
    let (tx, rx) = mpsc::channel();
    for i in 1..=100 {
        tx.send(update(&i.to_string())).unwrap();
    }
    let (cmd, next) = coalesce_candidate_updates(update("0"), &rx);
    assert!(matches!(cmd, UiCommand::UpdateCandidates { preedit, .. } if preedit == "63"));
    assert!(next.is_none());
    assert!(
        matches!(rx.try_recv().unwrap(), UiCommand::UpdateCandidates { preedit, .. } if preedit == "64")
    );
}
