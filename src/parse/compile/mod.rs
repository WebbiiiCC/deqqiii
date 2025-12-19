pub mod compiler;
pub mod decompiler;
pub mod llvm_compiler;

pub const COMPILE_MAGIC_LENGTH: usize = 6;
pub const COMPILE_MAGIC: [u8; COMPILE_MAGIC_LENGTH] = [1, 68, 81, 67, 29, 2];
