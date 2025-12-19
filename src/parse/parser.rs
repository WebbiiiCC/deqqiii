use std::fmt::{Display, Formatter};

use chumsky::{Parser, select};
use chumsky::error::Simple;
use chumsky::prelude::{choice, just, recursive};

use crate::parse::lex::{ArrowType, Span, Token};
use crate::util::number::F64;
use crate::util::types::{DataType, StackAction, StackSide};

pub type Spanned<T> = (T, Span);

#[derive(Debug, Clone)]
pub enum Part {
    Use {
        path: String,
        alias: Option<(String, bool)>
    },
    Method {
        name: String,
        body: Vec<Instruction>,
        in_types: Vec<DataType>,
        out_types: Vec<DataType>
    }
}

#[derive(Debug, Clone)]
pub enum Instruction {
    PushNumber(F64, StackSide),
    PushBool(bool, StackSide),
    PushString(String, StackSide),
    ClearStack,
    Drop(StackSide),
    CallIntrisic(String),
    CallMethod(String),
    CallMethodWithParams(String, Vec<StackAction>),
    CallMethodWithReturn(String, Vec<StackAction>, Vec<Option<StackSide>>),
    If(StackAction, Vec<Instruction>),
    IfElse(StackAction, Vec<Instruction>, Vec<Instruction>),
    Loop(Vec<Instruction>),
    While(Option<Vec<Instruction>>, StackAction, Vec<Instruction>),
    Continue,
    Break,
    Return
}

impl From<ArrowType> for StackSide {
    fn from(value: ArrowType) -> Self {
        match value {
            ArrowType::Left => StackSide::Left,
            ArrowType::Right => StackSide::Right,
            ArrowType::WideLeft => StackSide::Left,
            ArrowType::WideRight => StackSide::Right,
            ArrowType::WideDoubleLeft => StackSide::Left,
            ArrowType::WideDoubleRight => StackSide::Right
        }
    }
}

pub fn parse() -> impl Parser<Token, Vec<Spanned<Part>>, Error=Simple<Token>> + Clone {
    let body = recursive(|expr| {
        let statics = select! {
            Token::Bool(b, arrow) => Instruction::PushBool(b, arrow.into()),
            Token::Number(num, arrow) => Instruction::PushNumber(num, arrow.into()),
            Token::String(s, arrow) => Instruction::PushString(s, arrow.into()),
            Token::DoubleMinus => Instruction::ClearStack,
            Token::Intrinsic(s) => Instruction::CallIntrisic(s),
            Token::Continue => Instruction::Continue,
            Token::Break => Instruction::Break,
            Token::Return => Instruction::Return
        };

        let params = just(Token::BracketOpen)
            .ignore_then(
                choice((
                    just(Token::Arrow(ArrowType::WideLeft)).map(|_| StackAction::Pop(StackSide::Left)),
                    just(Token::Arrow(ArrowType::WideRight)).map(|_| StackAction::Pop(StackSide::Right)),
                    just(Token::Arrow(ArrowType::WideDoubleLeft)).map(|_| StackAction::Peek(StackSide::Left)),
                    just(Token::Arrow(ArrowType::WideDoubleRight)).map(|_| StackAction::Peek(StackSide::Right))
                )).separated_by(just(Token::Comma))
            )
            .then_ignore(just(Token::BracketClose));
        let return_def = just(Token::BracketOpen)
            .ignore_then(
                choice((
                    just(Token::Arrow(ArrowType::WideLeft)).map(|_| Some(StackSide::Left)),
                    just(Token::Arrow(ArrowType::WideRight)).map(|_| Some(StackSide::Right)),
                    just(Token::Underscore).map(|_| None)
                )).separated_by(just(Token::Comma))
            )
            .then_ignore(just(Token::BracketClose));
        let call_method = select! {
                Token::Identifier(s) => s
            }
            .then(params.then(return_def.or_not()))
            .map(|(name, (in_types, out_types))| {
                if let Some(out_types) = out_types {
                    if !out_types.is_empty() {
                        return Instruction::CallMethodWithReturn(name, in_types, out_types);
                    }
                }
                if in_types.is_empty() {
                    Instruction::CallMethod(name)
                } else {
                    Instruction::CallMethodWithParams(name, in_types)
                }
            });

        let instr = statics.or(call_method.clone());

        let block = expr
            .repeated()
            .delimited_by(just(Token::ScopeOpen), just(Token::ScopeClose));

        let arrow_actions = choice((
            just(Token::Arrow(ArrowType::WideLeft)).map(|_| StackAction::Pop(StackSide::Left)),
            just(Token::Arrow(ArrowType::WideRight)).map(|_| StackAction::Pop(StackSide::Right)),
            just(Token::Arrow(ArrowType::WideDoubleLeft)).map(|_| StackAction::Peek(StackSide::Left)),
            just(Token::Arrow(ArrowType::WideDoubleRight)).map(|_| StackAction::Peek(StackSide::Right))
        ));
        let if_base = just(Token::If)
            .ignore_then(arrow_actions.clone())
            .then(block.clone());
        let if_else = if_base.clone()
            .then_ignore(just(Token::Else))
            .then(block.clone())
            .map(|((action, block_if), block_else)| Instruction::IfElse(action, block_if, block_else));
        let just_if = if_base.map(|(action, block)| Instruction::If(action, block));
        let ifs = if_else.or(just_if);

        let loops = just(Token::Loop)
            .ignore_then(block.clone())
            .map(|block| Instruction::Loop(block));

        let whiles = just(Token::While)
            .ignore_then(call_method.separated_by(just(Token::Comma)).then_ignore(just(Token::Comma)).or_not())
            .then(arrow_actions.clone())
            .then(block.clone())
            .map(|((instr, action), body)| Instruction::While(instr, action, body));

        let raw_arrows = select! {
            Token::Arrow(ArrowType::WideLeft) => Instruction::Drop(StackSide::Left),
            Token::Arrow(ArrowType::WideRight) => Instruction::Drop(StackSide::Right)
        };

        whiles.or(instr).or(ifs).or(loops).or(raw_arrows)
    });

    let body_closure = just(Token::ScopeOpen)
        .ignore_then(body.clone().repeated())
        .then_ignore(just(Token::ScopeClose));

    let data_type = select! {
        Token::Type(dt) => dt
    };
    let data_type_list = just(Token::BracketOpen)
        .ignore_then(data_type.separated_by(just(Token::Comma)))
        .then_ignore(just(Token::BracketClose));

    let empty_method = select! {
            Token::Identifier(name) => name
        }
        .then(body_closure.clone())
        .map(|(name, body)| Part::Method {
            name,
            body,
            in_types: vec![],
            out_types: vec![],
        });
    let param_method = select! {
            Token::Identifier(name) => name
        }
        .then(data_type_list.clone())
        .then(body_closure.clone())
        .map(|((name, in_types), body)| Part::Method {
            name,
            body,
            in_types,
            out_types: vec![]
        });
    let return_method = select! {
            Token::Identifier(name) => name
        }
        .then(data_type_list.clone())
        .then_ignore(just(Token::Arrow(ArrowType::WideRight)).or_not())
        .then(data_type_list.clone())
        .then(body_closure.clone())
        .map(|(((name, in_types), out_types), body)| Part::Method {
            name,
            body,
            in_types,
            out_types
        });
    let method = return_method.or(param_method).or(empty_method)
        .map_with_span(|s, span: Span| (s, span));

    let uses = select! {
        Token::Use(path, alias) => Part::Use { path, alias }
    }.map_with_span(|s, span: Span| (s, span));

    method.or(uses).repeated()
}

impl Display for Part {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Part::Method { name, in_types, out_types, .. } => write!(f, "Method({}, {:?}, {:?})", name, in_types, out_types),
            Part::Use { path, alias } => write!(f, "Use({}, {:?})", path, alias)
        }
    }
}