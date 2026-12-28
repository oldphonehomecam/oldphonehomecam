//! The names of the files people save.

/// A file name from a label and a time: letters and digits kept, the rest as '-'.
pub fn file_name(label: &str, when: &str, ext: &str) -> String {
    let clean = |s: &str| {
        s.chars()
            .map(|c| {
                if c.is_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect::<String>()
    };
    format!("{}-{}.{ext}", clean(label).trim_matches('-'), clean(when))
}
