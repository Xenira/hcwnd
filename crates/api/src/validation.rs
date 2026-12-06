use std::{borrow::Cow, collections::HashMap, fmt::Debug, hash::Hash};

use crate::UiState;

pub struct ValidationResult<T>
where
    T: Eq + Hash,
{
    pub is_valid: bool,
    pub errors: HashMap<T, Box<dyn ValidationError>>,
}

pub trait ValidationError {
    fn message(&self, state: &UiState) -> Cow<'_, str>;
}
