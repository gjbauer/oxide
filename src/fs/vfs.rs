use alloc::boxed::Box;
use alloc::sync::{Arc, Weak};
use core::any::Any;
use alloc::collections::BTreeMap;
use spin::Mutex;
use core::sync::atomic::AtomicU32;
use core::result::Result;
use crate::errno::*;
use crate::BlockDevice;
use spin::Once;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};
use crate::vfs::errno::ENOSYS;
use alloc::string::String;

pub mod devfs;

static NEXT_MOUNT_ID: AtomicU64 = AtomicU64::new(0);

pub fn alloc_mount_id() -> u64 {
    NEXT_MOUNT_ID.fetch_add(1, Ordering::Relaxed)
}

pub const NAME_MAX: usize = 255;

pub struct d_name(pub [u8; NAME_MAX]);

impl Default for d_name {
    fn default() -> Self {
        Self([0; NAME_MAX])
    }
}

#[derive(Default)]
pub struct dirent {
    pub d_fileno: usize,
    pub d_type: VnodeType,
    pub d_name: String,
}

pub static mut CM_ID: u64 = 0;
pub static mut ROOT_MNT: Once<Mount> = Once::new();
pub static mut VCACHE: Once<VnodeCache> = Once::new();

#[allow(static_mut_refs)]
pub fn rootinit() {
    unsafe { ROOT_MNT.call_once(|| Mount::new()) };
    unsafe { VCACHE.call_once(|| VnodeCache{ entries: Mutex::new(BTreeMap::new()) }) };
}

#[allow(static_mut_refs)]
pub fn getroot() -> &'static mut Mount {
    unsafe { ROOT_MNT.get_mut().expect("devfs not initialized") }
}

#[allow(static_mut_refs)]
pub fn getmutvcache() -> &'static mut VnodeCache {
    unsafe { VCACHE.get_mut().expect("devfs not initialized") }
}

#[allow(static_mut_refs)]
pub fn getvcache() -> &'static VnodeCache {
    unsafe { VCACHE.get().expect("devfs not initialized") }
}

pub struct VnodeCache {
    entries: Mutex<
        BTreeMap<(u64, u64), Weak<Vnode>>
    >,
}

pub struct VnodeAttr {
    pub v_type: VnodeType,
    pub inode: u64,
    pub size: u64,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub nlink: u32,
    pub block_size: u32,
    pub blocks: u64,
}

#[derive(Default)]
pub struct Mount {
    pub m_id: u64,
    pub m_ops: Option<Arc<dyn VfsOps>>,
    pub m_device: Option<Arc<dyn BlockDevice>>,
    pub m_vnodecovered: Option<Arc<Vnode>>,
    pub m_data: Option<Mutex<Box<dyn Any>>>,
}

impl Mount {
    pub fn new() -> Self {
        unsafe {
            let m_id = alloc_mount_id();
            Self { m_id, ..Default::default() }
        }
    }
}

pub type VnodeRef = Arc<Vnode>;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum VnodeType {
    #[default] VNone,
    VReg,
    VDir,
    VBlk,
    VChr,
    VLnk,
    VSock,
    VFifo,
    VBad,
}

#[derive(Default)]
pub struct Vnode {
    pub v_type: VnodeType,
    pub v_id: u64,
    pub v_flags: AtomicU32,

    pub v_mount: Option<Weak<Mount>>,
    pub v_ops: Option<Arc<dyn VnodeOps>>,

    pub v_data: Option<Mutex<Box<dyn Any>>>,
}

pub trait VnodeOps {
    fn lookup(
        &self,
        vnode: &Vnode,
        name: &str,
    ) -> Result<VnodeRef, errno> {
        Err(ENOSYS)
    }

    fn read(
        &self,
        vnode: &Vnode,
        offset: u64,
        buf: &mut [u8],
        size: usize,
    ) -> Result<usize, errno> {
        Err(ENOSYS)
    }

    fn write(
        &self,
        vnode: &Vnode,
        offset: u64,
        buf: &[u8],
        size: usize,
    ) -> Result<usize, errno> {
        Err(ENOSYS)
    }

    fn getattr(
        &self,
        vnode: &Vnode,
    ) -> Result<VnodeAttr, errno> {
        Err(ENOSYS)
    }
    
    fn readdir(
        &self,
        vnode: &Vnode,
    ) -> Result<Vec<dirent>, errno> {
        Err(ENOSYS)
    }
}

pub trait VfsOps {
    fn root(
        &self,
        mount: &Mount,
    ) -> Result<VnodeRef, errno> {
        Err(ENOSYS)
    }

    fn vget(
        &self,
        mount: &Mount,
        inode: u64,
    ) -> Result<VnodeRef, errno> {
        Err(ENOSYS)
    }

    fn sync(
        &self,
        mount: &Mount,
    ) -> Result<u64, errno> {
        Err(ENOSYS)
    }

    fn unmount(
        &self,
        mount: &Mount,
    ) -> Result<u64, errno> {
        Err(ENOSYS)
    }
}
