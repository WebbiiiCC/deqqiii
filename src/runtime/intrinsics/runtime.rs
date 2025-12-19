use crate::runtime::intrinsics::{get_from_stack, inner_num, IntrinsicError};
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::runtime::vm::VMState;
use crate::util::types::{StackAction, StackSide};

pub(crate) fn runtime_exit(stack: &mut Stack, resources: &mut Resources, state: &mut VMState) -> Result<(), IntrinsicError> {
    let exit_code = inner_num(get_from_stack(stack, resources, StackAction::Pop(StackSide::Right))?)?;
    state.exit_code = Some(exit_code.0 as i32);
    Ok(())
}