use frames_core::{FrameIndex, FrameKind, FrameQuery};

fn main() {
    let query = FrameQuery::new("two teams need turn order around constrained attention")
        .with_kind(FrameKind::Coordination)
        .with_tags(&["priority"]);
    let matches = FrameIndex::new().search_top(&query, 1);
    let best = matches.first().expect("starter catalog should match");
    assert_eq!(best.entry.id, "four-way-stop");

    println!("Frame: {}", best.entry.name);
    println!("Action cue: {}", best.entry.action_cue);
    println!("Evidence boundary: {}", best.entry.evidence_boundary);
    println!("Failure mode: {}", best.entry.failure_mode);
}
