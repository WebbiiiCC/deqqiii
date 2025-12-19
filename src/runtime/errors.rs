use crate::runtime::intrinsics::IntrinsicError;
use crate::runtime::resource::ResourceError;
use crate::runtime::stack::StackError;
use crate::util::types::DataType;

pub fn type_mismatch(req: DataType, prov: DataType, msg: String) -> String {
    format!("Type mismatch: Required={:?}, Provided={:?} ({})", req, prov, msg)
}

pub fn method_call_failed(name: &String, stage: &str, reason: String) -> String {
    format!("Method call to {:?} failed in stage {} ({})", name, stage, reason)
}

pub fn illegal_instruction(msg: String) -> String {
    format!("Illegal instruction: {}", msg)
}

pub fn stack_err<T>(err: StackError) -> T
    where T: From<String> {
    let mut s = String::new();
    s.push_str("Stack Error: ");
    s.push_str(err.as_str());
    T::from(s)
}

pub fn resource_err<T>(err: ResourceError) -> T
    where T: From<String> {
    let mut s = String::new();
    s.push_str("Resource Error: ");
    s.push_str(err.as_str());
    T::from(s)
}

pub fn intrinsic_err<T>(err: IntrinsicError) -> T
    where T: From<String> {
    let mut s = String::new();
    s.push_str("Intrinsic Error: ");
    s.push_str(err.as_str());
    T::from(s)
}