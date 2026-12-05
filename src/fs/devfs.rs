use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::*;
use alloc::sync::Weak;
use crate::Vnode;
use crate::errno::errno;
use crate::VnodeRef;
use crate::Mount;
use crate::VfsOps;
use spin::once::Once;

pub static mut MNT_DEV: Once<devfs> = Once::new();

pub struct devfs<'a> {
    pub devices: Vec<(&'a str, u64)>,
    pub vnodes: BTreeMap<(u64), Weak<Vnode>>,
    pub current_idx: usize,
}

impl<'a> devfs<'a> {
    pub fn new() -> Self {
        Self { devices: Vec::new(), vnodes: BTreeMap::new(), current_idx: 0 }
    }
    pub fn push_dev(&self, str: &str, vnode: Weak<Vnode>) {
        let count = self.devices
            .iter()
            .filter(|&&(s, _)| s == str)
            .count();
        // Append count to device base string
        // Create device vnode
        // Push device string to devfs with current_idx
        // Push device vnode to devfs with current_idx
        // Increment current_idx
        todo!();
    }
}

#[allow(static_mut_refs)]
#[unsafe(no_mangle)]
pub extern "C" fn devfsinit() {
    unsafe { MNT_DEV.call_once(|| devfs::new()) };
}

impl<'a> VfsOps for devfs<'a> {
    fn root(
        &self,
        mount: &Mount,
    ) -> Result<VnodeRef, errno> {
        todo!();
    }

    fn vget(
        &self,
        mount: &Mount,
        inode: u64,
    ) -> Result<VnodeRef, errno> {
        todo!();
    }

    fn sync(
        &self,
        mount: &Mount,
    ) -> Result<u64, errno> {
        todo!();
    }

    fn unmount(
        &self,
        mount: &Mount,
    ) -> Result<u64, errno> {
        todo!();
    }
}
