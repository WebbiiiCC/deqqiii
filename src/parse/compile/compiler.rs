use std::collections::HashMap;
use std::io::Write;

use crate::parse::includer::Method;
use crate::parse::parser::Instruction;
use crate::util::types::{DataType, DataValue, StackAction, StackSide};

pub type CompilerError = String;

pub fn compile_bytecode(methods: HashMap<String, Method>, buf: &mut impl Write) -> Result<(), CompilerError> {
    write_usize(buf, methods.len()).map_err(|e| format!("Failed to write method count: {}", e))?;
    for (name, Method { body, in_types, out_types }) in methods {
        write_string(buf, name)?;

        write_usize(buf, body.len())?;
        for instr in body {
            write_instruction(buf, instr)?;
        }

        write_usize(buf, in_types.len())?;
        for typ in in_types {
            write_data_type(buf, typ)?;
        }

        write_usize(buf, out_types.len())?;
        for typ in out_types {
            write_data_type(buf, typ)?;
        }
    }

    Ok(())
}

fn write_instruction(buf: &mut impl Write, instr: Instruction) -> Result<(), CompilerError> {
    match instr {
        Instruction::PushNumber(val, side) => {
            write_byte(buf, 1)?;
            write_data(buf, DataValue::Number(val))?;
            write_side(buf, side)
        }
        Instruction::PushBool(val, side) => {
            write_byte(buf, 1)?;
            write_data(buf, DataValue::Bool(val))?;
            write_side(buf, side)
        }
        Instruction::PushString(val, side) => {
            write_byte(buf, 1)?;
            write_data(buf, DataValue::String(val))?;
            write_side(buf, side)
        }
        Instruction::ClearStack => {
            write_byte(buf, 2)
        }
        Instruction::Drop(side) => {
            write_byte(buf, 3)?;
            write_side(buf, side)
        }
        Instruction::CallIntrisic(name) => {
            write_byte(buf, 4)?;
            write_string(buf, name)
        }
        Instruction::CallMethod(name) => {
            write_byte(buf, 5)?;
            write_string(buf, name)
        }
        Instruction::CallMethodWithParams(name, params) => {
            write_byte(buf, 6)?;
            write_string(buf, name)?;
            write_usize(buf, params.len())?;
            for action in params {
                write_action(buf, action)?;
            }
            Ok(())
        }
        Instruction::CallMethodWithReturn(name, params, returns) => {
            write_byte(buf, 7)?;
            write_string(buf, name)?;
            write_usize(buf, params.len())?;
            for action in params {
                write_action(buf, action)?;
            }
            write_usize(buf, returns.len())?;
            for def in returns {
                if let Some(def) = def {
                    write_side(buf, def)?;
                } else {
                    write_byte(buf, 0)?;
                }
            }
            Ok(())
        }
        Instruction::If(check, exec) => {
            write_byte(buf, 8)?;
            write_action(buf, check)?;
            write_usize(buf, exec.len())?;
            for instr in exec {
                write_instruction(buf, instr)?;
            }
            Ok(())
        }
        Instruction::IfElse(check, exec_if, exec_else) => {
            write_byte(buf, 9)?;
            write_action(buf, check)?;
            write_usize(buf, exec_if.len())?;
            for instr in exec_if {
                write_instruction(buf, instr)?;
            }
            write_usize(buf, exec_else.len())?;
            for instr in exec_else {
                write_instruction(buf, instr)?;
            }
            Ok(())
        }
        Instruction::Loop(exec) => {
            write_byte(buf, 10)?;
            write_usize(buf, exec.len())?;
            for instr in exec {
                write_instruction(buf, instr)?;
            }
            Ok(())
        }
        Instruction::While(prepare, check, exec) => {
            write_byte(buf, 11)?;
            if let Some(prepare) = prepare {
                write_usize(buf, prepare.len())?;
                for instr in prepare {
                    write_instruction(buf, instr)?;
                }
            } else {
                write_short(buf, 0)?;
            }
            write_action(buf, check)?;
            write_usize(buf, exec.len())?;
            for instr in exec {
                write_instruction(buf, instr)?;
            }
            Ok(())
        }
        Instruction::Continue => {
            write_byte(buf, 12)
        }
        Instruction::Break => {
            write_byte(buf, 13)
        }
        Instruction::Return => {
            write_byte(buf, 14)
        }
    }
}

fn write_action(buf: &mut impl Write, action: StackAction) -> Result<(), CompilerError> {
    match action {
        StackAction::Pop(side) => {
            write_byte(buf, 1)?;
            write_side(buf, side)
        }
        StackAction::Peek(side) => {
            write_byte(buf, 2)?;
            write_side(buf, side)
        }
    }
}

fn write_side(buf: &mut impl Write, side: StackSide) -> Result<(), CompilerError> {
    match side {
        StackSide::Left => write_byte(buf, 1),
        StackSide::Right => write_byte(buf, 2)
    }
}

fn write_data_type(buf: &mut impl Write, typ: DataType) -> Result<(), CompilerError> {
    let id = match typ {
        DataType::Number => 1,
        DataType::Bool => 2,
        DataType::String => 3,
        DataType::Pointer => 4,
        DataType::Any => 5,
    };
    write_byte(buf, id)
}

fn write_data(buf: &mut impl Write, data: DataValue) -> Result<(), CompilerError> {
    match data {
        DataValue::Number(val) => {
            write_byte(buf, 1)?;
            buf.write(&val.0.to_be_bytes()).map_err(|e| format!("Failed to write F64 {}: {}", val, e))?;
            Ok(())
        }
        DataValue::Bool(val) => {
            if val {
                write_byte(buf, 2)
            } else {
                write_byte(buf, 3)
            }
        }
        DataValue::String(val) => {
            write_byte(buf, 4)?;
            write_string(buf, val)
        }
        DataValue::Pointer(val) => {
            write_byte(buf, 5)?;
            write_short(buf, val)
        }
    }
}

fn write_string(buf: &mut impl Write, s: String) -> Result<(), CompilerError> {
    let bytes = s.as_bytes();
    write_usize(buf, bytes.len()).map_err(|e| format!("Failed to write length of string {}: {}", s, e))?;
    buf.write(bytes).map_err(|e| format!("Failed to write string {}: {}", s, e))?;
    Ok(())
}

fn write_usize(buf: &mut impl Write, b: usize) -> Result<(), CompilerError> {
    write_short(buf, b as u16)
}

fn write_short(buf: &mut impl Write, b: u16) -> Result<(), CompilerError> {
    buf.write(&b.to_be_bytes()).map_err(|e| format!("Failed to write u16 {}: {}", b, e))?;
    Ok(())
}

fn write_byte(buf: &mut impl Write, b: u8) -> Result<(), CompilerError> {
    buf.write(&[b]).map_err(|e| format!("Failed to write byte {}: {}", b, e))?;
    Ok(())
}