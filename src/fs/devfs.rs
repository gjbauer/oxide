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
use alloc::string::String;
use core::fmt::Write;
use crate::VnodeType;
use crate::VnodeOps;
use crate::VnodeAttr;
use alloc::sync::Arc;

pub static mut MNT_DEV: Once<devfs> = Once::new();

pub struct devfs<'a> {
    pub devices: Vec<(&'a str, u64)>,
    pub vnodes: BTreeMap<(u64), Weak<Vnode>>,
    pub current_idx: usize,
}

struct devfs_v_data;

impl<'a> devfs<'a> {
    pub fn new() -> Self {
        Self { devices: Vec::new(), vnodes: BTreeMap::new(), current_idx: 0 }
    }
    pub fn push_dev(&self, str: &str, vnode: Weak<Vnode>) {
        let count = self.devices
            .iter()
            .filter(|&&(s, _)| s == str)
            .count();
        let stripped: Vec<&str> = self.devices
            .iter()
            .map(|s| s.0.strip_prefix(str).unwrap_or(s.0))
            .collect();
        let nums: Vec<u64> = stripped
            .iter()
            .filter_map(|s| s.parse::<u64>().ok())
            .collect();
        let gap = nums.iter()
            .enumerate()
            .find(|&(i, &n)| i != n as usize)
            .map_or(nums.len(), |(i, _)| i);
        let mut s = String::from(str);
        let _ = write!(s, "{}", gap);
        let mut vnode: Vnode = Vnode { v_type: VnodeType::VNone, v_ops: Some(Arc::new(devfs_vnops)), ..Default::default()};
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

struct devfs_vfsops;

impl VfsOps for devfs_vfsops {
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

struct devfs_vnops;

impl VnodeOps for devfs_vnops {
    fn lookup(
        &self,
        vnode: &Vnode,
        name: &str,
    ) -> Result<VnodeRef, errno> {
        todo!();
    }

    fn read(
        &self,
        vnode: &Vnode,
        offset: u64,
        buf: &mut [u8],
        size: usize,
    ) -> Result<usize, errno> {
        todo!();
    }

    fn write(
        &self,
        vnode: &Vnode,
        offset: u64,
        buf: &[u8],
        size: usize,
    ) -> Result<usize, errno> {
        todo!();
    }

    fn getattr(
        &self,
        vnode: &Vnode,
    ) -> Result<VnodeAttr, errno> {
        todo!();
    }
}
