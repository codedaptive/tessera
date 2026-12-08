use crate::done::uncertainty::{shown_confidences, AnswerKind};

/// The values come from rule 49's places for the number: `[low confidence <n>]` in text, `"confidence": <n>` on a
/// JSON edge, and suspects' edges.
#[test]
fn zut_shown_confidences() {
    let explore = "**Relationships**\n\n**calls:**\n- a → b [name only] [low confidence 0.65]\n- c → d [low confidence 0.7]\n";
    let impact = r#"{"definitions": [{"edges": [{"source": "a", "metadata": {"confidence": 0.9}}, {"confidence": 0.4, "nameOnly": true}]}]}"#;
    let suspects = r#"{"suspects": [{"edges": [{"confidence": 0.7}, {"confidence": 0.85}]}]}"#;
    let affected = r#"{"affectedTests": [], "confidence": 0.1}"#;
    for (case, answers, want) in [
        (
            "each kind's own places, distinct and ascending",
            vec![
                (AnswerKind::ExploreText, explore),
                (AnswerKind::ImpactJson, impact),
                (AnswerKind::Suspects, suspects),
                (AnswerKind::AffectedJson, affected),
            ],
            vec![0.4, 0.65, 0.7, 0.85],
        ),
        ("none", vec![(AnswerKind::Help, "Usage")], vec![]),
    ] {
        assert_eq!(shown_confidences(answers), want, "{case}");
    }
}
