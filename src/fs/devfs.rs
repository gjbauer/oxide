use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::*;
use crate::Vnode;
use crate::errno::errno;
use crate::VnodeRef;
use crate::Mount;
use crate::VfsOps;
use spin::once::Once;
use alloc::string::{ String, ToString };
use core::fmt::Write;
use crate::VnodeType;
use crate::VnodeOps;
use crate::VnodeAttr;
use alloc::sync::Arc;
use crate::{rootinit, getroot};
use core::sync::atomic::{AtomicU64, Ordering};
use core::any::Any;
use spin::Mutex;
use crate::vfs::*;
use crate::VnodeType::*;
use crate::disk::Disk;
use crate::disk::BlockDeviceRef;
use crate::println;

pub type DeviceId = u64;

static NEXT_DEVICE_ID: AtomicU64 = AtomicU64::new(0);

pub fn alloc_device_id() -> DeviceId {
    NEXT_DEVICE_ID.fetch_add(1, Ordering::Relaxed)
}

static NEXT_INODE: AtomicU64 = AtomicU64::new(0);

pub fn alloc_inode() -> u64 {
    NEXT_INODE.fetch_add(1, Ordering::Relaxed)
}

pub struct DevfsEntry {
    pub name: String,
    pub device_id: DeviceId,
    pub inode: u64,    /* Minor */
}

pub enum DeviceNode {
    Block(BlockDeviceRef),
}

pub static mut MNT_DEV: Once<devfs> = Once::new();
pub static mut MNT_DEV_VNODE: Once<Arc<Vnode>> = Once::new();

pub struct devfs {
    pub devices: Vec<DevfsEntry>,
    pub vnodes: BTreeMap<u64, Arc<Vnode>>,
}

struct devfs_v_data {
    pub device: Arc<DeviceNode>
}

impl devfs {
    pub fn new() -> Self {
        Self { devices: Vec::new(), vnodes: BTreeMap::new() }
    }
    pub fn make_dev(&mut self, str: &str, dev_id: DeviceId, device: DeviceNode, vtype: VnodeType) {
        let stripped: Vec<String> = self.devices
            .iter()
            .map(|d| String::from(
            d.name.strip_prefix(str).unwrap_or(d.name.as_str())
            ))
            .collect();
        let nums: Vec<u64> = stripped
            .iter()
            .filter_map(|s| s.parse::<u64>().ok())
            .collect();
        let gap = nums.iter()
            .enumerate()
            .find(|&(i, &n)| i != n as usize)
            .map_or(nums.len(), |(i, _)| i);
        let mut s: String = "".to_string();
        let devarc = Arc::new(device);
        if let DeviceNode::Block(block_dev) = &*devarc {
            let devref = Arc::clone(block_dev);
            let _ = write!(s, "disk{}", gap);
            let disk = Disk::new(s.clone(), devref);
            let inode = alloc_inode();
            self.devices.push(DevfsEntry{ name: s.clone(), device_id:  dev_id, inode: inode});
            let v_data: devfs_v_data = devfs_v_data{ device: devarc };
            let odvnode: Arc<Vnode> = Arc::new(
                Vnode{
                    v_type: vtype,
                    v_ops: Some(Arc::new(devfs_vnops)),
                    v_data: Some(Mutex::new(Box::new(v_data))),
                    ..Default::default()
                });
            let dvnode: Weak<Vnode> = Arc::downgrade(&odvnode);
            self.vnodes.insert(inode, odvnode);
            let mut vcache = getmutvcache().entries.lock();
            vcache.insert((0, inode), dvnode);
            drop(vcache);
            if disk.is_ok() {
                if let Some(partition_table) = disk.unwrap().partition_table {
                    core::mem::forget(&partition_table);
                    for i in 0..partition_table.partitions.len() {
                        let mut dps = s.clone();
                        let _ = write!(dps, "s{}", i);
                        let dpinode = alloc_inode();
                        self.devices.push(DevfsEntry{ name: dps, device_id:  dev_id, inode: dpinode});
                        let dp_v_data: devfs_v_data = devfs_v_data{ device: Arc::new(DeviceNode::Block(Arc::new(Mutex::new(Box::new(partition_table.partitions[i].clone()))))) };
                        let odpvnode: Arc<Vnode> = Arc::new(
                            Vnode{
                                v_type: vtype,
                                v_ops: Some(Arc::new(devfs_vnops)),
                                v_data: Some(Mutex::new(Box::new(dp_v_data))),
                                ..Default::default()
                            });
                        let dpvnode: Weak<Vnode> = Arc::downgrade(&odpvnode);
                        self.vnodes.insert(dpinode, odpvnode);
                        let mut vcache = getmutvcache().entries.lock();
                        vcache.insert((0, dpinode), dpvnode);
                    }
                }
            }
        }
    }
    pub fn remove_device(&mut self, id: u64) {
        self.devices.retain(|entry| {
            entry.device_id != id
        });
    }
}

#[allow(static_mut_refs)]
#[unsafe(no_mangle)]
pub extern "C" fn devfsinit() {
    unsafe { MNT_DEV.call_once(|| devfs::new()) };
    rootinit();
}

#[allow(static_mut_refs)]
#[unsafe(no_mangle)]
pub extern "C" fn mount_devfs() {
    let mut vnode: Vnode = Vnode { v_type: VnodeType::VNone, v_ops: Some(Arc::new(devfs_vnops)), ..Default::default()};
    let m_ops = Some(Arc::new(devfs_vfsops));
    let mut root: &mut Mount = getroot();
    root.m_ops = m_ops.map(|ops| ops as Arc<dyn VfsOps>);
    let odvvnode = Arc::new(vnode);
    root.m_vnodecovered = Some(odvvnode.clone());
    unsafe { MNT_DEV_VNODE.call_once(|| Arc::clone(&odvvnode)) };
}

#[allow(static_mut_refs)]
pub fn getdevfs() -> &'static mut devfs {
    unsafe { MNT_DEV.get_mut().expect("devfs not initialized") }
}

#[allow(static_mut_refs)]
pub fn getdevvnode() -> &'static mut Arc<Vnode> {
    unsafe { MNT_DEV_VNODE.get_mut().expect("devfs not initialized") }
}

struct devfs_vfsops;

impl VfsOps for devfs_vfsops {
    fn root(
        &self,
        mount: &Mount,
    ) -> Result<VnodeRef, errno> {
        Ok(Arc::clone(getdevvnode()))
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
    
    fn readdir(
        &self,
        vnode: &Vnode,
    ) -> Result<Vec<dirent>, errno> {
        let mut dirents: Vec<dirent> = Vec::new();
        let devfs: &mut devfs = getdevfs();
        
        for i in (0..devfs.devices.len()) {
            let dvent = &devfs.devices[i];
            let dvvnode = devfs.vnodes.get(&dvent.inode);
            let dirent: dirent = dirent{
                d_fileno: dvent.inode as usize,
                d_type: dvvnode.unwrap().v_type,
                d_name: dvent.name.clone(),
                ..Default::default()
                };
            dirents.push(dirent);
        }
        Ok(dirents)
    }
}
