use std::cell::LazyCell;
use std::collections::HashMap;

use crate::runtime::errors::{resource_err, stack_err, type_mismatch};
use crate::runtime::intrinsics::compare::*;
use crate::runtime::intrinsics::console::*;
use crate::runtime::intrinsics::logic::*;
use crate::runtime::intrinsics::math::*;
use crate::runtime::intrinsics::runtime::*;
use crate::runtime::intrinsics::strings::*;
use crate::runtime::intrinsics::types::*;
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::runtime::vm::{VMError, VMState};
use crate::util::number::F64;
use crate::util::types::{DataType, DataValue, StackAction};

mod console;
mod types;
mod strings;
mod runtime;
mod compare;
mod logic;
mod math;

pub type IntrinsicError = String;
type IntrinsicFn = Box<dyn Fn(&mut Stack, &mut Resources, &mut VMState) -> Result<(), IntrinsicError>>;

const INTRINSICS: LazyCell<HashMap<&str, IntrinsicFn>> = LazyCell::new(|| {
    let mut map = HashMap::new();

    //compare.rs
    map.insert("equals_value", Box::new(equals_value) as IntrinsicFn);

    //console.rs
    map.insert("console_print", Box::new(console_print) as IntrinsicFn);
    map.insert("console_eprint", Box::new(console_eprint) as IntrinsicFn);
    map.insert("console_flush", Box::new(console_flush) as IntrinsicFn);
    map.insert("console_eflush", Box::new(console_eflush) as IntrinsicFn);

    //logic.rs
    map.insert("negate_bool", Box::new(negate_bool) as IntrinsicFn);

    //math.rs
    map.insert("math_add", Box::new(math_add) as IntrinsicFn);
    map.insert("math_subtract", Box::new(math_subtract) as IntrinsicFn);
    map.insert("math_multiply", Box::new(math_multiply) as IntrinsicFn);
    map.insert("math_divide", Box::new(math_divide) as IntrinsicFn);
    map.insert("math_modulo", Box::new(math_modulo) as IntrinsicFn);

    //runtime.rs
    map.insert("runtime_exit", Box::new(runtime_exit) as IntrinsicFn);

    //strings.rs
    map.insert("str_lower_case", Box::new(str_lower_case) as IntrinsicFn);
    map.insert("str_upper_case", Box::new(str_upper_case) as IntrinsicFn);
    map.insert("str_replace", Box::new(str_replace) as IntrinsicFn);

    //types.rs
    map.insert("data_type_name", Box::new(data_type_name) as IntrinsicFn);
    map.insert("equals_type", Box::new(equals_type) as IntrinsicFn);

    map
});

pub(in crate::runtime) fn call_intrinsic(name: &String, stack: &mut Stack, resources: &mut Resources, state: &mut VMState) -> Result<(), IntrinsicError> {
    if let Some(func) = INTRINSICS.get(name.as_str()) {
        func(stack, resources, state)
    } else {
        Err(format!("Call to invalid intrinsic: {}", name))
    }
}

pub(crate) fn get_from_stack(stack: &mut Stack, resources: &mut Resources, action: StackAction) -> Result<DataValue, IntrinsicError> {
    let value = match action {
        StackAction::Pop(side) => resources.check_pop(stack.pop(side).map_err(stack_err::<VMError>)?).map_err(resource_err::<VMError>)?,
        StackAction::Peek(side) => stack.peek(side).map_err(stack_err::<VMError>)?.clone()
    };
    Ok(value)
}

pub(crate) fn inner_num(data: DataValue) -> Result<F64, IntrinsicError> {
    if let DataValue::Number(val) = data {
        Ok(val)
    } else {
        Err(type_mismatch(DataType::Number, data.get_compatible_type(), "Failed to unwrap data".to_string()))
    }
}

pub(crate) fn inner_bool(data: DataValue) -> Result<bool, IntrinsicError> {
    if let DataValue::Bool(val) = data {
        Ok(val)
    } else {
        Err(type_mismatch(DataType::Bool, data.get_compatible_type(), "Failed to unwrap data".to_string()))
    }
}

pub(crate) fn inner_str(data: DataValue) -> Result<String, IntrinsicError> {
    if let DataValue::String(val) = data {
        Ok(val)
    } else {
        Err(type_mismatch(DataType::String, data.get_compatible_type(), "Failed to unwrap data".to_string()))
    }
}

pub(crate) fn inner_res(data: DataValue) -> Result<u16, IntrinsicError> {
    if let DataValue::Pointer(val) = data {
        Ok(val)
    } else {
        Err(type_mismatch(DataType::Pointer, data.get_compatible_type(), "Failed to unwrap data".to_string()))
    }
}