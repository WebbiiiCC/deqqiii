use std::fmt::{Display, Formatter};

use chumsky::{Parser, text};
use chumsky::error::Simple;
use chumsky::prelude::{any, choice, filter, just, take_until};
use chumsky::text::TextParser;
use crate::lang::lang;
use crate::util::number::F64;
use crate::util::types::DataType;

pub type Span = std::ops::Range<usize>;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Token {
    Arrow(ArrowType),
    Number(F64, ArrowType),
    Bool(bool, ArrowType),
    String(String, ArrowType),
    DoubleMinus,
    BracketOpen,
    BracketClose,
    ScopeOpen,
    ScopeClose,
    Comma,
    Identifier(String),
    If,
    Else,
    Loop,
    While,
    Continue,
    Break,
    Return,
    Underscore,
    QuestionMark,
    Type(DataType),
    Intrinsic(String),
    Use(String, Option<(String, bool)>),
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum ArrowType {
    Left,
    Right,
    WideLeft,
    WideRight,
    WideDoubleLeft,
    WideDoubleRight,
}

impl ArrowType {
    pub fn is_wide(&self) -> bool {
        *self == ArrowType::WideDoubleLeft || *self == ArrowType::WideDoubleRight
    }
}

pub fn lex(lang_id: &str) -> impl Parser<char, Vec<(Token, Span)>, Error=Simple<char>> {
    let frac = just('.').chain(text::digits(10));

    let just_frac_left = just('<')
        .chain(frac.clone())
        .collect::<String>()
        .map(|s| String::from("0".to_owned() + s.as_str()))
        .from_str()
        .unwrapped()
        .map(|n| Token::Number(n, ArrowType::Left));
    let just_frac_right = frac.clone()
        .then_ignore(just('>'))
        .collect::<String>()
        .map(|s| String::from("0".to_owned() + s.as_str()))
        .from_str()
        .unwrapped()
        .map(|n| Token::Number(n, ArrowType::Right));
    let just_frac = just_frac_left.or(just_frac_right);

    let signed_num_base = just('-').or(just('+')).or_not()
        .chain::<char, _, _>(text::int(10))
        .chain::<char, _, _>(frac.or_not().flatten());
    let signed_num_left = just('<')
        .ignore_then(signed_num_base.clone())
        .collect::<String>()
        .from_str()
        .unwrapped()
        .map(|n| Token::Number(n, ArrowType::Left));
    let signed_num_right = signed_num_base.clone()
        .then_ignore(just('>'))
        .collect::<String>()
        .from_str()
        .unwrapped()
        .map(|n| Token::Number(n, ArrowType::Right));
    let signed_num = signed_num_left.or(signed_num_right);

    let hex_num_base = just('-').or(just('+')).or_not()
        .then_ignore(just(lang(lang_id, "ID_NUM_HEX")))
        .chain(filter(|c| *c == '0').repeated())
        .chain::<char, _, _>(text::int(16));
    let hex_num_left = just('<')
        .ignore_then(hex_num_base.clone())
        .collect::<String>()
        .map(|s| i64::from_str_radix(s.as_str(), 16))
        .unwrapped()
        .map(|n| Token::Number((n as f64).into(), ArrowType::Left));
    let hex_num_right = hex_num_base.clone()
        .then_ignore(just('>'))
        .collect::<String>()
        .map(|s| i64::from_str_radix(s.as_str(), 16))
        .unwrapped()
        .map(|n| Token::Number((n as f64).into(), ArrowType::Right));
    let hex_num = hex_num_left.or(hex_num_right);

    let num = just_frac.or(signed_num).or(hex_num);

    let escape = just('\\')
        .ignore_then(
            just('\\')
                .or(just('\''))
                .or(just('"'))
                .or(just(lang(lang_id, "KW_ESC_NEWLINE").chars().next().unwrap()).to('\n'))
                .or(just(lang(lang_id, "KW_ESC_CARRIAGE_RETURN").chars().next().unwrap()).to('\r'))
                .or(just(lang(lang_id, "KW_ESC_TAB").chars().next().unwrap()).to('\t'))
                .or(just('0').to('\0'))
        );
    let str_base = just('"')
        .ignore_then(filter(|c| *c != '\\' && *c != '\"').or(escape).repeated())
        .then_ignore(just('"'));
    let str_left = just('<')
        .ignore_then(str_base.clone())
        .collect::<String>()
        .map(|s| Token::String(s, ArrowType::Left));
    let str_right = str_base.clone()
        .then_ignore(just('>'))
        .collect::<String>()
        .map(|s| Token::String(s, ArrowType::Right));
    let str = str_left.or(str_right);

    let bool_base = choice((
        just(lang(lang_id, "KW_BOOL_TRUE")).map(|_| true),
        just(lang(lang_id, "KW_BOOL_FALSE")).map(|_| false)
    ));
    let bool_left = just('<').ignore_then(bool_base.clone()).map(|b| Token::Bool(b, ArrowType::Left));
    let bool_right = bool_base.clone().then_ignore(just('>')).map(|b| Token::Bool(b, ArrowType::Right));
    let bool = bool_left.or(bool_right);

    let statics = choice((
        just(lang(lang_id, "KW_IF")).map(|_| Token::If),
        just(lang(lang_id, "KW_ELSE")).map(|_| Token::Else),
        just(lang(lang_id, "KW_LOOP")).map(|_| Token::Loop),
        just(lang(lang_id, "KW_WHILE")).map(|_| Token::While),
        just(lang(lang_id, "KW_CONTINUE")).map(|_| Token::Continue),
        just(lang(lang_id, "KW_BREAK")).map(|_| Token::Break),
        just(lang(lang_id, "KW_RETURN")).map(|_| Token::Return),
        just("(").map(|_| Token::BracketOpen),
        just(")").map(|_| Token::BracketClose),
        just("{").map(|_| Token::ScopeOpen),
        just("}").map(|_| Token::ScopeClose),
        just("_").map(|_| Token::Underscore),
        just("?").map(|_| Token::QuestionMark),
        just("--").map(|_| Token::DoubleMinus),
        just("<-").map(|_| Token::Arrow(ArrowType::WideLeft)),
        just("->").map(|_| Token::Arrow(ArrowType::WideRight)),
        just("<=").map(|_| Token::Arrow(ArrowType::WideDoubleLeft)),
        just("=>").map(|_| Token::Arrow(ArrowType::WideDoubleRight)),
        just(",").map(|_| Token::Comma)
    ));

    let typ = choice((
        just(lang(lang_id, "KW_TYPE_NUM")).map(|_| DataType::Number),
        just(lang(lang_id, "KW_TYPE_BOOL")).map(|_| DataType::Bool),
        just(lang(lang_id, "KW_TYPE_STR")).map(|_| DataType::String),
        just(lang(lang_id, "KW_TYPE_RES")).map(|_| DataType::Pointer),
        just(lang(lang_id, "KW_TYPE_ANY")).map(|_| DataType::Any)
    ))
        .then_ignore(filter(|c: &char| !c.is_alphanumeric()).rewind())
        .map(|t| Token::Type(t));

    let any_semicolon = any()
        .chain(
            filter(|c: &char| *c != ';')
                .repeated()
        ).then_ignore(just(';'));

    let any_semicolon_or_space = any()
        .chain(
            filter(|c: &char| *c != ';' && *c != ' ')
                .repeated()
        ).then_ignore(just(';').or(just(' ')));

    let uses = just(lang(lang_id, "KW_USE")).then_ignore(just(" "))
        .ignore_then(any_semicolon_or_space.collect::<String>())
        .then_ignore(just(' ').repeated())
        .then(
            just(lang(lang_id, "KW_USE_AS")).ignore_then(just('!').or_not()).then_ignore(just(' ').repeated())
                .then(any_semicolon.clone().collect::<String>()).or_not().map(|alias| alias.map(|(overide, alias)| (alias, overide.is_some())))
        )
        .map(|(path, alias)| Token::Use(path, alias));

    let intrinsic = just('#')
        .ignore_then(any_semicolon)
        .collect::<String>()
        .map(|s: String| Token::Intrinsic(s));

    let line_comment = just("//").then(take_until(text::newline())).ignored();
    let rich_comment = just("/*").then(take_until(just("*/"))).ignored();
    let comment = line_comment.or(rich_comment).padded();

    let identifier = any()
        .chain(
            filter(|c: &char| *c != ' ' && *c != '(' && *c != '{' && *c != '\n' && *c != '\r')
                .repeated()
        )
        .collect::<String>()
        .map(|s| Token::Identifier(s));

    let token = typ.or(intrinsic).or(uses).or(statics).or(bool).or(str).or(num).or(identifier);

    token
        .map_with_span(|tok, span| (tok, span))
        .padded_by(comment.repeated())
        .padded()
        .repeated()
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Arrow(a) => write!(f, "Arrow({:?})", a),
            Token::Number(n, a) => write!(f, "Number({}, {:?})", n, a),
            Token::Bool(b, a) => write!(f, "Bool({}, {:?})", b, a),
            Token::String(s, a) => write!(f, "String(\"{}\", {:?})", s, a),
            Token::DoubleMinus => write!(f, "DoubleMinus"),
            Token::BracketOpen => write!(f, "BracketOpen"),
            Token::BracketClose => write!(f, "BracketClose"),
            Token::ScopeOpen => write!(f, "ScopeOpen"),
            Token::ScopeClose => write!(f, "ScopeClose"),
            Token::Comma => write!(f, "Comma"),
            Token::Identifier(s) => write!(f, "Identifier(\"{}\")", s),
            Token::If => write!(f, "If"),
            Token::Else => write!(f, "Else"),
            Token::Loop => write!(f, "Loop"),
            Token::While => write!(f, "While"),
            Token::Continue => write!(f, "Continue"),
            Token::Break => write!(f, "Break"),
            Token::Return => write!(f, "Return"),
            Token::Underscore => write!(f, "Underscore"),
            Token::QuestionMark => write!(f, "QuestionMark"),
            Token::Type(dt) => write!(f, "Type({:?})", dt),
            Token::Intrinsic(s) => write!(f, "Intrinsic(\"{}\")", s),
            Token::Use(s, alias) => write!(f, "Use(\"{}\", {:?})", s, alias)
        }
    }
}
