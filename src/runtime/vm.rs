use std::collections::HashMap;

use crate::parse::includer::Method;

use crate::parse::parser::Instruction;
use crate::runtime::errors::{illegal_instruction, intrinsic_err, method_call_failed, resource_err, stack_err, type_mismatch};
use crate::runtime::intrinsics::call_intrinsic;
use crate::runtime::resource::Resources;
use crate::runtime::stack::Stack;
use crate::util::types::{DataType, DataValue, StackAction, StackSide};

enum InstructionAbort {
    Continue,
    Break,
    Return
}

pub struct VMState {
    pub exit_code: Option<i32>
}

impl Default for VMState {
    fn default() -> Self {
        Self {
            exit_code: None
        }
    }
}

pub type VMError = String;
type VMData<'a> = (&'a HashMap<String, Method>, &'a mut Stack, &'a mut Resources, &'a mut VMState);

pub fn start_vm(methods: HashMap<String, Method>, entry_point: &String) -> Result<VMState, VMError> {
    println!("{:?}", methods);
    let mut stack = Stack::default();
    let mut resources = Resources::default();
    let mut state = VMState::default();
    exec_method((&methods, &mut stack, &mut resources, &mut state), entry_point, None, None)?;
    Ok(state)
}

fn exec_method((methods, stack, resources, state): VMData, name: &String, params: Option<&Vec<StackAction>>, returns: Option<&Vec<Option<StackSide>>>) -> Result<(), VMError> {
    if let Some(method) = methods.get(name) {
        //Prepare method stack
        if let Some(params) = params {
            if params.len() != method.in_types.len() {
                return Err(method_call_failed(name, "PREPARE", format!("{} parameters are specified, but {} are provided", method.in_types.len(), params.len())));
            }

            //Pull parameters from stack
            let mut param_values = Vec::with_capacity(params.len());
            for param in params {
                let value = get_from_stack(stack, resources, *param).map_err(|e| method_call_failed(name, "PREPARE", e))?;
                param_values.push(value);
            }

            //Create new stack
            stack.incr();

            //Type check against method requirements
            for i in 0..param_values.len() {
                let type_req = *method.in_types.get(i).unwrap();
                let type_pro = param_values.get(i).unwrap();
                if !type_pro.applicable_for(type_req) {
                    return Err(method_call_failed(name, "PREPARE", type_mismatch(type_req, type_pro.get_compatible_type(), format!("Invalid parameter type at index {}", i))));
                }
            }

            //Push values to new stack
            for data in param_values {
                stack.push_right(resources.check_push(data).map_err(resource_err::<VMError>)?).map_err(stack_err::<VMError>)?;
            }
        } else if method.in_types.is_empty() {
            stack.incr();
        } else {
            return Err(method_call_failed(name, "PREPARE", format!("{} parameters are specified, but {} are provided", method.in_types.len(), 0)));
        }

        //Execute method instructions
        for instr in method.body.iter() {
            if let Some(abort) = exec_instruction((methods, stack, resources, state), instr)? {
                match abort {
                    InstructionAbort::Return => break,
                    abort => return Err(method_call_failed(name, "EXEC", illegal_instruction(format!("Can't {} from method", match abort {
                        InstructionAbort::Continue => "continue",
                        InstructionAbort::Break => "break",
                        _ => unreachable!()
                    }))))
                }
            }
        }

        //Handle method returns
        let mut ret_stack = stack.decr().unwrap();

        //Type check against specified return types except if method returns nothing
        if method.out_types.len() == 0 {
            //Decrement reference counts
            for data in ret_stack {
                resources.check_pop(data).map_err(resource_err::<VMError>)?;
            }
        } else {
            if ret_stack.len() != method.out_types.len() {
                return Err(method_call_failed(name, "RETURN", format!("{} return values are specified, but stack contains {}", method.out_types.len(), ret_stack.len())));
            }
            for i in 0..ret_stack.len() {
                let type_spec = *method.out_types.get(i).unwrap();
                let type_pro = ret_stack.get(i).unwrap();
                if !type_pro.applicable_for(type_spec) {
                    return Err(method_call_failed(name, "RETURN", type_mismatch(type_spec, type_pro.get_compatible_type(), format!("Invalid return type at index {}", i))));
                }
            }

            //Copy return types to parent stack as needed
            if let Some(returns) = returns {
                for ret in returns {
                    let data = resources.check_pop(ret_stack.pop_front().unwrap()).map_err(resource_err::<VMError>)?;
                    if let Some(side) = ret {
                        stack.push(resources.check_push(data).map_err(resource_err::<VMError>)?, *side).map_err(stack_err::<VMError>)?;
                    }
                }
            }
        }
        resources.drop_unused();

        Ok(())
    } else {
        Err(method_call_failed(name, "PREPARE", "Method not found".to_string()))
    }
}

fn exec_instruction((methods, stack, resources, state): VMData, instr: &Instruction) -> Result<Option<InstructionAbort>, VMError> {
    match instr {
        Instruction::PushNumber(val, side) => stack.push(DataValue::Number(*val), *side).map_err(stack_err::<VMError>)?,
        Instruction::PushBool(val, side) => stack.push(DataValue::Bool(*val), *side).map_err(stack_err::<VMError>)?,
        Instruction::PushString(val, side) => stack.push(DataValue::String(val.clone()), *side).map_err(stack_err::<VMError>)?,
        Instruction::ClearStack => {
            let old_stack = stack.decr().unwrap();

            for data in old_stack {
                resources.check_pop(data).map_err(resource_err::<VMError>)?;
            }
            resources.drop_unused();

            stack.incr();
        },
        Instruction::Drop(side) => {
            resources.check_pop(stack.pop(*side).map_err(stack_err::<VMError>)?).map_err(resource_err::<VMError>)?;
            resources.drop_unused();
        },
        Instruction::CallIntrisic(name) => call_intrinsic(name, stack, resources, state).map_err(intrinsic_err::<VMError>)?,
        Instruction::CallMethod(name) => exec_method((methods, stack, resources, state), name, None, None)?,
        Instruction::CallMethodWithParams(name, params) => exec_method((methods, stack, resources, state), name, Some(params), None)?,
        Instruction::CallMethodWithReturn(name, params, returns) => exec_method((methods, stack, resources, state), name, Some(params), Some(returns))?,
        Instruction::If(check, exec) => {
            let value = get_from_stack(stack, resources, *check)?;
            if let DataValue::Bool(val) = value {
                if val {
                    for instr in exec {
                        if let Some(abort) = exec_instruction((methods, stack, resources, state), instr)? {
                            return Ok(Some(abort));
                        }
                    }
                }
            } else {
                return Err(type_mismatch(DataType::Bool, value.get_compatible_type(), "Incompatible type for if statement".to_string()));
            }
        },
        Instruction::IfElse(check, exec_if, exec_else) => {
            let value = get_from_stack(stack, resources, *check)?;
            if let DataValue::Bool(val) = value {
                let exec = if val {
                    exec_if
                } else {
                    exec_else
                };
                for instr in exec {
                    if let Some(abort) = exec_instruction((methods, stack, resources, state), instr)? {
                        return Ok(Some(abort));
                    }
                }
            } else {
                return Err(type_mismatch(DataType::Bool, value.get_compatible_type(), "Incompatible type for if statement".to_string()));
            }
        },
        Instruction::Loop(exec) => {
            'outer: loop {
                for instr in exec {
                    if let Some(abort) = exec_instruction((methods, stack, resources, state), instr)? {
                        match abort {
                            InstructionAbort::Continue => break,
                            InstructionAbort::Break => break 'outer,
                            InstructionAbort::Return => return Ok(Some(abort))
                        }
                    }
                }
            }
        },
        Instruction::While(instr, check, exec) => {
            'outer: loop {
                //Execute the optionally provided instruction
                if let Some(instr) = instr {
                    for instr in instr {
                        if let Some(abort) = exec_instruction((methods, stack, resources, state), instr)? {
                            return Err(illegal_instruction(format!("Can't {} inside while check", match abort {
                                InstructionAbort::Continue => "continue",
                                InstructionAbort::Break => "break",
                                InstructionAbort::Return => "return"
                            })));
                        }
                    }
                }

                //Check boolean
                {
                    let val = get_from_stack(stack, resources, *check)?;
                    let val = resources.check_pop(val).map_err(resource_err::<VMError>)?;
                    if let DataValue::Bool(val) = val {
                        if !val {
                            break 'outer;
                        }
                    } else {
                        return Err(type_mismatch(DataType::Bool, val.get_compatible_type(), "Incompatible type for while loop".to_string()));
                    }
                }

                //Execute loop body
                for instr in exec {
                    if let Some(abort) = exec_instruction((methods, stack, resources, state), instr)? {
                        match abort {
                            InstructionAbort::Continue => continue 'outer,
                            InstructionAbort::Break => break 'outer,
                            InstructionAbort::Return => return Ok(Some(abort))
                        }
                    }
                }
            }
        },
        Instruction::Continue => return Ok(Some(InstructionAbort::Continue)),
        Instruction::Break => return Ok(Some(InstructionAbort::Break)),
        Instruction::Return => return Ok(Some(InstructionAbort::Return))
    }

    Ok(None)
}

fn get_from_stack(stack: &mut Stack, resources: &mut Resources, action: StackAction) -> Result<DataValue, VMError> {
    let value = match action {
        StackAction::Pop(side) => resources.check_pop(stack.pop(side).map_err(stack_err::<VMError>)?).map_err(resource_err::<VMError>)?,
        StackAction::Peek(side) => stack.peek(side).map_err(stack_err::<VMError>)?.clone()
    };
    Ok(value)
}