//! Precedence, associativity and node name of each operator.

use crate::token::Kind;

pub const ASSIGN: u8 = 11;
pub const NOT: u8 = 26;
pub const UNARY: u8 = 28;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Associativity {
    Left,
    Right,
    None,
}

pub struct BinaryOperator {
    pub precedence: u8,
    pub associativity: Associativity,
    pub node: &'static str,
}

pub fn binary(kind: Kind) -> Option<BinaryOperator> {
    use Associativity::{Left, None as Neither, Right};
    let (precedence, associativity, node) = match kind {
        Kind::LogicalOr => (4, Left, "ExprBinaryLogicalOr"),
        Kind::LogicalXor => (5, Left, "ExprBinaryLogicalXor"),
        Kind::LogicalAnd => (6, Left, "ExprBinaryLogicalAnd"),
        Kind::Coalesce => (13, Right, "ExprBinaryCoalesce"),
        Kind::BooleanOr => (14, Left, "ExprBinaryBooleanOr"),
        Kind::BooleanAnd => (15, Left, "ExprBinaryBooleanAnd"),
        Kind::Char(b'|') => (16, Left, "ExprBinaryBitwiseOr"),
        Kind::Char(b'^') => (17, Left, "ExprBinaryBitwiseXor"),
        Kind::Char(b'&') => (18, Left, "ExprBinaryBitwiseAnd"),
        Kind::IsEqual => (19, Neither, "ExprBinaryEqual"),
        Kind::IsNotEqual => (19, Neither, "ExprBinaryNotEqual"),
        Kind::IsIdentical => (19, Neither, "ExprBinaryIdentical"),
        Kind::IsNotIdentical => (19, Neither, "ExprBinaryNotIdentical"),
        Kind::Spaceship => (19, Neither, "ExprBinarySpaceship"),
        Kind::Char(b'<') => (20, Neither, "ExprBinarySmaller"),
        Kind::Char(b'>') => (20, Neither, "ExprBinaryGreater"),
        Kind::IsSmallerOrEqual => (20, Neither, "ExprBinarySmallerOrEqual"),
        Kind::IsGreaterOrEqual => (20, Neither, "ExprBinaryGreaterOrEqual"),
        Kind::Char(b'.') => (22, Left, "ExprBinaryConcat"),
        Kind::ShiftLeft => (23, Left, "ExprBinaryShiftLeft"),
        Kind::ShiftRight => (23, Left, "ExprBinaryShiftRight"),
        Kind::Char(b'+') => (24, Left, "ExprBinaryPlus"),
        Kind::Char(b'-') => (24, Left, "ExprBinaryMinus"),
        Kind::Char(b'*') => (25, Left, "ExprBinaryMul"),
        Kind::Char(b'/') => (25, Left, "ExprBinaryDiv"),
        Kind::Char(b'%') => (25, Left, "ExprBinaryMod"),
        Kind::Pow => (29, Right, "ExprBinaryPow"),
        _ => return None,
    };
    Some(BinaryOperator {
        precedence,
        associativity,
        node,
    })
}

/// The node name of an assignment.
pub fn assignment(kind: Kind) -> Option<&'static str> {
    Some(match kind {
        Kind::Char(b'=') => "ExprAssign",
        Kind::PlusEqual => "ExprAssignPlus",
        Kind::MinusEqual => "ExprAssignMinus",
        Kind::MulEqual => "ExprAssignMul",
        Kind::PowEqual => "ExprAssignPow",
        Kind::DivEqual => "ExprAssignDiv",
        Kind::ConcatEqual => "ExprAssignConcat",
        Kind::ModEqual => "ExprAssignMod",
        Kind::AndEqual => "ExprAssignBitwiseAnd",
        Kind::OrEqual => "ExprAssignBitwiseOr",
        Kind::XorEqual => "ExprAssignBitwiseXor",
        Kind::ShiftLeftEqual => "ExprAssignShiftLeft",
        Kind::ShiftRightEqual => "ExprAssignShiftRight",
        Kind::CoalesceEqual => "ExprAssignCoalesce",
        _ => return None,
    })
}
