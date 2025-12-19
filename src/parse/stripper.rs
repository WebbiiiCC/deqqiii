use std::collections::HashMap;

use crate::parse::includer::Method;
use crate::parse::parser::Instruction;

pub fn strip_unused(methods: &mut HashMap<String, Method>) {
    let mut names = methods.iter().map(|(name, _)| name.clone()).collect::<Vec<String>>();
    remove_element(&mut names, &"main".to_string());
    for (_, Method { body, .. }) in methods.iter() {
        for instr in body {
            if let Some(name) = match instr {
                Instruction::CallMethod(name) => Some(name),
                Instruction::CallMethodWithParams(name, _) => Some(name),
                Instruction::CallMethodWithReturn(name, _, _) => Some(name),
                _ => None
            } {
                remove_element(&mut names, name);
            }
        }
    }

    if !names.is_empty() {
        for name in names {
            methods.remove(&name);
        }

        strip_unused(methods);
    }
}

fn remove_element(vec: &mut Vec<String>, element: &String) {
    if let Some(index) = vec.iter().position(|n| n == element) {
        vec.remove(index);
    }
}