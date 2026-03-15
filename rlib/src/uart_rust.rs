// example
use core::ptr::{read_volatile, write_volatile};

#[repr(C)]
pub struct Spinlock {
    locked: u32,
    name: *const u8,
    cpu: *mut usize,
}

unsafe extern "C" {    
    unsafe fn acquire(l: *mut Spinlock);
    unsafe fn release(l: *mut Spinlock);
    unsafe fn sleep(chan: *const u8, l: *mut Spinlock);
    unsafe fn wakeup(chan: *const u8);
    unsafe fn initlock(l: *mut Spinlock, name: *const u8);
    unsafe fn consoleintr(c: i32);
    unsafe fn push_off();
    unsafe fn pop_off();
    
    unsafe static mut panicking: i32;
    unsafe static mut panicked: i32;
}

const UART0: usize = 0x10000000;

const RHR: usize = 0; 
const THR: usize = 0; 
const IER: usize = 1; 
const FCR: usize = 2; 
const ISR: usize = 2; 
const LCR: usize = 3; 
const LSR: usize = 5; 

const IER_RX_ENABLE: u8 = 1 << 0;
const IER_TX_ENABLE: u8 = 1 << 1;
const FCR_FIFO_ENABLE: u8 = 1 << 0;
const FCR_FIFO_CLEAR: u8 = 3 << 1;
const LCR_EIGHT_BITS: u8 = 3 << 0;
const LCR_BAUD_LATCH: u8 = 1 << 7;
const LSR_RX_READY: u8 = 1 << 0;
const LSR_TX_IDLE: u8 = 1 << 5;

static mut TX_LOCK: Spinlock = Spinlock {
    locked: 0,
    name: core::ptr::null(),
    cpu: core::ptr::null_mut(),
};
static mut TX_BUSY: i32 = 0;
static mut TX_CHAN: u8 = 0;

unsafe fn read_reg(reg: usize) -> u8 {
    read_volatile((UART0 + reg) as *const u8)
}

unsafe fn write_reg(reg: usize, v: u8) {
    write_volatile((UART0 + reg) as *mut u8, v);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_uartinit() {
    write_reg(IER, 0x00);

    write_reg(LCR, LCR_BAUD_LATCH);

    write_reg(0, 0x03);
    write_reg(1, 0x00);

    write_reg(LCR, LCR_EIGHT_BITS);

    write_reg(FCR, FCR_FIFO_ENABLE | FCR_FIFO_CLEAR);

    write_reg(IER, IER_TX_ENABLE | IER_RX_ENABLE);

    initlock(&raw mut TX_LOCK, "uart\0".as_ptr());
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_uartwrite(buf: *const u8, n: i32) {
    acquire(&raw mut TX_LOCK);

    for i in 0..n {
        while TX_BUSY != 0 {
            sleep(&raw const TX_CHAN, &raw mut TX_LOCK);
        }

        let c = *buf.add(i as usize);
        write_reg(THR, c);
        TX_BUSY = 1;
    }

    release(&raw mut TX_LOCK);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_uartputc_sync(c: i32) {
    if panicking == 0 {
        push_off();
    }

    if panicked != 0 {
        loop {}
    }

    while (read_reg(LSR) & LSR_TX_IDLE) == 0 {}
    write_reg(THR, c as u8);

    if panicking == 0 {
        pop_off();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_uartgetc() -> i32 {
    if (read_reg(LSR) & LSR_RX_READY) != 0 {
        read_reg(RHR) as i32
    } else {
        -1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn r_uartintr() {
    read_reg(ISR);

    acquire(&raw mut TX_LOCK);
    if (read_reg(LSR) & LSR_TX_IDLE) != 0 {
        TX_BUSY = 0;
        wakeup(&raw const TX_CHAN);
    }
    release(&raw mut TX_LOCK);

    loop {
        let c = r_uartgetc();
        if c == -1 {
            break;
        }
        consoleintr(c);
    }
}
