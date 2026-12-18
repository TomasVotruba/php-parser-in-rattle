//! Prints a tree in the same format as php-parser-in-go and php-parser-in-rust, so that their dumps can be compared.

use crate::ast::*;
use crate::operators;
use crate::printable::PRINTABLE;
use crate::token::{Kind, Position, Token, Tokens};

pub fn dump(source: &[u8], tokens: &Tokens, root: &Root) -> String {
    let mut dumper = Dumper {
        source,
        tokens,
        out: String::new(),
        indent: 0,
    };
    dumper.open("", "Root", root.position);
    dumper.statements(&root.statements);
    dumper.token("EndTkn", root.end);
    dumper.close();
    dumper.out
}

struct Dumper<'a> {
    source: &'a [u8],
    tokens: &'a Tokens,
    out: String,
    indent: usize,
}

impl<'a> Dumper<'a> {
    // ---- lines ----

    fn line(&mut self, text: &str) {
        for _ in 0..self.indent {
            self.out.push('\t');
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    /// Starts a node, after `key: ` unless the key is empty.
    fn open(&mut self, key: &str, node: &str, position: Position) {
        if key.is_empty() {
            self.line(&format!("&ast.{node}{{"));
        } else {
            self.line(&format!("{key}: &ast.{node}{{"));
        }
        self.indent += 1;
        self.position(position);
    }

    fn close(&mut self) {
        self.indent -= 1;
        self.line("},");
    }

    fn open_list(&mut self, key: &str) {
        self.line(&format!("{key}: []ast.Vertex{{"));
        self.indent += 1;
    }

    fn position(&mut self, position: Position) {
        self.line("Position: &position.Position{");
        self.indent += 1;
        self.line(&format!("StartLine: {},", position.start_line));
        self.line(&format!("EndLine:   {},", position.end_line));
        self.line(&format!("StartPos:  {},", position.start));
        self.line(&format!("EndPos:    {},", position.end));
        self.close();
    }

    fn value(&mut self, position: Position) {
        let source = self.source;
        let text = quote(&source[position.start as usize..position.end as usize]);
        self.line(&format!("Value: []byte({text}),"));
    }

    // ---- tokens ----

    fn token(&mut self, key: &str, index: TokenIndex) {
        self.line(&format!("{key}: &token.Token{{"));
        self.token_body(self.tokens.list[index]);
    }

    fn token_body(&mut self, token: Token) {
        self.indent += 1;
        if token.kind != Kind::EndOfFile {
            self.line(&format!("ID: token.{},", token.kind.name()));
            self.value(token.position);
            self.position(token.position);
        }
        if token.trivia_start < token.trivia_end {
            self.line("FreeFloating: []*token.Token{");
            self.indent += 1;
            for index in token.trivia_start..token.trivia_end {
                self.line("{");
                self.token_body(self.tokens.trivia[index]);
            }
            self.close();
        }
        self.close();
    }

    fn separators(&mut self, separators: &[TokenIndex]) {
        if separators.is_empty() {
            return;
        }
        self.line("SeparatorTkns: []*token.Token{");
        self.indent += 1;
        for &index in separators {
            self.line("{");
            self.token_body(self.tokens.list[index]);
        }
        self.close();
    }

    /// A node of one token, with that token's text as its value.
    fn leaf(&mut self, key: &str, node: &str, token_key: &str, index: TokenIndex) {
        let position = self.tokens.list[index].position;
        self.open(key, node, position);
        self.token(token_key, index);
        self.value(position);
        self.close();
    }

    // ---- statements ----

    fn statements(&mut self, statements: &[Statement]) {
        if statements.is_empty() {
            self.line("Stmts: []ast.Vertex{},");
            return;
        }
        self.open_list("Stmts");
        for statement in statements {
            self.statement("", statement);
        }
        self.close();
    }

    fn statement(&mut self, key: &str, statement: &Statement) {
        let position = statement.position;
        match &statement.kind {
            StatementKind::Nop { semicolon } => {
                self.open(key, "StmtNop", position);
                self.token("SemiColonTkn", *semicolon);
            }
            StatementKind::Echo {
                echo,
                expressions,
                separators,
                semicolon,
            } => {
                self.open(key, "StmtEcho", position);
                self.token("EchoTkn", *echo);
                self.open_list("Exprs");
                for expression in expressions {
                    self.expression("", expression);
                }
                self.close();
                self.separators(separators);
                self.token("SemiColonTkn", *semicolon);
            }
            StatementKind::Expression {
                expression,
                semicolon,
            } => {
                self.open(key, "StmtExpression", position);
                self.expression("Expr", expression);
                self.token("SemiColonTkn", *semicolon);
            }
            StatementKind::Return {
                keyword,
                expression,
                semicolon,
            } => {
                self.open(key, "StmtReturn", position);
                self.token("ReturnTkn", *keyword);
                if let Some(expression) = expression {
                    self.expression("Expr", expression);
                }
                self.token("SemiColonTkn", *semicolon);
            }
            StatementKind::Block(block) => {
                self.open(key, "StmtStmtList", position);
                self.block(block);
            }
            StatementKind::If {
                branch,
                else_ifs,
                otherwise,
            } => {
                self.open(key, "StmtIf", position);
                self.branch("IfTkn", branch);
                if !else_ifs.is_empty() {
                    self.open_list("ElseIf");
                    for else_if in else_ifs {
                        self.open("", "StmtElseIf", else_if.position);
                        self.branch("ElseIfTkn", else_if);
                        self.close();
                    }
                    self.close();
                }
                if let Some(otherwise) = otherwise {
                    self.open("Else", "StmtElse", otherwise.position);
                    self.token("ElseTkn", otherwise.keyword);
                    self.statement("Stmt", &otherwise.body);
                    self.close();
                }
            }
            StatementKind::While(branch) => {
                self.open(key, "StmtWhile", position);
                self.branch("WhileTkn", branch);
            }
            StatementKind::Function(function) => {
                self.open(key, "StmtFunction", position);
                self.function(function);
            }
        }
        self.close();
    }

    fn block(&mut self, block: &Block) {
        self.token("OpenCurlyBracketTkn", block.open);
        self.statements(&block.statements);
        self.token("CloseCurlyBracketTkn", block.close);
    }

    fn branch(&mut self, keyword: &str, branch: &Branch) {
        self.token(keyword, branch.keyword);
        self.token("OpenParenthesisTkn", branch.open);
        self.expression("Cond", &branch.condition);
        self.token("CloseParenthesisTkn", branch.close);
        self.statement("Stmt", &branch.body);
    }

    fn function(&mut self, function: &Function) {
        self.token("FunctionTkn", function.keyword);
        self.leaf("Name", "Identifier", "IdentifierTkn", function.name);
        self.token("OpenParenthesisTkn", function.open);
        if !function.parameters.is_empty() {
            self.open_list("Params");
            for parameter in &function.parameters {
                self.open("", "Parameter", parameter.position);
                self.variable("Var", parameter.variable);
                if let Some(default) = &parameter.default {
                    self.token("EqualTkn", default.equal);
                    self.expression("DefaultValue", &default.expression);
                }
                self.close();
            }
            self.close();
        }
        self.separators(&function.separators);
        self.token("CloseParenthesisTkn", function.close);
        self.block(&function.body);
    }

    // ---- expressions ----

    fn variable(&mut self, key: &str, index: TokenIndex) {
        self.open(key, "ExprVariable", self.tokens.list[index].position);
        self.leaf("Name", "Identifier", "IdentifierTkn", index);
        self.close();
    }

    fn name(&mut self, key: &str, index: TokenIndex) {
        self.open(key, "Name", self.tokens.list[index].position);
        self.open_list("Parts");
        self.leaf("", "NamePart", "StringTkn", index);
        self.close();
        self.close();
    }

    fn expression(&mut self, key: &str, expression: &Expression) {
        let position = expression.position;
        match &expression.kind {
            ExpressionKind::Variable(token) => self.variable(key, *token),
            ExpressionKind::Integer(token) => self.leaf(key, "ScalarLnumber", "NumberTkn", *token),
            ExpressionKind::Float(token) => self.leaf(key, "ScalarDnumber", "NumberTkn", *token),
            ExpressionKind::QuotedString(token) => {
                self.leaf(key, "ScalarString", "StringTkn", *token)
            }
            ExpressionKind::Name(token) => {
                self.open(key, "ExprConstFetch", position);
                self.name("Const", *token);
                self.close();
            }
            ExpressionKind::Brackets {
                open,
                expression,
                close,
            } => {
                self.open(key, "ExprBrackets", position);
                self.token("OpenParenthesisTkn", *open);
                self.expression("Expr", expression);
                self.token("CloseParenthesisTkn", *close);
                self.close();
            }
            ExpressionKind::Unary { operator, operand } => {
                let (node, token_key) = match self.tokens.list[*operator].kind {
                    Kind::Char(b'+') => ("ExprUnaryPlus", "PlusTkn"),
                    Kind::Char(b'-') => ("ExprUnaryMinus", "MinusTkn"),
                    _ => ("ExprBooleanNot", "ExclamationTkn"),
                };
                self.open(key, node, position);
                self.token(token_key, *operator);
                self.expression("Expr", operand);
                self.close();
            }
            ExpressionKind::Binary {
                left,
                operator,
                right,
            } => {
                let node = match operators::binary(self.tokens.list[*operator].kind) {
                    Some(operator) => operator.node,
                    None => unreachable!(),
                };
                self.open(key, node, position);
                self.expression("Left", left);
                self.token("OpTkn", *operator);
                self.expression("Right", right);
                self.close();
            }
            ExpressionKind::Assign {
                target,
                operator,
                value,
            } => {
                let node = match operators::assignment(self.tokens.list[*operator].kind) {
                    Some(node) => node,
                    None => unreachable!(),
                };
                self.open(key, node, position);
                self.expression("Var", target);
                self.token("EqualTkn", *operator);
                self.expression("Expr", value);
                self.close();
            }
            ExpressionKind::Call {
                callee,
                open,
                arguments,
                separators,
                close,
            } => {
                self.open(key, "ExprFunctionCall", position);
                match &callee.kind {
                    ExpressionKind::Name(token) => self.name("Function", *token),
                    _ => self.expression("Function", callee),
                }
                self.token("OpenParenthesisTkn", *open);
                if !arguments.is_empty() {
                    self.open_list("Args");
                    for argument in arguments {
                        self.open("", "Argument", argument.position);
                        self.expression("Expr", argument);
                        self.close();
                    }
                    self.close();
                }
                self.separators(separators);
                self.token("CloseParenthesisTkn", *close);
                self.close();
            }
        }
    }
}

/// The bytes as a Go string literal, like `strconv.Quote`.
fn quote(bytes: &[u8]) -> String {
    let mut out = String::from("\"");
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte < 0x80 {
            match byte {
                b'"' => out.push_str("\\\""),
                b'\\' => out.push_str("\\\\"),
                0x07 => out.push_str("\\a"),
                0x08 => out.push_str("\\b"),
                0x0c => out.push_str("\\f"),
                b'\n' => out.push_str("\\n"),
                b'\r' => out.push_str("\\r"),
                b'\t' => out.push_str("\\t"),
                0x0b => out.push_str("\\v"),
                0x20..=0x7e => out.push(byte as char),
                _ => out.push_str(&format!("\\x{byte:02x}")),
            }
            index += 1;
            continue;
        }
        match decode(bytes, index) {
            Some((character, width)) => {
                let code = character as u32;
                if is_printable(code) {
                    out.push(character);
                } else if code < 0x10000 {
                    out.push_str(&format!("\\u{code:04x}"));
                } else {
                    out.push_str(&format!("\\U{code:08x}"));
                }
                index += width;
            }
            None => {
                out.push_str(&format!("\\x{byte:02x}"));
                index += 1;
            }
        }
    }
    out.push('"');
    out
}

/// The character of several bytes at `index` and its length, if it is valid UTF-8.
fn decode(bytes: &[u8], index: usize) -> Option<(char, usize)> {
    let width = match bytes[index] {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return None,
    };
    if index + width > bytes.len() {
        return None;
    }
    match std::str::from_utf8(&bytes[index..index + width]) {
        Ok(text) => text.chars().next().map(|character| (character, width)),
        Err(_) => None,
    }
}

fn is_printable(code: u32) -> bool {
    for &(start, end) in PRINTABLE.iter() {
        if code <= end {
            return code >= start;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_like_go() {
        assert_eq!(quote(b"a\"\\\n\x01"), "\"a\\\"\\\\\\n\\x01\"");
        assert_eq!(quote("é".as_bytes()), "\"é\"");
        assert_eq!(quote("\u{200b}".as_bytes()), "\"\\u200b\"");
        assert_eq!(quote(b"\xff"), "\"\\xff\"");
    }
}
