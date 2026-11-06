//! `receiver_word_guess`: among several same-named methods, the one whose owner the receiver is named after.

use super::owner_name::owner_name;
use super::receiver_link::receiver_link;
use super::receiver_names_owner::receiver_names_owner;
use super::says_test_double::says_test_double;
use super::split_camel_case::split_camel_case;
use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::prefer_call_site_file;
use crate::resolve::types::UnresolvedRef;
use crate::shared::Node;

/// The method among `targets` whose owner's name best matches the receiver's words (fork `matchMethodCall` strategy
/// 3's scoring), call-site file first so a tie keeps its own: one point per receiver word among the owner's words,
/// one more when the receiver's head noun is the owner's last word (`bookPage` is a Page), two when the receiver spells
/// the owner's whole name (`nodelist` a NodeList), one for the same language. A standard-library method name
/// (`std_name`) only counts an owner the receiver names; a test double's method only one the receiver or the calling
/// file names. Needs a score of two or more, and never the calling method itself.
pub(crate) fn receiver_word_guess(
    targets: Vec<Node>,
    receiver: &str,
    std_name: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let link = receiver_link(receiver);
    let receiver_words = split_camel_case(link);
    let head = receiver_words.last().map(|w| w.to_lowercase());
    let whole = link.replace('_', "").to_lowercase();
    let caller_text = ctx.read_file(&r.file_path).unwrap_or_default();
    let mut best: Option<Node> = None;
    let mut best_score = 0;
    for method in prefer_call_site_file(targets, &r.file_path) {
        if std_name && !receiver_names_owner(link, &method) {
            continue;
        }
        let owner = owner_name(&method);
        let class_words = owner.map(split_camel_case).unwrap_or_default();
        let mut score = receiver_words
            .iter()
            .filter(|w| class_words.iter().any(|cw| cw.eq_ignore_ascii_case(w)))
            .count();
        let double = says_test_double(&class_words.join(" "));
        if double
            && !receiver_words.iter().any(|w| says_test_double(w))
            && !caller_text.contains(owner.unwrap_or(""))
        {
            continue;
        }
        if head.is_some() && head == class_words.last().map(|w| w.to_lowercase()) {
            score += 1;
        }
        if !class_words.is_empty() && whole == class_words.concat().to_lowercase() {
            score += 2;
        }
        if method.language == r.language {
            score += 1;
        }
        if score > best_score {
            best_score = score;
            best = Some(method);
        }
    }
    best.filter(|m| best_score >= 2 && m.id != r.from_node_id)
}
