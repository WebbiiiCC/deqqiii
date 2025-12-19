use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

use chumsky::Parser;

use crate::{print_error, select_language};
use crate::parse::lex::{lex, Token};
use crate::parse::parser::{Instruction, parse, Part};
use crate::util::types::DataType;

pub type IncludeError = String;

#[derive(Debug)]
pub struct Method {
    pub(crate) body: Vec<Instruction>,
    pub(crate) in_types: Vec<DataType>,
    pub(crate) out_types: Vec<DataType>
}

fn resolve_uses(map: &mut HashMap<String, Method>, uses: Vec<(String, Option<(String, bool)>)>, resolved_uses: &mut Vec<String>) -> Result<(), IncludeError> {
    for (path, alias) in uses {
        if !resolved_uses.contains(&path) {
            resolved_uses.push(path.clone());

            let rename_to = 'remap: {
                if let Some((alias, overide)) = &alias {
                    if *overide {
                        break 'remap alias;
                    }
                }

                let used_as = if let Some((alias, _)) = alias {
                    alias
                } else {
                    let split = path.split("::").collect::<Vec<&str>>();
                    split.get(split.len() - 1).unwrap().to_string()
                };

                remap_method_calls(map, used_as, &path);

                &path
            };

            let parts = load_library(path.clone())?;
            let mut uses = Vec::new();
            for part in parts {
                println!("inject {:?}", part);
                match part {
                    Part::Method { name: method_name, body, in_types, out_types } => {
                        let body = body.into_iter().map(|instr| {
                            match instr {
                                Instruction::CallMethod(method_name) => {
                                    Instruction::CallMethod(if method_name.contains("::") {
                                        method_name
                                    } else {
                                        build_method_name(rename_to, method_name)
                                    })
                                },
                                Instruction::CallMethodWithParams(method_name, params) => {
                                    Instruction::CallMethodWithParams(if method_name.contains("::") {
                                        method_name
                                    } else {
                                        build_method_name(rename_to, method_name)
                                    }, params)
                                },
                                Instruction::CallMethodWithReturn(method_name, params, returns) => {
                                    Instruction::CallMethodWithReturn(if method_name.contains("::") {
                                        method_name
                                    } else {
                                        build_method_name(rename_to, method_name)
                                    }, params, returns)
                                },
                                instr => instr
                            }
                        }).collect();

                        map.insert(build_method_name(rename_to, method_name), Method {
                            body,
                            in_types,
                            out_types
                        });
                    }
                    Part::Use { path, alias } => uses.push((path, alias))
                }
            }

            if !uses.is_empty() {
                resolve_uses(map, uses, resolved_uses)?;
            }
        }
    }

    Ok(())
}

fn remap_method_calls(map: &mut HashMap<String, Method>, mut src: String, remap: &String) {
    src.push_str("::");

    let run_remap = |s: &mut String| {
        if s.starts_with(&src) {
            s.replace_range(0..src.len()-2, remap.as_str());
        }
    };

    for (_, method) in map {
        for instr in method.body.iter_mut() {
            match instr {
                Instruction::CallMethod(name) => run_remap(name),
                Instruction::CallMethodWithParams(name, _) => run_remap(name),
                Instruction::CallMethodWithReturn(name, _, _) => run_remap(name),
                _ => {}
            }
        }
    }
}

fn build_method_name(base: &String, name: String) -> String {
    let mut base = base.clone();
    base.push_str("::");
    base.push_str(name.as_str());
    base
}

pub fn include_libraries(parts: Vec<Part>) -> Result<HashMap<String, Method>, IncludeError> {
    let mut map = HashMap::new();
    let mut uses = Vec::new();
    for part in parts {
        match part {
            Part::Method { name, body, in_types, out_types } => {
                map.insert(name, Method {
                    body,
                    in_types,
                    out_types
                });
            }
            Part::Use { path, alias } => uses.push((path, alias))
        }
    }
    if !uses.is_empty() {
        resolve_uses(&mut map, uses, &mut Vec::new())?;
    }

    Ok(map)
}

fn load_library(path: String) -> Result<Vec<Part>, IncludeError> {
    let mut file = if path.starts_with("lib::") {
        get_user_library(path.clone())
    } else {
        get_std(path.clone())
    }?;

    let read_file = |file: &mut File| {
        let mut contents = String::new();
        file.read_to_string(&mut contents).expect(format!("Failed to read contents of file: {:?}", file).as_str());
        contents
    };

    let content = read_file(&mut file);
    let (content, lang) = select_language(content);
    match lex(lang.unwrap_or("EN".to_string()).as_str()).parse(content) {
        Ok(lex) => {
            //println!("load_library {} = {:?}", &path, lex.iter().map(|(token, _)| token).collect::<Vec<&Token>>());
            match parse().parse(lex.into_iter().map(|(token, _)| token).collect::<Vec<Token>>()) {
                Ok(parse) => Ok(parse.into_iter().map(|(part, _)| part).collect::<Vec<Part>>()),
                Err(err) => {
                    print_error(&path, err);
                    Err(())
                }
            }
        },
        Err(err) => {
            print_error(&path, err);
            Err(())
        }
    }.map_err(|_| format!("Failed to read library {}", path))
}

fn get_user_library(path: String) -> Result<File, IncludeError> {
    let path_name = path.strip_prefix("lib::").ok_or(format!("Failed to load library \"{}\": Failed to strip lib::", path) as IncludeError)?;
    let path = path_name.replace("::", "/");
    if let Ok(file) = try_file(path.clone(), ".dq") {
        Ok(file)
    } else {
        Err("No matching .dq file found!")
    }.map_err(|err| format!("Failed to load library \"{}\": {}", path_name, err))
}

fn get_std(path: String) -> Result<File, IncludeError> {
    try_file(path.clone(), ".dq").map_err(|err| format!("Failed to load std \"{}\": {}", path, err))
}

fn try_file(path: String, suffix: &str) -> Result<File, IncludeError> {
    let mut path = path.replace("::", "/");
    path.push_str(suffix);
    File::open(&path).map_err(|e| format!("Failed to open file {}: {}", path, e))
}