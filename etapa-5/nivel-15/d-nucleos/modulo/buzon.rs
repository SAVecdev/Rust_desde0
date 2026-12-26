// SPDX-License-Identifier: GPL-2.0

//! Un buzón de una sola carta: lo que se escribe en /dev/buzon se puede leer después.

use kernel::{
    fs::{File, Kiocb},
    iov::{IovIterDest, IovIterSource},
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    prelude::*,
};

module! {
    type: ModuloBuzon,
    name: "buzon",
    authors: ["Taller de Rust"],
    description: "Un buzon de una sola carta",
    license: "GPL",
}

/// Lo más larga que puede ser una carta.
const TOPE: usize = 4096;

kernel::sync::global_lock! {
    // SAFETY: se inicia una sola vez, al principio de `ModuloBuzon::init`,
    // antes de registrar el dispositivo que lo usa.
    unsafe(uninit) static CARTA: Mutex<KVVec<u8>> = KVVec::new();
}

#[pin_data(PinnedDrop)]
struct ModuloBuzon {
    #[pin]
    dispositivo: MiscDeviceRegistration<Buzon>,
}

impl kernel::InPlaceModule for ModuloBuzon {
    fn init(_modulo: &'static ThisModule) -> impl PinInit<Self, Error> {
        pr_info!("se abre la oficina\n");
        // SAFETY: es la única llamada, y nadie puede usar CARTA todavía.
        unsafe { CARTA.init() };

        try_pin_init!(Self {
            dispositivo <- MiscDeviceRegistration::register(MiscDeviceOptions {
                name: c"buzon",
            }),
        })
    }
}

#[pinned_drop]
impl PinnedDrop for ModuloBuzon {
    fn drop(self: Pin<&mut Self>) {
        *CARTA.lock() = KVVec::new();
        pr_info!("se cierra la oficina\n");
    }
}

struct Buzon;

#[vtable]
impl MiscDevice for Buzon {
    type Ptr = KBox<Self>;

    fn open(_archivo: &File, _registro: &MiscDeviceRegistration<Self>) -> Result<KBox<Self>> {
        Ok(KBox::new(Buzon, GFP_KERNEL)?)
    }

    fn read_iter(mut k: Kiocb<'_, Self::Ptr>, destino: &mut IovIterDest<'_>) -> Result<usize> {
        let carta = CARTA.lock();
        destino.simple_read_from_buffer(k.ki_pos_mut(), &carta)
    }

    fn write_iter(_k: Kiocb<'_, Self::Ptr>, origen: &mut IovIterSource<'_>) -> Result<usize> {
        if origen.len() > TOPE {
            return Err(EFBIG);
        }
        let mut nueva = KVVec::new();
        let leidos = origen.copy_from_iter_vec(&mut nueva, GFP_KERNEL)?;
        *CARTA.lock() = nueva;
        pr_info!("carta de {} bytes\n", leidos);
        Ok(leidos)
    }
}
