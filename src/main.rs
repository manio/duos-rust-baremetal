#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

use core::arch::global_asm;
global_asm!(include_str!("entry.asm"));


#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    clear_bss();
    loop {
        prints("hello rust in milkv duo \r\n".as_bytes());
    }
}

const UART0_THR: u32 = 0x04140000;
const UART0_LSR: u32 = 0x04140014;

fn prints(bytes:&[u8]){
    for byte in bytes {
        print(byte);
    }
}

fn print(byte: &u8) {
    unsafe {
        let state_ptr = UART0_LSR as *const u32;
        let ptr = UART0_THR as *mut u8;

        let mut state = 0;
        while state == 0 {
            state =  core::ptr::read_volatile(state_ptr) & 0x20 ;
        }

        core::ptr::write_volatile(ptr, *byte);
    }
}

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }
    (sbss as usize..ebss as usize).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}
