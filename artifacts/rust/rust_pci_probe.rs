// SPDX-License-Identifier: GPL-2.0

//! A Rust PCI driver written for this experiment, built on QEMU's `pci-testdev`
//! interface (the same device the in-tree Rust PCI sample targets).
//!
//! Run QEMU with `-device pci-testdev` to make it probe. It demonstrates a real,
//! memory-safe PCI driver: it enables the device, maps BAR0 through a
//! lifetime-managed `Devres<Bar>`, reads identifying information from PCI config
//! space, and exercises the test device's MMIO registers — all via typed,
//! bounds-checked Rust APIs. There is no manual `ioremap`/`iounmap` (the
//! `Devres` mapping is released automatically), and every register access is
//! checked against the mapped window.

use kernel::{
    device::{
        Bound,
        Core, //
    },
    devres::Devres,
    io::{
        register,
        register::Array,
        Io, //
    },
    num::Bounded,
    pci,
    prelude::*,
    sync::aref::ARef, //
};

mod regs {
    use super::*;

    register! {
        pub(super) TEST(u8) @ 0x0 {
            7:0 index => TestIndex;
        }

        pub(super) OFFSET(u32) @ 0x4 {
            31:0 offset;
        }

        pub(super) DATA(u8) @ 0x8 {
            7:0 data;
        }

        pub(super) COUNT(u32) @ 0xC {
            31:0 count;
        }
    }

    pub(super) const END: usize = 0x10;
}

type Bar0 = pci::Bar<{ regs::END }>;

#[derive(Copy, Clone, Debug)]
struct TestIndex(u8);

impl From<Bounded<u8, 8>> for TestIndex {
    fn from(value: Bounded<u8, 8>) -> Self {
        Self(value.into())
    }
}

impl From<TestIndex> for Bounded<u8, 8> {
    fn from(value: TestIndex) -> Self {
        value.0.into()
    }
}

impl TestIndex {
    const NO_EVENTFD: Self = Self(0);
}

#[pin_data(PinnedDrop)]
struct RustPciProbe {
    pdev: ARef<pci::Device>,
    #[pin]
    bar: Devres<Bar0>,
    index: TestIndex,
}

kernel::pci_device_table!(
    PCI_TABLE,
    MODULE_PCI_TABLE,
    <RustPciProbe as pci::Driver>::IdInfo,
    [(
        pci::DeviceId::from_id(pci::Vendor::REDHAT, 0x5),
        TestIndex::NO_EVENTFD
    )]
);

impl RustPciProbe {
    /// Drive the test device once and return its data-match count.
    fn run_testdev(index: &TestIndex, bar: &Bar0) -> Result<u32> {
        bar.write_reg(regs::TEST::zeroed().with_index(*index));

        let offset = bar.read(regs::OFFSET).into_raw() as usize;
        let data = bar.read(regs::DATA).into();

        // Write `data` at `offset` to bump `count`. `offset` is runtime data, so
        // this uses the checked `try_write8` (it can fail if out of the window).
        bar.try_write8(data, offset)?;

        Ok(bar.read(regs::COUNT).into())
    }

    /// Read identifying fields straight from PCI configuration space.
    fn dump_config(pdev: &pci::Device<Bound>) {
        let config = pdev.config_space();

        register! {
            VENDOR_ID(u16) @ 0x0 { 15:0 vendor_id; }
            DEVICE_ID(u16) @ 0x2 { 15:0 device_id; }
            REVISION_ID(u8) @ 0x8 { 7:0 revision_id; }
            BAR(u32)[6] @ 0x10 { 31:0 value; }
        }

        dev_info!(
            pdev,
            "rust_pci_probe: config space  vendor=0x{:04x} device=0x{:04x} rev=0x{:02x}\n",
            config.read(VENDOR_ID).vendor_id(),
            config.read(DEVICE_ID).device_id(),
            config.read(REVISION_ID).revision_id()
        );
        dev_info!(
            pdev,
            "rust_pci_probe: BAR0 base = 0x{:08x}\n",
            config.read(BAR::at(0)).value()
        );
    }
}

impl pci::Driver for RustPciProbe {
    type IdInfo = TestIndex;

    const ID_TABLE: pci::IdTable<Self::IdInfo> = &PCI_TABLE;

    fn probe(pdev: &pci::Device<Core>, info: &Self::IdInfo) -> impl PinInit<Self, Error> {
        pin_init::pin_init_scope(move || {
            dev_info!(
                pdev,
                "rust_pci_probe: probing pci-testdev (PCI ID {}, 0x{:x})\n",
                pdev.vendor_id(),
                pdev.device_id()
            );

            pdev.enable_device_mem()?;
            pdev.set_master();

            Ok(try_pin_init!(Self {
                bar <- pdev.iomap_region_sized::<{ regs::END }>(0, c"rust_pci_probe"),
                index: *info,
                _: {
                    let bar = bar.access(pdev.as_ref())?;
                    Self::dump_config(pdev);
                    let count = Self::run_testdev(info, bar)?;
                    dev_info!(
                        pdev,
                        "rust_pci_probe: MMIO ok, testdev data-match count = {} -> driver bound\n",
                        count
                    );
                },
                pdev: pdev.into(),
            }))
        })
    }

    fn unbind(pdev: &pci::Device<Core>, this: Pin<&Self>) {
        if let Ok(bar) = this.bar.access(pdev.as_ref()) {
            bar.write_reg(regs::TEST::zeroed().with_index(this.index));
        }
    }
}

#[pinned_drop]
impl PinnedDrop for RustPciProbe {
    fn drop(self: Pin<&mut Self>) {
        dev_info!(self.pdev, "rust_pci_probe: removed\n");
    }
}

kernel::module_pci_driver! {
    type: RustPciProbe,
    name: "rust_pci_probe",
    authors: ["Linux-kernel Rust experiment"],
    description: "Rust PCI driver (pci-testdev) for the kernel experiment",
    license: "GPL v2",
}
