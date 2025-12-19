use crate::runtime::errors::stack_err;
use crate::runtime::intrinsics::{get_from_stack, inner_bool, IntrinsicError};
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::runtime::vm::VMState;
use crate::util::types::{DataValue, StackAction, StackSide};

pub(crate) fn negate_bool(stack: &mut Stack, resources: &mut Resources, _: &mut VMState) -> Result<(), IntrinsicError> {
    let value = inner_bool(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    stack.push_right(DataValue::Bool(!value)).map_err(stack_err::<IntrinsicError>)
}