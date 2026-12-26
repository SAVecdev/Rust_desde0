//! Un tic cada milisegundo, y el despertador que usa Embassy.

use core::cell::RefCell;
use core::task::Waker;
use cortex_m::peripheral::SYST;
use cortex_m::peripheral::syst::SystClkSource;
use cortex_m_rt::exception;
use critical_section::Mutex;
use embassy_time_driver::Driver;
use embassy_time_queue_utils::Queue;

/// Ciclos por segundo del procesador tras arrancar en la placa emulada.
pub const CICLOS_POR_SEGUNDO: u32 = 12_000_000;

struct Reloj {
    milisegundos: u64,
    despertadores: Queue,
}

struct Tic(Mutex<RefCell<Reloj>>);

embassy_time_driver::time_driver_impl!(static TIC: Tic = Tic(Mutex::new(RefCell::new(Reloj {
    milisegundos: 0,
    despertadores: Queue::new(),
}))));

/// Pone en marcha el tic. Pide el SYST para que nadie más lo toque.
pub fn arrancar(mut systick: SYST) {
    systick.set_clock_source(SystClkSource::Core);
    systick.set_reload(CICLOS_POR_SEGUNDO / 1000 - 1);
    systick.clear_current();
    systick.enable_interrupt();
    systick.enable_counter();
}

/// Milisegundos desde que se arrancó el tic.
pub fn ahora() -> u64 {
    TIC.now()
}

#[exception]
fn SysTick() {
    critical_section::with(|cs| {
        let mut r = TIC.0.borrow(cs).borrow_mut();
        r.milisegundos += 1;
        let ahora = r.milisegundos;
        r.despertadores.next_expiration(ahora); // despierta a quien le toque
    });
}

impl Driver for Tic {
    fn now(&self) -> u64 {
        critical_section::with(|cs| self.0.borrow(cs).borrow().milisegundos)
    }

    fn schedule_wake(&self, momento: u64, quien: &Waker) {
        critical_section::with(|cs| {
            self.0
                .borrow(cs)
                .borrow_mut()
                .despertadores
                .schedule_wake(momento, quien);
        });
    }
}
