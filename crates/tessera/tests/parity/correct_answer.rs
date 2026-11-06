//! One hand-checked correct answer (correct/<language>.tsv).
use crate::answer_key::AnswerKey;

/// A fact about a sample, checked by reading its source by hand, that a correct tool's answer must show: a symbol
/// that must exist, or a call that must resolve to a given definition. `answer` names the JSON answer that must
/// show it. Some JSON object in that answer, held under the key `under` at any depth (as the key's value, or as an
/// element of the array that is its value; `*` takes every object anywhere), must carry every `fields` pair. A
/// pair's value is compared with the field's string, or with the text of its number or boolean.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrectAnswer {
    pub id: String,
    pub answer: AnswerKey,
    pub under: String,
    pub fields: Vec<(String, String)>,
}
