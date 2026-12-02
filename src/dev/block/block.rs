pub struct Sector {
    pub data: [u8; 512],
}

impl Sector {
    pub fn new(data: [u8; 512]) -> Self {
        Self { data }
    }
}

pub trait BlockDevice {
    fn read(&mut self, offset: usize) -> Option<Sector>;
    fn write(&mut self, offset: usize, sector: &mut Sector);
    fn sector_count(&self) -> u64;
}
