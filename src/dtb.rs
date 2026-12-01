use core::slice;
use fdt::Fdt;

pub struct MmioRegion {
    pub base: usize,
    pub size: usize,
}

pub fn find_mmio(fdt: &Fdt<'_>, compatible: &[&str]) -> Option<MmioRegion> {
    let node = fdt.find_compatible(compatible)?;
    let region = node.reg()?.next()?;

    Some(MmioRegion {
        base: region.starting_address as usize,
        size: region.size?,
    })
}

pub fn find_lowest_mmio(fdt: &Fdt<'_>, compatible: &[&str]) -> Option<MmioRegion> {
    fdt.all_nodes()
        .filter(|node| {
            node.compatible()
                .map(|c| c.all().any(|s| compatible.contains(&s)))
                .unwrap_or(false)
        })
        .filter_map(|node| {
            let region = node.reg()?.next()?;

            Some(MmioRegion {
                base: region.starting_address as usize,
                size: region.size?,
            })
        })
        .min_by_key(|region| region.base)
}


