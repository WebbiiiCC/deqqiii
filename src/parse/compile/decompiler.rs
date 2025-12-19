use std::collections::HashMap;
use std::io::Read;

use crate::parse::includer::Method;

use crate::parse::parser::Instruction;
use crate::util::number::F64;
use crate::util::types::{DataType, DataValue, StackAction, StackSide};

pub type DecompilerError = String;
pub fn decompile_bytecode(buf: &mut impl Read) -> Result<HashMap<String, Method>, DecompilerError> {
    let mut map = HashMap::new();

    let length = read_usize(buf).map_err(|e| format!("Failed to read method count: {}", e))?;
    for _ in 0..length {
        let name = read_string(buf)?;

        let length = read_usize(buf)?;
        let mut body = Vec::with_capacity(length);
        for _ in 0..length {
            body.push(read_instruction(buf)?);
        }

        let length = read_usize(buf)?;
        let mut in_types = Vec::with_capacity(length);
        for _ in 0..length {
            in_types.push(read_data_type(buf)?);
        }

        let length = read_usize(buf)?;
        let mut out_types = Vec::with_capacity(length);
        for _ in 0..length {
            out_types.push(read_data_type(buf)?);
        }

        map.insert(name, Method {
            body,
            in_types,
            out_types
        });
    }

    Ok(map)
}

fn read_instruction(buf: &mut impl Read) -> Result<Instruction, DecompilerError> {
    let id = read_byte(buf)?;
    match id {
        1 => {
            let data = read_data(buf)?;
            let side = read_side(buf)?;
            match data {
                DataValue::Number(val) => Ok(Instruction::PushNumber(val, side)),
                DataValue::Bool(val) => Ok(Instruction::PushBool(val, side)),
                DataValue::String(val) => Ok(Instruction::PushString(val, side)),
                DataValue::Pointer(val) => Err(format!("Can't statically push pointer to stack: {}", val))
            }
        }
        2 => Ok(Instruction::ClearStack),
        3 => {
            let side = read_side(buf)?;
            Ok(Instruction::Drop(side))
        }
        4 => {
            let name = read_string(buf)?;
            Ok(Instruction::CallIntrisic(name))
        }
        5 => {
            let name = read_string(buf)?;
            Ok(Instruction::CallMethod(name))
        }
        6 => {
            let name = read_string(buf)?;
            let length = read_usize(buf)?;
            let mut params = Vec::with_capacity(length);
            for _ in 0..length {
                params.push(read_action(buf)?);
            }
            Ok(Instruction::CallMethodWithParams(name, params))
        }
        7 => {
            let name = read_string(buf)?;
            let length = read_usize(buf)?;
            let mut params = Vec::with_capacity(length);
            for _ in 0..length {
                params.push(read_action(buf)?);
            }
            let length = read_usize(buf)?;
            let mut returns = Vec::with_capacity(length);
            for _ in 0..length {
                returns.push(read_optional_side(buf)?);
            }
            Ok(Instruction::CallMethodWithReturn(name, params, returns))
        }
        8 => {
            let check = read_action(buf)?;
            let length = read_usize(buf)?;
            let mut exec = Vec::with_capacity(length);
            for _ in 0..length {
                exec.push(read_instruction(buf)?);
            }
            Ok(Instruction::If(check, exec))
        }
        9 => {
            let check = read_action(buf)?;
            let length = read_usize(buf)?;
            let mut exec_if = Vec::with_capacity(length);
            for _ in 0..length {
                exec_if.push(read_instruction(buf)?);
            }
            let length = read_usize(buf)?;
            let mut exec_else = Vec::with_capacity(length);
            for _ in 0..length {
                exec_else.push(read_instruction(buf)?);
            }
            Ok(Instruction::IfElse(check, exec_if, exec_else))
        }
        10 => {
            let length = read_usize(buf)?;
            let mut exec = Vec::with_capacity(length);
            for _ in 0..length {
                exec.push(read_instruction(buf)?);
            }
            Ok(Instruction::Loop(exec))
        }
        11 => {
            let length = read_usize(buf)?;
            let prepare = if length == 0 {
                None
            } else {
                let mut prepare = Vec::with_capacity(length);
                for _ in 0..length {
                    prepare.push(read_instruction(buf)?);
                }
                Some(prepare)
            };
            let check = read_action(buf)?;
            let length = read_usize(buf)?;
            let mut exec = Vec::with_capacity(length);
            for _ in 0..length {
                exec.push(read_instruction(buf)?);
            }
            Ok(Instruction::While(prepare, check, exec))
        }
        12 => Ok(Instruction::Continue),
        13 => Ok(Instruction::Break),
        14 => Ok(Instruction::Return),
        _ => Err(format!("Invalid Instruction Id: {}", id))
    }
}

fn read_action(buf: &mut impl Read) -> Result<StackAction, DecompilerError> {
    let id = read_byte(buf)?;
    match id {
        1 => {
            let side = read_side(buf)?;
            Ok(StackAction::Pop(side))
        }
        2 => {
            let side = read_side(buf)?;
            Ok(StackAction::Peek(side))
        }
        _ => Err(format!("Invalid StackAction Id: {}", id))
    }
}

fn read_side(buf: &mut impl Read) -> Result<StackSide, DecompilerError> {
    let id = read_byte(buf)?;
    match id {
        1 => Ok(StackSide::Left),
        2 => Ok(StackSide::Right),
        _ => Err(format!("Invalid StackSide Id: {}", id))
    }
}

fn read_optional_side(buf: &mut impl Read) -> Result<Option<StackSide>, DecompilerError> {
    let id = read_byte(buf)?;
    match id {
        0 => Ok(None),
        1 => Ok(Some(StackSide::Left)),
        2 => Ok(Some(StackSide::Right)),
        _ => Err(format!("Invalid (opt)StackSide Id: {}", id))
    }
}

fn read_data_type(buf: &mut impl Read) -> Result<DataType, DecompilerError> {
    let id = read_byte(buf)?;
    match id {
        1 => Ok(DataType::Number),
        2 => Ok(DataType::Bool),
        3 => Ok(DataType::String),
        4 => Ok(DataType::Pointer),
        5 => Ok(DataType::Any),
        _ => Err(format!("Invalid DataType Id: {}", id))
    }
}

fn read_data(buf: &mut impl Read) -> Result<DataValue, DecompilerError> {
    let id = read_byte(buf)?;
    match id {
        1 => {
            let mut buffer = [0u8; 8];
            buf.read_exact(&mut buffer).map_err(|e| format!("Failed to read F64: {}", e))?;
            Ok(DataValue::Number(F64::from(f64::from_be_bytes(buffer))))
        }
        2 => Ok(DataValue::Bool(true)),
        3 => Ok(DataValue::Bool(false)),
        4 => {
            let s = read_string(buf)?;
            Ok(DataValue::String(s))
        },
        5 => {
            let u = read_short(buf)?;
            Ok(DataValue::Pointer(u))
        }
        _ => Err(format!("Invalid DataValue Id: {}", id))
    }
}

fn read_string(buf: &mut impl Read) -> Result<String, DecompilerError> {
    let len = read_usize(buf).map_err(|e| format!("Failed to read length of string: {}", e))?;
    if len == 0 {
        return Ok(String::new());
    }
    let mut buffer = Vec::with_capacity(len);
    for _ in 0..len {
        buffer.push(read_byte(buf)?);
    }
    let s = String::from_utf8(buffer).map_err(|e| format!("Failed to read string: {}", e))?;
    Ok(s)
}

fn read_usize(buf: &mut impl Read) -> Result<usize, DecompilerError> {
    read_short(buf).map(|b| b as usize)
}

fn read_short(buf: &mut impl Read) -> Result<u16, DecompilerError> {
    let mut buffer = [0u8; 2];
    buf.read_exact(&mut buffer).map_err(|e| format!("Failed to read u16: {}", e))?;
    Ok(u16::from_be_bytes(buffer))
}

fn read_byte(buf: &mut impl Read) -> Result<u8, DecompilerError> {
    let mut buffer = [0u8; 1];
    buf.read_exact(&mut buffer).map_err(|e| format!("Failed to read byte: {}", e))?;
    Ok(buffer[0])
}