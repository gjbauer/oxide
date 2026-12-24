use alloc::string::String;
use alloc::vec::Vec;
use crate::errno::errno;
use crate::Sector;
use crate::disk::BlockDeviceRef;
use crate::BlockDevice;
#[path = "partition/gpt.rs"]
pub mod gpt;

#[derive(Debug, Clone)]
pub enum PartitionType {
    Mbr(u8),
    Gpt([u8; 16]),
}

#[derive(Debug, Clone)]
pub struct PartitionInfo {
    pub index: u32,
    pub start_lba: u64,
    pub sector_count: u64,
    pub partition_type: PartitionType,
    pub uuid: Option<[u8; 16]>,
    pub name: Option<String>,
    pub attributes: u64,
}

#[derive(Debug, Clone, Copy)]
pub enum PartitionScheme {
    None,
    Mbr,
    Gpt,
}

pub struct PartitionTable {
    pub scheme: PartitionScheme,
    pub disk_uuid: Option<[u8; 16]>,
    pub partitions: Vec<Partition>,
}

#[derive(Clone)]
pub struct Partition {
    pub parent: BlockDeviceRef,
    pub info: PartitionInfo,
}

impl BlockDevice for Partition {
    fn read(
        &mut self,
        lba: usize,
        size: usize
    ) -> Result<Sector, errno> {
        let mut parent = self.parent.lock();
        let sector_size = parent.sector_size() as usize;

        if sector_size == 0 || size % sector_size != 0 {
            return Err(errno::EINVAL);
        }

        let count = (size / sector_size) as u64;

        let end = (lba as u64).checked_add(count)
            .ok_or(errno::EOOB)?;

        if end > self.info.sector_count {
            return Err(errno::EOOB);
        }

        let physical_lba = self.info.start_lba
            .checked_add(lba as u64)
            .ok_or(errno::EOOB)?;

        parent.read(physical_lba as usize, size)
    }
    
    fn write(
        &mut self,
        lba: usize,
        size: usize,
        sector: &mut Sector
    ) -> Result<(), errno> {
        let mut parent = self.parent.lock();
        let sector_size = parent.sector_size() as usize;

        if sector_size == 0 || sector.data.len() % sector_size != 0 {
            return Err(errno::EINVAL);
        }

        let count = (size / sector_size) as u64;

        let end = (lba as u64).checked_add(count)
            .ok_or(errno::EOOB)?;

        if end > self.info.sector_count {
            return Err(errno::EOOB);
        }

        let physical_lba = self.info.start_lba
            .checked_add(lba as u64)
            .ok_or(errno::EOOB)?;

        parent.write(physical_lba as usize, size, sector)
    }


    fn sector_count(&self) -> u64 {
        self.info.sector_count
    }

    fn sector_size(&self) -> u32 {
        self.parent.lock().sector_size()
    }
}
