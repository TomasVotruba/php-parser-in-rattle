use crate::token::Position;

/// An index into `Tokens::list`.
pub type TokenIndex = usize;

#[derive(Debug)]
pub struct Root {
    pub position: Position,
    pub statements: Vec<Statement>,
    pub end: TokenIndex,
}

#[derive(Debug)]
pub struct Statement {
    pub position: Position,
    pub kind: StatementKind,
}

#[derive(Debug)]
pub enum StatementKind {
    Nop {
        semicolon: TokenIndex,
    },
    Echo {
        echo: TokenIndex,
        expressions: Vec<Expression>,
        separators: Vec<TokenIndex>,
        semicolon: TokenIndex,
    },
    Expression {
        expression: Expression,
        semicolon: TokenIndex,
    },
    Return {
        keyword: TokenIndex,
        expression: Option<Expression>,
        semicolon: TokenIndex,
    },
    Block(Block),
    If {
        branch: Box<Branch>,
        else_ifs: Vec<Branch>,
        otherwise: Option<Box<Else>>,
    },
    While(Box<Branch>),
    Function(Box<Function>),
}

#[derive(Debug)]
pub struct Block {
    pub open: TokenIndex,
    pub statements: Vec<Statement>,
    pub close: TokenIndex,
}

/// `if`, `elseif` or `while`, with its condition and body.
#[derive(Debug)]
pub struct Branch {
    pub position: Position,
    pub keyword: TokenIndex,
    pub open: TokenIndex,
    pub condition: Expression,
    pub close: TokenIndex,
    pub body: Statement,
}

#[derive(Debug)]
pub struct Else {
    pub position: Position,
    pub keyword: TokenIndex,
    pub body: Statement,
}

#[derive(Debug)]
pub struct Function {
    pub keyword: TokenIndex,
    pub name: TokenIndex,
    pub open: TokenIndex,
    pub parameters: Vec<Parameter>,
    pub separators: Vec<TokenIndex>,
    pub close: TokenIndex,
    pub body: Block,
}

#[derive(Debug)]
pub struct Parameter {
    pub position: Position,
    pub variable: TokenIndex,
    pub default: Option<DefaultValue>,
}

#[derive(Debug)]
pub struct DefaultValue {
    pub equal: TokenIndex,
    pub expression: Expression,
}

#[derive(Debug)]
pub struct Expression {
    pub position: Position,
    pub kind: ExpressionKind,
}

#[derive(Debug)]
pub enum ExpressionKind {
    Variable(TokenIndex),
    Integer(TokenIndex),
    Float(TokenIndex),
    QuotedString(TokenIndex),
    /// A constant, or the name of a called function.
    Name(TokenIndex),
    Brackets {
        open: TokenIndex,
        expression: Box<Expression>,
        close: TokenIndex,
    },
    /// The operator's token tells which operation it is, here and below.
    Unary {
        operator: TokenIndex,
        operand: Box<Expression>,
    },
    Binary {
        left: Box<Expression>,
        operator: TokenIndex,
        right: Box<Expression>,
    },
    Assign {
        target: Box<Expression>,
        operator: TokenIndex,
        value: Box<Expression>,
    },
    Call {
        callee: Box<Expression>,
        open: TokenIndex,
        arguments: Vec<Expression>,
        separators: Vec<TokenIndex>,
        close: TokenIndex,
    },
}
