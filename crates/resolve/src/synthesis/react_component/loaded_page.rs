//! `loaded_page`: the page a lazy wrapper's loader resolves to (4fdda779 frameworks/react.ts:819-830).

use super::loaded::Loaded;
use super::loaded_page_type::LoadedPage;
use super::object_entries::object_entries;
use super::scopes::Scopes;
use super::value_of::value_of;

/// A module's default export, an export the loader picks, or the `default` of the object `React.lazy` wants (`{
/// default: m.Chart }`); `None` for anything else.
pub(super) fn loaded_page(value: Option<Loaded>, scopes: &mut Scopes) -> Option<LoadedPage> {
    match value? {
        Loaded::Module { spec } => Some(LoadedPage {
            spec,
            member: "default".to_string(),
        }),
        Loaded::Export { spec, name } => Some(LoadedPage { spec, member: name }),
        Loaded::Object { text, scope } => {
            let entries = object_entries(&text);
            let inner = entries.props.get("default")?;
            let value = value_of(inner, scope, scopes);
            loaded_page(value, scopes)
        }
        _ => None,
    }
}
