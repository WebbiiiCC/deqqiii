use crate::runtime::errors::stack_err;
use crate::runtime::intrinsics::{get_from_stack, IntrinsicError};
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::runtime::vm::{VMError, VMState};
use crate::util::types::{DataValue, StackAction, StackSide};

pub(crate) fn equals_value(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let first_value = get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?;
    let second_value = get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?;

    let res = match first_value {
        DataValue::Number(first_value) => {
            if let DataValue::Number(second_value) = second_value {
                first_value == second_value
            } else {
                false
            }
        }
        DataValue::Bool(first_value) => {
            if let DataValue::Bool(second_value) = second_value {
                first_value == second_value
            } else {
                false
            }
        }
        DataValue::String(first_value) => {
            if let DataValue::String(second_value) = second_value {
                first_value == second_value
            } else {
                false
            }
        }
        DataValue::Pointer(first_value) => {
            if let DataValue::Pointer(second_value) = second_value {
                first_value == second_value
            } else {
                false
            }
        }
    };
    stack.push_right(DataValue::Bool(res)).map_err(stack_err::<VMError>)
}