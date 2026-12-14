use std::sync::atomic::{AtomicBool};
pub static IN_TOOL: AtomicBool = AtomicBool::new(false);
pub static STOP: AtomicBool = AtomicBool::new(false);