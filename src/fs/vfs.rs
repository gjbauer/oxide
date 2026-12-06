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

mod devfs;

pub static mut cm_id: u64 = 0;
pub static mut root_mnt: Once<Mount> = Once::new();

pub fn mount_devfs(){
    todo!();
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
    ) -> Result<VnodeRef, errno>;

    fn read(
        &self,
        vnode: &Vnode,
        offset: u64,
        buf: &mut [u8],
        size: usize,
    ) -> Result<usize, errno>;

    fn write(
        &self,
        vnode: &Vnode,
        offset: u64,
        buf: &[u8],
        size: usize,
    ) -> Result<usize, errno>;

    fn getattr(
        &self,
        vnode: &Vnode,
    ) -> Result<VnodeAttr, errno>;
}

pub trait VfsOps {
    fn root(
        &self,
        mount: &Mount,
    ) -> Result<VnodeRef, errno>;

    fn vget(
        &self,
        mount: &Mount,
        inode: u64,
    ) -> Result<VnodeRef, errno>;

    fn sync(
        &self,
        mount: &Mount,
    ) -> Result<u64, errno>;

    fn unmount(
        &self,
        mount: &Mount,
    ) -> Result<u64, errno>;
}
