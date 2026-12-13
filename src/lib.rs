//! The `dev-platform` family's registration (`docs/split/design.md` §1.2,
//! row 22): the generic boards' devices — the RISC-V and AArch64 `virt`
//! boards' interrupt controllers and device-tree generators, virtio, the
//! 16550, the watchdog pin, the Linux boot stubs and printk sink, and the
//! NE2000.
//!
//! The family spans several modules of [`crate::dev`], none of which is
//! compiled for every member, so its `register` lives here, always compiled,
//! with one `#[cfg]` arm per component.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Path-preserving imports (rsemu docs/split/design.md §1.1). The code here
// moved out of the rsemu monolith and still names `crate::core::…`,
// `crate::dev::…` and so on; these resolve those paths to the crates that
// hold them now. Transitional: the paths can be rewritten to the direct form
// at leisure.
#[allow(unused_imports)]
use rsemu_bus as bus;
#[allow(unused_imports)]
use rsemu_core as core;
#[allow(unused_imports)]
use rsemu_core::host;
#[allow(unused_imports)]
use rsemu_core::machine;
#[allow(unused_imports)]
pub(crate) mod cpu {
    #[cfg(feature = "rsemu-cpu-arm")]
    pub(crate) use rsemu_cpu_arm as arm;
    #[cfg(feature = "rsemu-cpu-riscv")]
    pub(crate) use rsemu_cpu_riscv as riscv;
    #[cfg(feature = "rsemu-cpu-z80")]
    pub(crate) use rsemu_cpu_z80 as z80;
}
#[allow(unused_imports)]
pub(crate) mod dev {
    pub(crate) use crate as platform;
    #[cfg(feature = "dev-arm")]
    pub(crate) use crate::arm;
    #[cfg(any(feature = "dev-rp2350", feature = "dev-k210"))]
    pub(crate) use crate::dw_apb_i2c;
    #[cfg(feature = "dev-linux-printk")]
    pub(crate) use crate::linux_printk;
    #[cfg(feature = "dev-linuxboot")]
    pub(crate) use crate::linuxboot;
    #[cfg(feature = "dev-net")]
    pub(crate) use crate::net;
    #[cfg(feature = "dev-riscv")]
    pub(crate) use crate::riscv;
    #[cfg(feature = "dev-uart-ns16550")]
    pub(crate) use crate::uart;
    #[cfg(feature = "dev-virtio")]
    pub(crate) use crate::virtio;
    #[cfg(feature = "dev-watchdog-pin")]
    pub(crate) use crate::watchdog;
    pub(crate) use rsemu_core::dev::*;
    pub(crate) use rsemu_core::dt::fdt;
    #[cfg(feature = "rsemu-dev-storage")]
    pub(crate) use rsemu_dev_storage as storage;
    #[cfg(feature = "rsemu-dev-storage")]
    pub(crate) use rsemu_dev_storage::*;
}

#[cfg(feature = "dev-riscv")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-riscv")))]
pub mod riscv;

#[cfg(feature = "dev-arm")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-arm")))]
pub mod arm;

#[cfg(feature = "dev-virtio")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-virtio")))]
pub mod virtio;

#[cfg(feature = "dev-uart-ns16550")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-uart-ns16550")))]
pub mod uart;

// The Synopsys `DW_apb_i2c` controller both of those chips carry.
//
// Not API: `pub` because the RP2 and K210 families build their I²C classes
// on it, and those are separate crates once the families are split
// (`docs/split/design.md` §4). Its home is the platform family.
#[cfg(any(feature = "dev-rp2350", feature = "dev-k210"))]
#[doc(hidden)]
pub mod dw_apb_i2c;

#[cfg(feature = "dev-watchdog-pin")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-watchdog-pin")))]
pub mod watchdog;

#[cfg(feature = "dev-linuxboot")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-linuxboot")))]
pub mod linuxboot;

#[cfg(feature = "dev-linux-printk")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-linux-printk")))]
pub mod linux_printk;

#[cfg(feature = "dev-net")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-net")))]
pub mod net;

pub mod machines;

/// Register the `dev-platform` components this build has with a
/// [`Catalog`](crate::machine::Catalog), under the family key `dev-platform`: its
/// classes, bindings, schemas and snapshot migrations (`docs/split/design.md`
/// §2.1). A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
// Every component is optional, and a build with none still compiles this
// module.
#[allow(unused_variables)]
pub fn register(c: &mut crate::machine::Catalog) -> crate::core::Result<()> {
    c.versioned_family("dev-platform", crate::VERSION, |c| {
        #[cfg(feature = "dev-arm")]
        c.add_classes(
            crate::dev::arm::register,
            crate::dev::arm::bind,
            crate::dev::arm::schemas(),
        )?;
        #[cfg(feature = "dev-riscv")]
        c.add_classes(
            crate::dev::riscv::register,
            crate::dev::riscv::bind,
            crate::dev::riscv::schemas(),
        )?;
        #[cfg(feature = "dev-virtio")]
        c.add_classes(
            crate::dev::virtio::register,
            crate::dev::virtio::bind,
            crate::dev::virtio::schemas(),
        )?;
        #[cfg(feature = "dev-uart-ns16550")]
        c.add_classes(
            crate::dev::uart::ns16550::register,
            crate::dev::uart::ns16550::bind,
            [crate::dev::uart::ns16550::schema()],
        )?;
        #[cfg(feature = "dev-watchdog-pin")]
        c.add_classes(
            crate::dev::watchdog::register,
            crate::dev::watchdog::bind,
            [crate::dev::watchdog::schema()],
        )?;
        #[cfg(feature = "dev-linux-printk")]
        c.add_classes(
            crate::dev::linux_printk::register,
            crate::dev::linux_printk::bind,
            [crate::dev::linux_printk::schema()],
        )?;
        #[cfg(feature = "dev-ne2000")]
        c.add_classes(
            crate::dev::net::ne2000::register,
            crate::dev::net::ne2000::bind,
            [crate::dev::net::ne2000::schema()],
        )?;
        #[cfg(feature = "dev-linuxboot")]
        c.add_classes(
            crate::dev::linuxboot::register,
            crate::dev::linuxboot::bind,
            [crate::dev::linuxboot::schema()],
        )?;
        machines::register(c)?;
        Ok(())
    })
}
