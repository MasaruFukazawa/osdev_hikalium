use crate::info;
use crate::pci::BusDeviceFunction;
use crate::pci::Pci;
use crate::pci::VendorDeviceId;
use crate::result::Result;

pub struct PciXhciDriver {}

impl PciXhciDriver {
    pub fn supports(vp: VendorDeviceId) -> bool {
        const VDI_LIST: [VendorDeviceId; 3] = [
            VendorDeviceId {
                vender: 0x1b36,
                device: 0x000d,
            },
            VendorDeviceId {
                vender: 0x8086,
                device: 0x31a8,
            },
            VendorDeviceId {
                vender: 0x8086,
                device: 0x02ed,
            },
        ];

        VDI_LIST.contains(&vp)
    }

    pub fn attach(pci: &Pci, bdf: BusDeviceFunction) -> Result<()> {
        info!("Xhci found at: {bdf:?}");

        pci.disable_interrupt(bdf)?;
        pci.enable_bus_master(bdf)?;

        let bar0 = pci.try_bar0_eme64(bdf)?;

        bar0.disable_cache();

        info!("Xhci: {bar0:?}");

        Err("wip")
    }
}
