pub mod festival;

pub struct Error {
    pub diagnostics: Vec<Diagnostic>,
}

pub struct Diagnostic {
    pub field: String,
    pub error_type: ErrorType,
}

pub enum ErrorType {
    Required,
    MinLength(usize),
    MaxLength(usize),
    InvalidUrl,
    InvalidEmail,
    InvalidDate,
    InvalidTime,
    InvalidCharacter(char),
}
