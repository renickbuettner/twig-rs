//! Token types.

/// The type of a token. Discriminants equal the `Token::*_TYPE` constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum TokenType {
    Eof = -1,
    Text = 0,
    BlockStart = 1,
    VarStart = 2,
    BlockEnd = 3,
    VarEnd = 4,
    Name = 5,
    Number = 6,
    String = 7,
    Operator = 8,
    Punctuation = 9,
    InterpolationStart = 10,
    InterpolationEnd = 11,
    /// Deprecated since Twig 3.21: `=>` is an operator now.
    Arrow = 12,
    /// Deprecated since Twig 3.21: `...` is an operator now.
    Spread = 13,
}

impl TokenType {
    /// The numeric value of the PHP constant.
    pub fn as_int(self) -> i8 {
        self as i8
    }

    /// Port of `Token::typeToString($type, true)`, e.g. `NAME_TYPE`.
    pub fn short_name(self) -> &'static str {
        match self {
            TokenType::Eof => "EOF_TYPE",
            TokenType::Text => "TEXT_TYPE",
            TokenType::BlockStart => "BLOCK_START_TYPE",
            TokenType::VarStart => "VAR_START_TYPE",
            TokenType::BlockEnd => "BLOCK_END_TYPE",
            TokenType::VarEnd => "VAR_END_TYPE",
            TokenType::Name => "NAME_TYPE",
            TokenType::Number => "NUMBER_TYPE",
            TokenType::String => "STRING_TYPE",
            TokenType::Operator => "OPERATOR_TYPE",
            TokenType::Punctuation => "PUNCTUATION_TYPE",
            TokenType::InterpolationStart => "INTERPOLATION_START_TYPE",
            TokenType::InterpolationEnd => "INTERPOLATION_END_TYPE",
            TokenType::Arrow => "ARROW_TYPE",
            TokenType::Spread => "SPREAD_TYPE",
        }
    }

    /// Port of `Token::typeToString($type)`, e.g. `Twig\Token::NAME_TYPE`.
    pub fn full_name(self) -> String {
        format!("Twig\\Token::{}", self.short_name())
    }

    /// Port of `Token::typeToEnglish()`, used in error messages.
    pub fn to_english(self) -> &'static str {
        match self {
            TokenType::Eof => "end of template",
            TokenType::Text => "text",
            TokenType::BlockStart => "begin of statement block",
            TokenType::VarStart => "begin of print statement",
            TokenType::BlockEnd => "end of statement block",
            TokenType::VarEnd => "end of print statement",
            TokenType::Name => "name",
            TokenType::Number => "number",
            TokenType::String => "string",
            TokenType::Operator => "operator",
            TokenType::Punctuation => "punctuation",
            TokenType::InterpolationStart => "begin of string interpolation",
            TokenType::InterpolationEnd => "end of string interpolation",
            TokenType::Arrow => "arrow function",
            TokenType::Spread => "spread operator",
        }
    }

    /// Converts the numeric PHP constant back to a type.
    pub fn from_int(value: i64) -> Option<Self> {
        Some(match value {
            -1 => TokenType::Eof,
            0 => TokenType::Text,
            1 => TokenType::BlockStart,
            2 => TokenType::VarStart,
            3 => TokenType::BlockEnd,
            4 => TokenType::VarEnd,
            5 => TokenType::Name,
            6 => TokenType::Number,
            7 => TokenType::String,
            8 => TokenType::Operator,
            9 => TokenType::Punctuation,
            10 => TokenType::InterpolationStart,
            11 => TokenType::InterpolationEnd,
            12 => TokenType::Arrow,
            13 => TokenType::Spread,
            _ => return None,
        })
    }
}
