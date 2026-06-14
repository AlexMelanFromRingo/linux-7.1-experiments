// SPDX-License-Identifier: GPL-2.0

//! Rust safe-counter sample — an *original* demonstration module written for
//! this experiment to show "expanding Rust use in the kernel".
//!
//! It registers a misc character device `/dev/rust-safe-counter` backed by a
//! `Mutex`-protected 64-bit counter. Everything it does is memory-safe by
//! construction:
//!
//!   * the shared state lives behind a `Mutex`, so a data race is a *compile
//!     error*, not a runtime bug (no forgotten spin_lock);
//!   * the counter uses checked/saturating arithmetic — no UB on overflow;
//!   * heap state is owned via `KBox`/RAII, so there is no use-after-free and
//!     no manual `kfree`;
//!   * user/kernel copies go through the typed `UserSlice` API, which cannot
//!     be made to read/write past the ioctl-declared size.
//!
//! Example userspace driver:
//! ```c
//! #include <fcntl.h>
//! #include <stdint.h>
//! #include <stdio.h>
//! #include <sys/ioctl.h>
//! #include <unistd.h>
//!
//! #define RUST_COUNTER_INC   _IO('C', 0x01)
//! #define RUST_COUNTER_GET   _IOR('C', 0x02, uint64_t)
//! #define RUST_COUNTER_RESET _IO('C', 0x03)
//! #define RUST_COUNTER_HELLO _IO('C', 0x04)
//!
//! int main(void) {
//!     uint64_t v = 0;
//!     int fd = open("/dev/rust-safe-counter", O_RDWR);
//!     ioctl(fd, RUST_COUNTER_HELLO);
//!     ioctl(fd, RUST_COUNTER_INC);
//!     ioctl(fd, RUST_COUNTER_INC);
//!     ioctl(fd, RUST_COUNTER_GET, &v);
//!     printf("counter = %llu\n", (unsigned long long)v);   // -> 2
//!     close(fd);
//!     return 0;
//! }
//! ```

use kernel::{
    device::Device,
    fs::File,
    ioctl::{_IO, _IOC_SIZE, _IOR},
    miscdevice::{MiscDevice, MiscDeviceOptions, MiscDeviceRegistration},
    new_mutex,
    prelude::*,
    sync::{aref::ARef, Mutex},
    uaccess::{UserSlice, UserSliceWriter},
};

const RUST_COUNTER_INC: u32 = _IO('C' as u32, 0x01);
const RUST_COUNTER_GET: u32 = _IOR::<u64>('C' as u32, 0x02);
const RUST_COUNTER_RESET: u32 = _IO('C' as u32, 0x03);
const RUST_COUNTER_HELLO: u32 = _IO('C' as u32, 0x04);

module! {
    type: RustSafeCounterModule,
    name: "rust_safe_counter",
    authors: ["Linux-kernel Rust experiment"],
    description: "Memory-safe misc-device counter written in Rust",
    license: "GPL",
}

#[pin_data]
struct RustSafeCounterModule {
    #[pin]
    _miscdev: MiscDeviceRegistration<RustSafeCounter>,
}

impl kernel::InPlaceModule for RustSafeCounterModule {
    fn init(_module: &'static ThisModule) -> impl PinInit<Self, Error> {
        pr_info!("rust_safe_counter: init — safe Rust device coming up\n");
        pr_info!("rust_safe_counter: built-in = {}\n", !cfg!(MODULE));

        let options = MiscDeviceOptions {
            name: c"rust-safe-counter",
        };

        try_pin_init!(Self {
            _miscdev <- MiscDeviceRegistration::register(options),
        })
    }
}

/// State shared across all open file descriptors, guarded by a `Mutex`.
struct Inner {
    count: u64,
}

#[pin_data(PinnedDrop)]
struct RustSafeCounter {
    #[pin]
    inner: Mutex<Inner>,
    dev: ARef<Device>,
}

#[vtable]
impl MiscDevice for RustSafeCounter {
    type Ptr = Pin<KBox<Self>>;

    fn open(_file: &File, misc: &MiscDeviceRegistration<Self>) -> Result<Pin<KBox<Self>>> {
        let dev = ARef::from(misc.device());
        dev_info!(dev, "rust_safe_counter: opened\n");

        KBox::try_pin_init(
            try_pin_init! {
                RustSafeCounter {
                    inner <- new_mutex!(Inner { count: 0_u64 }),
                    dev: dev,
                }
            },
            GFP_KERNEL,
        )
    }

    fn ioctl(me: Pin<&RustSafeCounter>, _file: &File, cmd: u32, arg: usize) -> Result<isize> {
        let arg = UserPtr::from_addr(arg);
        let size = _IOC_SIZE(cmd);

        match cmd {
            RUST_COUNTER_INC => me.inc()?,
            RUST_COUNTER_GET => me.get(UserSlice::new(arg, size).writer())?,
            RUST_COUNTER_RESET => me.reset()?,
            RUST_COUNTER_HELLO => me.hello()?,
            _ => {
                dev_err!(me.dev, "rust_safe_counter: unknown ioctl {}\n", cmd);
                return Err(ENOTTY);
            }
        };

        Ok(0)
    }
}

#[pinned_drop]
impl PinnedDrop for RustSafeCounter {
    fn drop(self: Pin<&mut Self>) {
        dev_info!(self.dev, "rust_safe_counter: closed\n");
    }
}

impl RustSafeCounter {
    fn inc(&self) -> Result<isize> {
        let mut guard = self.inner.lock();
        // Saturating add: no undefined behaviour, no panic on overflow.
        guard.count = guard.count.saturating_add(1);
        dev_info!(self.dev, "rust_safe_counter: count -> {}\n", guard.count);
        Ok(0)
    }

    fn reset(&self) -> Result<isize> {
        let mut guard = self.inner.lock();
        guard.count = 0;
        dev_info!(self.dev, "rust_safe_counter: reset\n");
        Ok(0)
    }

    fn get(&self, mut writer: UserSliceWriter) -> Result<isize> {
        let value = self.inner.lock().count;
        // Typed, bounds-checked copy to userspace.
        writer.write::<u64>(&value)?;
        Ok(0)
    }

    fn hello(&self) -> Result<isize> {
        dev_info!(self.dev, "rust_safe_counter: hello from safe Rust\n");
        Ok(0)
    }
}
