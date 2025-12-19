use std::io::{stderr, stdout, Write};

use crate::runtime::intrinsics::{get_from_stack, IntrinsicError};
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::runtime::vm::VMState;
use crate::util::types::{DataValue, StackAction, StackSide};

pub(crate) fn console_print(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    match get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))? {
        DataValue::Number(val) => print!("{}", val),
        DataValue::Bool(val) => print!("{}", val),
        DataValue::String(val) => print!("{}", val),
        DataValue::Pointer(val) => print!("{}", val)
    }
    Ok(())
}
pub(crate) fn console_eprint(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    match get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))? {
        DataValue::Number(val) => eprint!("{}", val),
        DataValue::Bool(val) => eprint!("{}", val),
        DataValue::String(val) => eprint!("{}", val),
        DataValue::Pointer(val) => eprint!("{}", val)
    }
    Ok(())
}

pub(crate) fn console_flush(_: &mut Stack, _: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    stdout().flush().map_err(|e| format!("Failed to flush stdout: {}", e))
}

pub(crate) fn console_eflush(_: &mut Stack, _: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    stderr().flush().map_err(|e| format!("Failed to flush stderr: {}", e))
}