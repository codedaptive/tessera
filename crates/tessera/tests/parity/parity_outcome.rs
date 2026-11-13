//! Preserve answers beside their classifications for reports and tallies.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;

pub struct ParityOutcome {
    pub left: AnswerSet,
    pub right: AnswerSet,
    pub differences: Vec<(Difference, Option<&'static str>)>,
    pub known: Vec<(Difference, String)>,
    /// Keys whose left answer came from the fork's CLI goldens (`cli_reference`), in key order.
    pub cli: Vec<AnswerKey>,
    pub skipped: Vec<(AnswerKey, String)>,
}
