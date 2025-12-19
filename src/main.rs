use std::fmt::Display;
use std::fs::File;
use std::hash::Hash;
use std::io::{Read, Write};

use ariadne::{Color, Fmt, Label, Report, ReportKind, Source};
use chumsky::error::Simple;
use clap::{Parser, Subcommand};

use crate::parse::compile::{COMPILE_MAGIC, COMPILE_MAGIC_LENGTH};
use crate::parse::compile::compiler::compile_bytecode;
use crate::parse::compile::decompiler::decompile_bytecode;
use crate::parse::includer::include_libraries;
use crate::parse::lex::{lex, Token};
use crate::parse::parser::{parse, Part};
use crate::parse::stripper::strip_unused;
use crate::runtime::vm::start_vm;

pub mod parse;
pub mod util;
pub mod runtime;
pub mod lang;

fn main() {
    use chumsky::Parser;

    let to_file = |file_name: &String| {
        File::open(file_name).expect(format!("Failed to open file: {}", file_name).as_str())
    };

    let args: Args = Args::parse();
    match args.command {
        Commands::Lex { file } => {
            if let FileType::RawDQ { content } = check_file_type_expect(to_file(&file)) {
                let (content, lang) = select_language(content);
                match lex(lang.unwrap_or("EN".to_string()).as_str()).parse(content) {
                    Ok(lex) => {
                        for (token, span) in lex {
                            println!("{:?}: {}", span, token);
                        }
                    }
                    Err(err) => print_error(&file, err)
                }
            } else {
                panic!("Can't lex a compiled file!");
            }
        },
        Commands::Parse { file } => {
            if let FileType::RawDQ { content } = check_file_type_expect(to_file(&file)) {
                let (content, lang) = select_language(content);
                match lex(lang.unwrap_or("EN".to_string()).as_str()).parse(content) {
                    Ok(lex) => {
                        match parse().parse(lex.into_iter().map(|(token, _)| token).collect::<Vec<Token>>()) {
                            Ok(parse) => {
                                for (part, span) in parse {
                                    match part {
                                        Part::Method { name, body, in_types, out_types } => {
                                            println!("{:?}:", span);
                                            println!("{}({:?})({:?}) {{", name, in_types, out_types);
                                            for instr in body {
                                                println!("\t{:?}", instr);
                                            }
                                            println!("}}");
                                        }
                                        Part::Use { path, alias } => {
                                            println!("{:?}: Use({}, {:?})", span, path, alias);
                                        }
                                    }
                                }
                            }
                            Err(err) => print_error(&file, err)
                        }
                    }
                    Err(err) => print_error(&file, err)
                }
            } else {
                panic!("Can't lex a compiled file!");
            }
        },
        Commands::VM { file } => {
            let methods = match check_file_type_expect(to_file(&file)) {
                FileType::Compiled { mut file } => decompile_bytecode(&mut file).map_err(|e| format!("Failed to decompile: {}", e)),
                FileType::RawDQ { content } => {
                    let (content, lang) = select_language(content);
                    match lex(lang.unwrap_or("EN".to_string()).as_str()).parse(content) {
                        Ok(lex) => {
                            match parse().parse(lex.into_iter().map(|(token, _)| token).collect::<Vec<Token>>()) {
                                Ok(parse) => {
                                    let methods = include_libraries(parse.into_iter().map(|(part, _)| part).collect::<Vec<Part>>()).map_err(|e| Some(e));

                                    methods.map(|mut map| {
                                        strip_unused(&mut map);
                                        //Don't strip method names in non-compiled files because debugging is important!
                                        map
                                    })
                                }
                                Err(err) => {
                                    print_error(&file, err);
                                    Err(None)
                                }
                            }
                        }
                        Err(err) => {
                            print_error(&file, err);
                            Err(None)
                        }
                    }.map_err(|e| if let Some(e) = e {
                        format!("Failed to include libraries: {}", e)
                    } else {
                        "Failed to lex/parse file!".to_string()
                    })
                }
            }.expect("Failed to load file!");
            match start_vm(methods, &"main".to_string()) {
                Ok(state) => {
                    if let Some(exit_code) = state.exit_code {
                        println!("VM terminated with exit code {}", exit_code)
                    } else {
                        println!("VM terminated with no exit code")
                    }
                },
                Err(err) => eprintln!("VM terminated with error: {}", err)
            }
        },
        Commands::Compile { file } => {
            todo!("{}", file)
        },
        Commands::CompileBytecode { file } => {
            if let FileType::RawDQ { content } = check_file_type_expect(to_file(&file)) {
                let (content, lang) = select_language(content);
                match lex(lang.unwrap_or("EN".to_string()).as_str()).parse(content) {
                    Ok(lex) => {
                        match parse().parse(lex.into_iter().map(|(token, _)| token).collect::<Vec<Token>>()) {
                            Ok(parse) => {
                                match include_libraries(parse.into_iter().map(|(part, _)| part).collect::<Vec<Part>>()) {
                                    Ok(mut methods) => {
                                        strip_unused(&mut methods);
                                        let mut file_name = file.clone();
                                        if file_name.ends_with(".dq") {
                                            let len = file_name.len();
                                            file_name.remove(len-1);
                                            file_name.remove(len-2);
                                            file_name.remove(len-3);
                                        }
                                        file_name.push_str(".dqc");
                                        if let Ok(mut file) = File::create(file_name) {
                                            if let Err(err) = file.write_all(&COMPILE_MAGIC) {
                                                eprintln!("Failed to write header: {}", err);
                                            } else if let Err(err) = compile_bytecode(methods, &mut file) {
                                                eprintln!("Compiler failed: {}", err);
                                            }
                                        } else {
                                            eprintln!("Failed to create compiled file!")
                                        }
                                    }
                                    Err(err) => eprintln!("Failed to include libraries: {}", err)
                                }
                            },
                            Err(err) => {
                                print_error(&file, err);
                            }
                        }
                    },
                    Err(err) => {
                        print_error(&file, err);
                    }
                }
            } else {
                eprintln!("Can't compile a compiled file!");
            }
        }
    }
}

fn print_error<T>(src: &String, err: Vec<Simple<T>>)
    where
        T: Hash + Display + Eq {
    err.into_iter().for_each(|e| {
        let msg = format!(
            "{}{}, expected {}",
            if e.found().is_some() {
                "Unexpected token"
            } else {
                "Unexpected end of input"
            },
            if let Some(label) = e.label() {
                format!(" while parsing {}", label)
            } else {
                String::new()
            },
            if e.expected().len() == 0 {
                "something else".to_string()
            } else {
                e.expected()
                    .map(|expected| match expected {
                        Some(expected) => expected.to_string(),
                        None => "end of input".to_string(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            },
        );

        let report = Report::build(ReportKind::Error, (), e.span().start)
            .with_code(3)
            .with_message(msg)
            .with_label(
                Label::new(e.span())
                    .with_message(format!(
                        "Unexpected {}",
                        e.found()
                            .map(|c| format!("token {}", c.fg(Color::Red)))
                            .unwrap_or_else(|| "end of input".to_string())
                    ))
                    .with_color(Color::Red),
            );

        let report = match e.reason() {
            chumsky::error::SimpleReason::Unclosed { span, delimiter } => report.with_label(
                Label::new(span.clone())
                    .with_message(format!(
                        "Unclosed delimiter {}",
                        delimiter.fg(Color::Yellow)
                    ))
                    .with_color(Color::Yellow),
            ),
            chumsky::error::SimpleReason::Unexpected => report,
            chumsky::error::SimpleReason::Custom(msg) => report.with_label(
                Label::new(e.span())
                    .with_message(format!("{}", msg.fg(Color::Yellow)))
                    .with_color(Color::Yellow),
            ),
        };

        report.finish().eprint(Source::from(src)).unwrap();
    });
}

pub fn select_language(mut s: String) -> (String, Option<String>) {
    if s.starts_with("#LANG ") {
        for i in 0..=5 {
            s.remove(5-i);
        }
        let id = vec![s.remove(0), s.remove(0)];
        let id = id.iter().collect::<String>();

        (s, Some(id))
    } else {
        (s, None)
    }
}

fn check_file_type_expect(file: File) -> FileType {
    check_file_type(file).expect("Failed to check file type!")
}

fn check_file_type(mut file: File) -> Result<FileType, String> {
    let mut buf = [0u8; COMPILE_MAGIC_LENGTH];
    file.read_exact(&mut buf).map_err(|e| format!("Failed to read file header: {}", e))?;
    if buf == COMPILE_MAGIC {
        Ok(FileType::Compiled { file })
    } else {
        let mut content = String::with_capacity(6);
        content.push_str(String::from_utf8(buf.to_vec()).map_err(|e| format!("Failed to reencode String: {}", e))?.as_str());
        file.read_to_string(&mut content).map_err(|e| format!("Failed to read file to buffer: {}", e))?;
        Ok(FileType::RawDQ { content })
    }
}

enum FileType {
    Compiled { file: File },
    RawDQ { content: String }
}

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the lexer and exit
    Lex {
        /// The file to lex
        file: String
    },
    /// Lex and parse
    Parse {
        /// The file to parse
        file: String
    },
    /// Run a program in the VM
    VM {
        /// The file to execute
        file: String
    },
    /// Compile to native executable
    Compile {
        /// The file to compile
        file: String
    },
    /// Compile to VM Bytecode
    CompileBytecode {
        /// The file to compile
        file: String
    }
}