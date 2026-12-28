//! What most calls give back: the value, or why not, in words.

pub type Res<T> = Result<T, String>;
