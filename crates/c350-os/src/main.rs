#![no_std]
#![no_main]

use core::panic::PanicInfo;

use c350_arch::Arch;
use c350_drivers::audio::PolyphonicSynth;
use c350_drivers::cstn_lcd::CstnLcdController;
use c350_drivers::flash::NorFlashMmio;
use c350_drivers::gsm_modem::{GsmBand, GsmModem};
use c350_drivers::keypad::KeypadMatrix;
use c350_drivers::pmu::PmuDriver;
use c350_drivers::usb::MiniUsbController;
use c350_kernel::irq::KernelEvent;
use c350_os::C350Os;

static mut KERNEL_OS: C350Os = C350Os::new();

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let lcd = CstnLcdController::new();
    let mut keypad = KeypadMatrix::new();
    let flash = NorFlashMmio::new();
    let mut modem = GsmModem::new();
    let usb = MiniUsbController::new();
    let pmu = PmuDriver::new();

    unsafe {
        lcd.init();
        keypad.init();
        modem.init(GsmBand::Gsm900_1800);
        let _ = modem.read_sim_hardware();
    }

    let os = unsafe { &mut *core::ptr::addr_of_mut!(KERNEL_OS) };
    let _ = os.fs.load_from_flash(&flash);
    os.boot();

    unsafe {
        lcd.flush(&os.fb);
    }

    loop {
        // 1. Poll hardware keypad matrix
        if let Some(ke) = unsafe { keypad.poll() } {
            let _ = os.events.push(KernelEvent::Key(ke));
        }

        // 2. Poll Mini-USB for AT commands
        if let Some(byte) = unsafe { usb.recv_byte_or_none() } {
            if let Some(resp) = os.at.feed_byte(byte, &os.modem, &os.battery) {
                unsafe { usb.write_bytes(resp.as_bytes()) };
            }
        }

        // 3. Poll PMU charge state
        unsafe {
            os.battery.charging = pmu.is_charging();
        }

        // 4. Advance RTOS tick (10 ms) & drain event queue
        let _ = os.events.push(KernelEvent::Tick(10));
        while let Some(ev) = os.events.pop() {
            os.dispatch_event(ev);
        }

        // 5. Render 96x65 12-bit CSTN framebuffer & flush to LCD MMIO
        os.render();
        unsafe {
            lcd.set_backlight(os.timer.backlight_on);
            lcd.flush(&os.fb);
            PolyphonicSynth::flush_to_hardware(&os.synth);
        }

        Arch::halt_wait_irq();
    }
}

trait UsbPollExt {
    unsafe fn recv_byte_or_none(&self) -> Option<u8>;
}

impl UsbPollExt for MiniUsbController {
    unsafe fn recv_byte_or_none(&self) -> Option<u8> {
        unsafe { self.read_byte() }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    Arch::disable_irqs();
    loop {
        Arch::halt_wait_irq();
    }
}
