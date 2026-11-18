//! `objc_property_type`: a property's class, read up an Objective-C class hierarchy's member tables.

use super::objc_class_members::ObjcClassMembers;

/// A property's class, from the calling class up (fork `propertyType`, name-matcher.ts:8646-8654): `levels` holds
/// each class's tables, the calling class's first. With `own`, only a property the calling class declares and may
/// synthesize answers, never a category's.
pub(super) fn objc_property_type(levels: &[Vec<ObjcClassMembers>], key: &str, own: bool) -> Option<String> {
    let searched = if own { &levels[..levels.len().min(1)] } else { levels };
    searched.iter().flatten().find_map(|t| {
        let (class, in_category) = t.properties.get(key)?;
        (!(own && *in_category)).then(|| class.clone())
    })
}
