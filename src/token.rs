/// 1-based lines and 0-based byte offsets, -1 where a node has no tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub start_line: i32,
    pub end_line: i32,
    pub start: i32,
    pub end: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    EndOfFile,
    /// A token of one character, such as `;`.
    Char(u8),
    OpenTag,
    Whitespace,
    Comment,
    DocComment,
    Variable,
    /// A bare name, `T_STRING` in PHP.
    Name,
    Integer,
    Float,
    QuotedString,
    Echo,
    If,
    ElseIf,
    Else,
    While,
    Function,
    Return,
    LogicalOr,
    LogicalXor,
    LogicalAnd,
    Coalesce,
    BooleanOr,
    BooleanAnd,
    IsEqual,
    IsNotEqual,
    IsIdentical,
    IsNotIdentical,
    Spaceship,
    IsSmallerOrEqual,
    IsGreaterOrEqual,
    ShiftLeft,
    ShiftRight,
    Pow,
    PlusEqual,
    MinusEqual,
    MulEqual,
    PowEqual,
    DivEqual,
    ConcatEqual,
    ModEqual,
    AndEqual,
    OrEqual,
    XorEqual,
    ShiftLeftEqual,
    ShiftRightEqual,
    CoalesceEqual,
    /// Valid PHP that this parser doesn't support yet. No grammar rule accepts it.
    Unsupported,
}

impl Kind {
    /// The name in PHP's tokenizer.
    pub fn name(self) -> String {
        let name = match self {
            Kind::EndOfFile => "end of file",
            Kind::Char(character) => return format!("ID({character})"),
            Kind::OpenTag => "T_OPEN_TAG",
            Kind::Whitespace => "T_WHITESPACE",
            Kind::Comment => "T_COMMENT",
            Kind::DocComment => "T_DOC_COMMENT",
            Kind::Variable => "T_VARIABLE",
            Kind::Name => "T_STRING",
            Kind::Integer => "T_LNUMBER",
            Kind::Float => "T_DNUMBER",
            Kind::QuotedString => "T_CONSTANT_ENCAPSED_STRING",
            Kind::Echo => "T_ECHO",
            Kind::If => "T_IF",
            Kind::ElseIf => "T_ELSEIF",
            Kind::Else => "T_ELSE",
            Kind::While => "T_WHILE",
            Kind::Function => "T_FUNCTION",
            Kind::Return => "T_RETURN",
            Kind::LogicalOr => "T_LOGICAL_OR",
            Kind::LogicalXor => "T_LOGICAL_XOR",
            Kind::LogicalAnd => "T_LOGICAL_AND",
            Kind::Coalesce => "T_COALESCE",
            Kind::BooleanOr => "T_BOOLEAN_OR",
            Kind::BooleanAnd => "T_BOOLEAN_AND",
            Kind::IsEqual => "T_IS_EQUAL",
            Kind::IsNotEqual => "T_IS_NOT_EQUAL",
            Kind::IsIdentical => "T_IS_IDENTICAL",
            Kind::IsNotIdentical => "T_IS_NOT_IDENTICAL",
            Kind::Spaceship => "T_SPACESHIP",
            Kind::IsSmallerOrEqual => "T_IS_SMALLER_OR_EQUAL",
            Kind::IsGreaterOrEqual => "T_IS_GREATER_OR_EQUAL",
            Kind::ShiftLeft => "T_SL",
            Kind::ShiftRight => "T_SR",
            Kind::Pow => "T_POW",
            Kind::PlusEqual => "T_PLUS_EQUAL",
            Kind::MinusEqual => "T_MINUS_EQUAL",
            Kind::MulEqual => "T_MUL_EQUAL",
            Kind::PowEqual => "T_POW_EQUAL",
            Kind::DivEqual => "T_DIV_EQUAL",
            Kind::ConcatEqual => "T_CONCAT_EQUAL",
            Kind::ModEqual => "T_MOD_EQUAL",
            Kind::AndEqual => "T_AND_EQUAL",
            Kind::OrEqual => "T_OR_EQUAL",
            Kind::XorEqual => "T_XOR_EQUAL",
            Kind::ShiftLeftEqual => "T_SL_EQUAL",
            Kind::ShiftRightEqual => "T_SR_EQUAL",
            Kind::CoalesceEqual => "T_COALESCE_EQUAL",
            Kind::Unsupported => "unsupported syntax",
        };
        name.to_string()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Token {
    pub kind: Kind,
    pub position: Position,
    /// The whitespace and comments before it, as a range of `Tokens::trivia`.
    pub trivia_start: usize,
    pub trivia_end: usize,
}

/// All tokens of a file. The last one is always `Kind::EndOfFile`.
#[derive(Debug)]
pub struct Tokens {
    pub list: Vec<Token>,
    pub trivia: Vec<Token>,
}

#[derive(Debug, PartialEq)]
pub struct ParseError {
    pub line: i32,
    pub message: String,
}
