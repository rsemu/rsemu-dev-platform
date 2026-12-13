//! The `dev-platform` family's registration (`docs/split/design.md` §1.2,
//! row 22): the generic boards' devices — the RISC-V and AArch64 `virt`
//! boards' interrupt controllers and device-tree generators, virtio, the
//! 16550, the watchdog pin, the Linux boot stubs and printk sink, and the
//! NE2000.
//!
//! Each device has its own feature gate. [`register`] adds the enabled
//! components to a catalog.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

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
/// [`Catalog`](rsemu_core::machine::Catalog), under the family key `dev-platform`: its
/// classes, bindings, schemas and snapshot migrations (`docs/split/design.md`
/// §2.1). A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
// Every component is optional, and a build with none still compiles this
// module.
#[allow(unused_variables)]
pub fn register(c: &mut rsemu_core::machine::Catalog) -> rsemu_core::Result<()> {
    c.versioned_family("dev-platform", crate::VERSION, |c| {
        #[cfg(feature = "dev-arm")]
        c.add_classes(
            crate::arm::register,
            crate::arm::bind,
            crate::arm::schemas(),
        )?;
        #[cfg(feature = "dev-riscv")]
        c.add_classes(
            crate::riscv::register,
            crate::riscv::bind,
            crate::riscv::schemas(),
        )?;
        #[cfg(feature = "dev-virtio")]
        c.add_classes(
            crate::virtio::register,
            crate::virtio::bind,
            crate::virtio::schemas(),
        )?;
        #[cfg(feature = "dev-uart-ns16550")]
        c.add_classes(
            crate::uart::ns16550::register,
            crate::uart::ns16550::bind,
            [crate::uart::ns16550::schema()],
        )?;
        #[cfg(feature = "dev-watchdog-pin")]
        c.add_classes(
            crate::watchdog::register,
            crate::watchdog::bind,
            [crate::watchdog::schema()],
        )?;
        #[cfg(feature = "dev-linux-printk")]
        c.add_classes(
            crate::linux_printk::register,
            crate::linux_printk::bind,
            [crate::linux_printk::schema()],
        )?;
        #[cfg(feature = "dev-ne2000")]
        c.add_classes(
            crate::net::ne2000::register,
            crate::net::ne2000::bind,
            [crate::net::ne2000::schema()],
        )?;
        #[cfg(feature = "dev-linuxboot")]
        c.add_classes(
            crate::linuxboot::register,
            crate::linuxboot::bind,
            [crate::linuxboot::schema()],
        )?;
        machines::register(c)?;
        Ok(())
    })
}
