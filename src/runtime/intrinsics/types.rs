use crate::runtime::errors::stack_err;
use crate::runtime::intrinsics::{get_from_stack, IntrinsicError};
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::runtime::vm::{VMError, VMState};
use crate::util::types::{DataValue, StackAction, StackSide};

pub(crate) fn data_type_name(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let value = get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?;
    let name = value.get_compatible_type().to_string();
    stack.push_right(DataValue::String(name)).map_err(stack_err::<IntrinsicError>)
}

pub(crate) fn equals_type(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let first_value = get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?;
    let second_value = get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?;

    let res = match first_value {
        DataValue::Number(_) => {
            if let DataValue::Number(_) = second_value {
                true
            } else {
                false
            }
        }
        DataValue::Bool(_) => {
            if let DataValue::Bool(_) = second_value {
                true
            } else {
                false
            }
        }
        DataValue::String(_) => {
            if let DataValue::String(_) = second_value {
                true
            } else {
                false
            }
        }
        DataValue::Pointer(_) => {
            if let DataValue::Pointer(_) = second_value {
                true
            } else {
                false
            }
        }
    };
    stack.push_right(DataValue::Bool(res)).map_err(stack_err::<VMError>)
}