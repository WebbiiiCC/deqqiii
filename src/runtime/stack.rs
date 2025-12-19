use std::collections::VecDeque;
use std::fmt::Debug;
use crate::util::types::{DataValue, StackSide};

#[derive(Debug)]
pub(crate) struct Stack {
    stack: Vec<VecDeque<DataValue>>
}

pub type StackError = String;

impl Stack {
    pub fn incr(&mut self) {
        self.stack.push(VecDeque::new());
    }

    pub fn decr(&mut self) -> Option<VecDeque<DataValue>> {
        self.stack.pop()
    }

    fn current_stack(&mut self) -> Result<&mut VecDeque<DataValue>, StackError> {
        let idx = self.stack.len() - 1;
        self.stack.get_mut(idx)
            .map_or_else(|| Err("No stack to work on, are you trying to execute commands outside of a method?".to_string()), |v| Ok(v))
    }

    pub fn push_left(&mut self, data: DataValue) -> Result<(), StackError> {
        self.current_stack()?.push_front(data);
        Ok(())
    }

    pub fn push_right(&mut self, data: DataValue) -> Result<(), StackError> {
        self.current_stack()?.push_back(data);
        Ok(())
    }

    pub fn push(&mut self, data: DataValue, side: StackSide) -> Result<(), StackError> {
        let stack = self.current_stack()?;
        match side {
            StackSide::Left => stack.push_front(data),
            StackSide::Right => stack.push_back(data)
        }
        Ok(())
    }

    pub fn pop(&mut self, side: StackSide) -> Result<DataValue, StackError> {
        let stack = self.current_stack()?;
        let value = match side {
            StackSide::Left => stack.pop_front(),
            StackSide::Right => stack.pop_back()
        };
        value.map_or_else(|| Err(format!("Can't {} {} {} empty stack", "pop", side, "from")), |v| Ok(v))
    }

    pub fn peek(&mut self, side: StackSide) -> Result<&DataValue, StackError> {
        let stack = self.current_stack()?;
        let value = match side {
            StackSide::Left => stack.get(0),
            StackSide::Right => {
                let idx = stack.len() as i32 - 1;
                if idx.is_negative() {
                    None
                } else {
                    stack.get(idx as usize)
                }
            }
        };
        value.map_or_else(|| Err(format!("Can't {} {} {} empty stack", "peek", side, "at")), |v| Ok(v))
    }
}

impl Default for Stack {
    fn default() -> Self {
        Self {
            stack: vec![]
        }
    }
}