#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::arch::asm;

#[panic_handler]
unsafe fn panic(_info: &PanicInfo) -> ! {
    loop {asm!("wfi")}
}

use core::arch::global_asm;
global_asm!(include_str!("entry.asm"));

const GPIOA_BASE: *mut u32 = 0x03020000 as *mut u32;
const LED_PIN: u32 = 509;
const LED_MASK: u32 = 1 << (LED_PIN - 480); // 1 << 29
const BUTTON_MASK: u32 = 1 << 20; // GPIOA / PIN offset 20
const GPIO_EXT_PORTA: u32 = 0x050; // here is PIN data value

unsafe fn delay() {
    for _ in 0..1_000_000 { core::arch::asm!("nop"); }
}

unsafe fn button_polling_loop() {
    // divide by 4 to convert byte offset to u32 pointer offset
    let data_reg = GPIOA_BASE.add((GPIO_EXT_PORTA / 4).try_into().unwrap());

    loop {
        let val = data_reg.read_volatile();
        if val & BUTTON_MASK != 0 {
            handle_button_press();
            //break;
        }

        // short delay using NOPs instead of busy-waiting
        // 1 ms ≈ 700,000 cycles
        for _ in 0..700_000 {
            asm!("nop");
        }
    }
}

unsafe fn handle_button_press() {
    blink_led();
}

/// Initialize LED as output
unsafe fn init_led() {
    // Add 4 bytes (32 bits) to the base address by adding 1 to the pointer,
    // because GPIO_SWPORTA_DDR is at offset 0x004
    let oe = GPIOA_BASE.add(1);

    let val = oe.read_volatile();
    oe.write_volatile(val | LED_MASK); // bit set → output
}

unsafe fn blink_led() {
    // LED ON
    let reg = GPIOA_BASE;
    let val = reg.read_volatile();
    reg.write_volatile(val | LED_MASK);

    delay();

    // LED OFF
    let val = reg.read_volatile();
    reg.write_volatile(val & !LED_MASK);

    delay();
}

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    clear_bss();
    unsafe {
        init_led();
        button_polling_loop();
        loop {
            blink_led();
        }
    }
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
