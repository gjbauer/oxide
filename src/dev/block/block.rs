use alloc::boxed::Box;

pub struct Sector {
    pub data: Box<[u8]>,
}

impl Sector {
    pub fn new(data: Box<[u8]>) -> Self {
        Self { data }
    }
}

pub trait BlockDevice {
    fn read(&mut self, offset: usize, size: usize) -> Option<Sector>;
    fn write(&mut self, offset: usize, size: usize, sector: &mut Sector);
    fn sector_count(&self) -> u64;
}
