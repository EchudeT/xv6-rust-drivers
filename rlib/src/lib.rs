#![no_std]
#![allow(unsafe_op_in_unsafe_fn)]

pub mod uart_rust;
pub mod virtio_rust;

pub use uart_rust::*;
pub use virtio_rust::*;

#[unsafe(no_mangle)] 
pub extern "C" fn rust_add(a: i32, b: i32) -> i32 {
    a + b
}

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
