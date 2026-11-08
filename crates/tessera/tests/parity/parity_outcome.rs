//! Preserve answers beside their classifications for reports and tallies.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;

pub struct ParityOutcome {
    pub left: AnswerSet,
    pub right: AnswerSet,
    pub differences: Vec<(Difference, Option<&'static str>)>,
    pub known: Vec<(Difference, String)>,
    pub skipped: Vec<(AnswerKey, String)>,
}
