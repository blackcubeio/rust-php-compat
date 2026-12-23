//! The errors of PHP — `php-compat.errors.ts` of `@blackcube/php-compat`: what PHP refuses, under the name and with
//! the message PHP gives it.

use std::fmt;

/// An error PHP raises. Its message is the one of PHP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhpError {
    /// A computation PHP refuses — its `ArithmeticError`.
    Arithmetic(String),
    /// A division or a modulo by zero — the `DivisionByZeroError` of PHP, an `ArithmeticError` as well.
    DivisionByZero(String),
    /// A value of a type the code does not take under `strict_types` — the `TypeError` of PHP. JavaScript raises its
    /// own; Rust has none at run time, a port raises this one where PHP would.
    Type(String),
}

impl PhpError {
    /// The name of the error in PHP.
    pub fn name(&self) -> &'static str {
        match self {
            PhpError::Arithmetic(_) => "ArithmeticError",
            PhpError::DivisionByZero(_) => "DivisionByZeroError",
            PhpError::Type(_) => "TypeError",
        }
    }

    /// The message of PHP.
    pub fn message(&self) -> &str {
        match self {
            PhpError::Arithmetic(message) => message,
            PhpError::DivisionByZero(message) => message,
            PhpError::Type(message) => message,
        }
    }

    /// Whether PHP catches it as an `ArithmeticError`: one, or a `DivisionByZeroError`.
    pub fn is_arithmetic(&self) -> bool {
        match self {
            PhpError::Arithmetic(_) => true,
            PhpError::DivisionByZero(_) => true,
            PhpError::Type(_) => false,
        }
    }
}

impl fmt::Display for PhpError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.message())
    }
}

impl std::error::Error for PhpError {}
