use alloc::boxed::Box;
use crate::errno::errno;
use core::any::Any;

pub struct Sector {
    pub data: Box<[u8]>,
}

impl Sector {
    pub fn new(data: Box<[u8]>) -> Self {
        Self { data }
    }
}

pub trait BlockDevice: Any {
    fn read(&mut self, offset: usize, size: usize) -> Result<Sector, errno>;
    fn write(&mut self, offset: usize, size: usize, sector: &mut Sector) -> Result<(), errno>;
    fn sector_count(&self) -> u64;
    fn sector_size(&self) -> u32 {
        512
    }
}
