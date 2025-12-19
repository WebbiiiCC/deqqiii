use crate::runtime::errors::stack_err;
use crate::runtime::intrinsics::{get_from_stack, inner_num, IntrinsicError};
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::runtime::vm::VMState;
use crate::util::number::F64;
use crate::util::types::{DataValue, StackAction, StackSide};

pub(crate) fn math_add(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let first_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let second_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let value = first_value.0 + second_value.0;
    stack.push_right(DataValue::Number(F64::from(value))).map_err(stack_err::<IntrinsicError>)
}

pub(crate) fn math_subtract(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let first_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Left))?)?;
    let second_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let value = first_value.0 - second_value.0;
    stack.push_right(DataValue::Number(F64::from(value))).map_err(stack_err::<IntrinsicError>)
}

pub(crate) fn math_multiply(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let first_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let second_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let value = first_value.0 * second_value.0;
    stack.push_right(DataValue::Number(F64::from(value))).map_err(stack_err::<IntrinsicError>)
}

pub(crate) fn math_divide(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let first_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Left))?)?;
    let second_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let value = first_value.0 / second_value.0;
    stack.push_right(DataValue::Number(F64::from(value))).map_err(stack_err::<IntrinsicError>)
}

pub(crate) fn math_modulo(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let first_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Left))?)?;
    let second_value = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    let value = first_value.0 % second_value.0;
    stack.push_right(DataValue::Number(F64::from(value))).map_err(stack_err::<IntrinsicError>)
}