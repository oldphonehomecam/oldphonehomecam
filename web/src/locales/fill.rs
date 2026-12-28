//! Texts with gaps, and whole numbers, as the language writes them.

use crate::locales::language::w;
use std::fmt::{Display, Write};

/// Format a whole number with the active language's thousands separator.
pub fn whole(n: u64) -> String {
    whole_with(n, w().dates.thousands_sep)
}

pub(crate) fn whole_with(n: u64, sep: &str) -> String {
    let s = n.to_string();
    if s.len() <= 3 || sep.is_empty() {
        return s;
    }
    let mut out = String::with_capacity(s.len() + (s.len() - 1) / 3 * sep.len());
    let first = s.len() % 3;
    let mut idx = if first == 0 { 3 } else { first };
    out.push_str(&s[..idx]);
    while idx < s.len() {
        out.push_str(sep);
        out.push_str(&s[idx..idx + 3]);
        idx += 3;
    }
    out
}

/// Substitute placeholders in one pass. Values are inserted verbatim, including any braces.
pub fn fill(template: &str, values: &[(&str, &dyn Display)]) -> String {
    let mut result = String::with_capacity(template.len());
    for (text, key) in segments(template) {
        result.push_str(text);
        if let Some(key) = key {
            if let Some((_, value)) = values.iter().find(|(name, _)| *name == key) {
                let _ = write!(result, "{value}");
            } else {
                result.push('{');
                result.push_str(key);
                result.push('}');
            }
        }
    }
    result
}

pub(crate) fn segments(mut template: &str) -> impl Iterator<Item = (&str, Option<&str>)> {
    std::iter::from_fn(move || {
        if template.is_empty() {
            return None;
        }
        if let Some((text, rest)) = template.split_once('{')
            && let Some((key, rest)) = rest.split_once('}')
        {
            template = rest;
            return Some((text, Some(key)));
        }
        Some((std::mem::take(&mut template), None))
    })
}

/// Render translated sentences that contain a link, a name, or another inline element.
pub fn rich(
    template: &str,
    mut value: impl FnMut(&str) -> Option<leptos::prelude::AnyView>,
) -> Vec<leptos::prelude::AnyView> {
    use leptos::prelude::IntoAny;

    let mut views = Vec::new();
    for (text, key) in segments(template) {
        if !text.is_empty() {
            views.push(text.to_string().into_any());
        }
        if let Some(key) = key {
            views.push(value(key).unwrap_or_else(|| format!("{{{key}}}").into_any()));
        }
    }
    views
}
