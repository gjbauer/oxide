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
use alloc::vec::Vec;

pub type BlockDeviceRef =
    Arc<Mutex<Box<dyn BlockDevice>>>;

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
        const SECTOR_SIZE: usize = 512;
        const GPT_SECTORS: usize = 33;
        const GPT_SIZE: usize = GPT_SECTORS * SECTOR_SIZE;

        let gpt_data = {
            let mut dev = device.lock();
            let mut data = Vec::with_capacity(GPT_SIZE);

            for lba in 1..=GPT_SECTORS {
                let sector = dev
                    .read(lba, SECTOR_SIZE)
                    .map_err(|_| GptError::InvalidHeader)?;

                data.extend_from_slice(&sector.data);
            }

            data
        }; // Device mutex is released here.

        println!("Successfully read {} bytes!", gpt_data.len());

        let partition_table = if is_gpt(&gpt_data[..SECTOR_SIZE]) {
            println!("Valid GPT signature found!");

            match PartitionTable::from_gpt(Arc::clone(&device)) {
                Ok(table) => Some(table),
                Err(err) => {
                    return Err(err);
                }
            }
        } else {
            None
        };

        Ok(Self {
            name,
            device,
            partition_table,
        })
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
