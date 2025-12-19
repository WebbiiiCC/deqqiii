use std::fmt::{Display, Formatter};
use crate::util::number::F64;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum DataType {
    Number,
    Bool,
    String,
    Pointer,
    Any
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum StackSide {
    Left,
    Right
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum StackAction {
    Pop(StackSide),
    Peek(StackSide)
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum DataValue {
    Number(F64),
    Bool(bool),
    String(String),
    Pointer(u16)
}

impl DataValue {
    pub fn applicable_for(&self, data_type: DataType) -> bool {
        data_type == DataType::Any || data_type == self.get_compatible_type()
    }

    pub fn get_compatible_type(&self) -> DataType {
        match self {
            DataValue::Number(_) => DataType::Number,
            DataValue::Bool(_) => DataType::Bool,
            DataValue::String(_) => DataType::String,
            DataValue::Pointer(_) => DataType::Pointer
        }
    }
}

impl ToString for DataType {
    fn to_string(&self) -> String {
        match self {
            DataType::Number => "num",
            DataType::Bool => "bool",
            DataType::String => "str",
            DataType::Pointer => "res",
            DataType::Any => "any"
        }.to_string()
    }
}

impl Display for StackSide {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            StackSide::Left => write!(f, "Left"),
            StackSide::Right => write!(f, "Right")
        }
    }
}