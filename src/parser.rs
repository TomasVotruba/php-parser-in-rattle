//! Recursive descent for statements, and precedence climbing for expressions.

use crate::ast::*;
use crate::operators::{self, Associativity};
use crate::token::{Kind, ParseError, Position, Token, Tokens};

type Result<T> = std::result::Result<T, ParseError>;

pub fn parse(tokens: &Tokens) -> Result<Root> {
    let mut parser = Parser {
        tokens: &tokens.list,
        index: 0,
    };
    let statements = parser.statements(Kind::EndOfFile)?;
    let nowhere = Position {
        start_line: -1,
        end_line: -1,
        start: -1,
        end: -1,
    };
    let position = match (statements.first(), statements.last()) {
        (Some(first), Some(last)) => join(first.position, last.position),
        _ => nowhere,
    };
    Ok(Root {
        position,
        statements,
        end: parser.index,
    })
}

struct Parser<'a> {
    tokens: &'a [Token],
    index: usize,
}

/// From the start of the first position to the end of the second.
fn join(start: Position, end: Position) -> Position {
    Position {
        start_line: start.start_line,
        end_line: end.end_line,
        start: start.start,
        end: end.end,
    }
}

impl<'a> Parser<'a> {
    fn kind(&self) -> Kind {
        self.tokens[self.index].kind
    }

    fn next_kind(&self) -> Kind {
        if self.index + 1 < self.tokens.len() {
            self.tokens[self.index + 1].kind
        } else {
            Kind::EndOfFile
        }
    }

    /// Takes the current token. The one at the end of the file stays current.
    fn bump(&mut self) -> TokenIndex {
        let index = self.index;
        if index + 1 < self.tokens.len() {
            self.index += 1;
        }
        index
    }

    fn expect(&mut self, kind: Kind) -> Result<TokenIndex> {
        if self.kind() == kind {
            Ok(self.bump())
        } else {
            Err(self.unexpected())
        }
    }

    fn unexpected(&self) -> ParseError {
        let token = self.tokens[self.index];
        let name = match token.kind {
            Kind::Char(character) => format!("'{}'", character as char),
            Kind::Unsupported => "syntax that is not supported yet".to_string(),
            kind => kind.name(),
        };
        ParseError {
            line: token.position.start_line,
            message: format!("unexpected {name}"),
        }
    }

    fn position(&self, token: TokenIndex) -> Position {
        self.tokens[token].position
    }

    fn span(&self, start: TokenIndex, end: TokenIndex) -> Position {
        join(self.position(start), self.position(end))
    }

    // ---- statements ----

    /// Statements up to `end`, which stays the current token.
    fn statements(&mut self, end: Kind) -> Result<Vec<Statement>> {
        let mut statements = Vec::new();
        while self.kind() != end {
            let is_function = self.kind() == Kind::Function && self.next_kind() == Kind::Name;
            let statement = if is_function {
                self.function()?
            } else {
                self.statement()?
            };
            statements.push(statement);
        }
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Statement> {
        match self.kind() {
            Kind::Char(b'{') => {
                let block = self.block()?;
                Ok(Statement {
                    position: self.span(block.open, block.close),
                    kind: StatementKind::Block(block),
                })
            }
            Kind::Char(b';') => {
                let semicolon = self.bump();
                Ok(Statement {
                    position: self.position(semicolon),
                    kind: StatementKind::Nop { semicolon },
                })
            }
            Kind::Echo => self.echo(),
            Kind::Return => self.return_statement(),
            Kind::If => self.if_statement(),
            Kind::While => {
                let branch = self.branch()?;
                Ok(Statement {
                    position: branch.position,
                    kind: StatementKind::While(Box::new(branch)),
                })
            }
            _ => {
                let expression = self.expression(0)?;
                let semicolon = self.expect(Kind::Char(b';'))?;
                Ok(Statement {
                    position: join(expression.position, self.position(semicolon)),
                    kind: StatementKind::Expression {
                        expression,
                        semicolon,
                    },
                })
            }
        }
    }

    fn block(&mut self) -> Result<Block> {
        let open = self.expect(Kind::Char(b'{'))?;
        let statements = self.statements(Kind::Char(b'}'))?;
        let close = self.expect(Kind::Char(b'}'))?;
        Ok(Block {
            open,
            statements,
            close,
        })
    }

    fn echo(&mut self) -> Result<Statement> {
        let echo = self.bump();
        let mut expressions = vec![self.expression(0)?];
        let mut separators = Vec::new();
        while self.kind() == Kind::Char(b',') {
            separators.push(self.bump());
            expressions.push(self.expression(0)?);
        }
        let semicolon = self.expect(Kind::Char(b';'))?;
        Ok(Statement {
            position: self.span(echo, semicolon),
            kind: StatementKind::Echo {
                echo,
                expressions,
                separators,
                semicolon,
            },
        })
    }

    fn return_statement(&mut self) -> Result<Statement> {
        let keyword = self.bump();
        let expression = if self.kind() == Kind::Char(b';') {
            None
        } else {
            Some(self.expression(0)?)
        };
        let semicolon = self.expect(Kind::Char(b';'))?;
        Ok(Statement {
            position: self.span(keyword, semicolon),
            kind: StatementKind::Return {
                keyword,
                expression,
                semicolon,
            },
        })
    }

    fn if_statement(&mut self) -> Result<Statement> {
        let branch = self.branch()?;
        let mut position = branch.position;

        let mut else_ifs = Vec::new();
        while self.kind() == Kind::ElseIf {
            let else_if = self.branch()?;
            position = join(position, else_if.position);
            else_ifs.push(else_if);
        }

        let mut otherwise = None;
        if self.kind() == Kind::Else {
            let keyword = self.bump();
            let body = self.statement()?;
            position = join(position, body.position);
            otherwise = Some(Box::new(Else {
                position: join(self.position(keyword), body.position),
                keyword,
                body,
            }));
        }

        Ok(Statement {
            position,
            kind: StatementKind::If {
                branch: Box::new(branch),
                else_ifs,
                otherwise,
            },
        })
    }

    /// A keyword, a condition in parentheses and a body.
    fn branch(&mut self) -> Result<Branch> {
        let keyword = self.bump();
        let open = self.expect(Kind::Char(b'('))?;
        let condition = self.expression(0)?;
        let close = self.expect(Kind::Char(b')'))?;
        let body = self.statement()?;
        Ok(Branch {
            position: join(self.position(keyword), body.position),
            keyword,
            open,
            condition,
            close,
            body,
        })
    }

    fn function(&mut self) -> Result<Statement> {
        let keyword = self.bump();
        let name = self.expect(Kind::Name)?;
        let open = self.expect(Kind::Char(b'('))?;
        let mut parameters = Vec::new();
        let mut separators = Vec::new();
        while self.kind() != Kind::Char(b')') {
            parameters.push(self.parameter()?);
            if self.kind() != Kind::Char(b',') {
                break;
            }
            separators.push(self.bump());
        }
        let close = self.expect(Kind::Char(b')'))?;
        let body = self.block()?;
        Ok(Statement {
            position: self.span(keyword, body.close),
            kind: StatementKind::Function(Box::new(Function {
                keyword,
                name,
                open,
                parameters,
                separators,
                close,
                body,
            })),
        })
    }

    fn parameter(&mut self) -> Result<Parameter> {
        let variable = self.expect(Kind::Variable)?;
        let mut position = self.position(variable);
        let mut default = None;
        if self.kind() == Kind::Char(b'=') {
            let equal = self.bump();
            let expression = self.expression(0)?;
            position = join(position, expression.position);
            default = Some(DefaultValue { equal, expression });
        }
        Ok(Parameter {
            position,
            variable,
            default,
        })
    }

    // ---- expressions ----

    /// An expression whose operators bind tighter than `minimum`.
    fn expression(&mut self, minimum: u8) -> Result<Expression> {
        let mut left = self.operand()?;
        while let Some(operator) = operators::binary(self.kind()) {
            if operator.precedence < minimum {
                break;
            }
            if operator.precedence == minimum {
                match operator.associativity {
                    Associativity::Left => break,
                    Associativity::None => return Err(self.unexpected()),
                    Associativity::Right => {}
                }
            }
            let token = self.bump();
            let right = self.expression(operator.precedence)?;
            left = Expression {
                position: join(left.position, right.position),
                kind: ExpressionKind::Binary {
                    left: Box::new(left),
                    operator: token,
                    right: Box::new(right),
                },
            };
        }
        Ok(left)
    }

    fn operand(&mut self) -> Result<Expression> {
        match self.kind() {
            Kind::Char(b'+') | Kind::Char(b'-') => self.unary(operators::UNARY),
            Kind::Char(b'!') => self.unary(operators::NOT),
            Kind::Integer => Ok(self.leaf(ExpressionKind::Integer(self.index))),
            Kind::Float => Ok(self.leaf(ExpressionKind::Float(self.index))),
            _ => self.variable_or_call(),
        }
    }

    fn unary(&mut self, precedence: u8) -> Result<Expression> {
        let operator = self.bump();
        let operand = self.expression(precedence)?;
        Ok(Expression {
            position: join(self.position(operator), operand.position),
            kind: ExpressionKind::Unary {
                operator,
                operand: Box::new(operand),
            },
        })
    }

    /// An expression of just the current token.
    fn leaf(&mut self, kind: ExpressionKind) -> Expression {
        let token = self.bump();
        Expression {
            position: self.position(token),
            kind,
        }
    }

    /// What can be called or assigned to, with all its calls and an assignment.
    fn variable_or_call(&mut self) -> Result<Expression> {
        let mut expression = match self.kind() {
            Kind::Variable => self.leaf(ExpressionKind::Variable(self.index)),
            Kind::QuotedString => self.leaf(ExpressionKind::QuotedString(self.index)),
            Kind::Name => self.leaf(ExpressionKind::Name(self.index)),
            Kind::Char(b'(') => self.brackets()?,
            _ => return Err(self.unexpected()),
        };
        while self.kind() == Kind::Char(b'(') {
            expression = self.call(expression)?;
        }

        let is_assignable = matches!(
            expression.kind,
            ExpressionKind::Variable(_) | ExpressionKind::Call { .. }
        );
        if !is_assignable || operators::assignment(self.kind()).is_none() {
            return Ok(expression);
        }
        let operator = self.bump();
        let value = self.expression(operators::ASSIGN)?;
        Ok(Expression {
            position: join(expression.position, value.position),
            kind: ExpressionKind::Assign {
                target: Box::new(expression),
                operator,
                value: Box::new(value),
            },
        })
    }

    fn brackets(&mut self) -> Result<Expression> {
        let open = self.bump();
        let expression = self.expression(0)?;
        let close = self.expect(Kind::Char(b')'))?;
        Ok(Expression {
            position: self.span(open, close),
            kind: ExpressionKind::Brackets {
                open,
                expression: Box::new(expression),
                close,
            },
        })
    }

    fn call(&mut self, callee: Expression) -> Result<Expression> {
        let open = self.bump();
        let mut arguments = Vec::new();
        let mut separators = Vec::new();
        while self.kind() != Kind::Char(b')') {
            arguments.push(self.expression(0)?);
            if self.kind() != Kind::Char(b',') {
                break;
            }
            separators.push(self.bump());
        }
        let close = self.expect(Kind::Char(b')'))?;
        Ok(Expression {
            position: join(callee.position, self.position(close)),
            kind: ExpressionKind::Call {
                callee: Box::new(callee),
                open,
                arguments,
                separators,
                close,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    /// The expression with each operation in parentheses.
    fn grouped(code: &str) -> String {
        let source = format!("<?php {code};");
        let tokens = lex(source.as_bytes()).unwrap();
        let root = parse(&tokens).unwrap();
        match &root.statements[0].kind {
            StatementKind::Expression { expression, .. } => show(&source, &tokens, expression),
            _ => panic!("not an expression"),
        }
    }

    fn text(source: &str, tokens: &Tokens, token: TokenIndex) -> String {
        let position = tokens.list[token].position;
        source[position.start as usize..position.end as usize].to_string()
    }

    fn show(source: &str, tokens: &Tokens, expression: &Expression) -> String {
        let show = |expression| show(source, tokens, expression);
        match &expression.kind {
            ExpressionKind::Variable(token)
            | ExpressionKind::Integer(token)
            | ExpressionKind::Float(token)
            | ExpressionKind::QuotedString(token)
            | ExpressionKind::Name(token) => text(source, tokens, *token),
            ExpressionKind::Brackets { expression, .. } => show(expression),
            ExpressionKind::Unary { operator, operand } => {
                format!("({}{})", text(source, tokens, *operator), show(operand))
            }
            ExpressionKind::Binary { left, operator, right } => {
                let operator = text(source, tokens, *operator);
                format!("({} {operator} {})", show(left), show(right))
            }
            ExpressionKind::Assign { target, operator, value } => {
                let operator = text(source, tokens, *operator);
                format!("({} {operator} {})", show(target), show(value))
            }
            ExpressionKind::Call { callee, .. } => format!("{}()", show(callee)),
        }
    }

    fn error(source: &str) -> ParseError {
        let tokens = lex(source.as_bytes()).unwrap();
        parse(&tokens).unwrap_err()
    }

    #[test]
    fn precedence() {
        assert_eq!(grouped("$a + $b * $c"), "($a + ($b * $c))");
        assert_eq!(grouped("$a - $b - $c"), "(($a - $b) - $c)");
        assert_eq!(grouped("$a ** $b ** $c"), "($a ** ($b ** $c))");
        assert_eq!(grouped("-$a ** 2"), "(-($a ** 2))");
        assert_eq!(grouped("!$a = $b and $c"), "((!($a = $b)) and $c)");
        assert_eq!(grouped("$a . $b + $c"), "($a . ($b + $c))");
    }

    #[test]
    fn errors() {
        assert_eq!(error("<?php\n$a == $b == $c;").line, 2);
        assert_eq!(error("<?php echo 1").message, "unexpected end of file");
        assert_eq!(error("<?php class A {}").message, "unexpected syntax that is not supported yet");
        assert_eq!(error("<?php {").message, "unexpected end of file");
    }
}
