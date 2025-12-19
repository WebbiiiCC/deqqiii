use crate::runtime::errors::stack_err;
use crate::runtime::intrinsics::{get_from_stack, inner_str, IntrinsicError};
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::runtime::vm::VMState;
use crate::util::types::{DataValue, StackAction, StackSide};

pub(crate) fn str_lower_case(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let s = inner_str(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    stack.push_right(DataValue::String(s.to_lowercase())).map_err(stack_err::<IntrinsicError>)
}

pub(crate) fn str_upper_case(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let s = inner_str(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    stack.push_right(DataValue::String(s.to_uppercase())).map_err(stack_err::<IntrinsicError>)
}

pub(crate) fn str_replace(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let s = inner_str(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let search = inner_str(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let replace = inner_str(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    stack.push_right(DataValue::String(s.replace(&search, replace.as_str()))).map_err(stack_err::<IntrinsicError>)
}