use alloc::sync::Arc;
use alloc::boxed::Box;
use spin::Mutex;
use crate::BlockDevice;
use alloc::string::String;
use crate::Sector;
pub mod partition;
use crate::disk::partition::PartitionTable;
use crate::disk::partition::gpt::{ GptError, is_gpt };
use crate::errno::errno;
use crate::println;

pub type BlockDeviceRef =
    Arc<Mutex<Box<dyn BlockDevice + Send>>>;

pub struct Disk {
    pub name: String,
    pub device: BlockDeviceRef,
    pub partition_table: Option<PartitionTable>,
}

impl Disk {
    pub fn new(
        name: String,
        device: BlockDeviceRef,
    ) -> Result<Self, GptError> {
        let binding = Arc::clone(&device);
        let mut dev = binding.lock();
        
        match dev.read(1, 512) {
            Ok(sector) => {
                println!("Successfully read sector 1!");
                if is_gpt(&sector.data) {
                    let partition_table = PartitionTable::from_gpt(Arc::clone(&device))?;

                    Ok(Self {
                        name,
                        device,
                        partition_table: Some(partition_table),
                    })
                } else {
                    Ok(Self {
                        name,
                        device: device,
                        partition_table: None,
                    })
                }
            }
            Err(errno) => {
                println!("Failed to read sector 0!");
                Err(GptError::InvalidHeader)
            }
        }
    }
}

impl BlockDevice for Disk {
    fn read(&mut self, offset: usize, size: usize) -> Result<Sector, errno>
    {
        let mut dev = self.device.lock();
        dev.read(offset, size)
    }
    fn write(&mut self, offset: usize, size: usize, sector: &mut Sector) -> Result<(), errno>
    {
        let mut dev = self.device.lock();
        dev.write(offset, size, sector)
    }
    fn sector_count(&self) -> u64
    {
        let dev = self.device.lock();
        dev.sector_count()
    }
    fn sector_size(&self) -> u32 {
        let dev = self.device.lock();
        dev.sector_size()
    }
}
