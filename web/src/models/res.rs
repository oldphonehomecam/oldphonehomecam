//! What most calls give back: the value, or why not.

use crate::models::failure::Failure;

pub type Res<T> = Result<T, Failure>;
