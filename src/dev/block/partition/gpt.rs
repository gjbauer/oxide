use alloc::vec;
use alloc::vec::Vec;
use alloc::string::String;
use alloc::sync::Arc;

use core::fmt;

use gpt_disk_io::{BlockIo, Disk as GptDisk, DiskError};
use gpt_disk_types::{BlockSize, Lba, GptPartitionEntry, GptHeaderRevision};

use alloc::string::ToString;

use crate::disk::BlockDeviceRef;
use crate::errno::errno;

use super::{
    PartitionInfo,
    PartitionTable,
    PartitionScheme,
    PartitionType,
    Partition
};

pub const GPT_SIGNATURE: &[u8; 8] = b"EFI PART";

pub fn is_gpt(sector: &[u8]) -> bool {
    sector.starts_with(b"EFI PART")
}

#[derive(Debug)]
pub enum GptIoError {
    Device(errno),
    InvalidBuffer,
    InvalidBlockSize,
    OutOfBounds,
    ReadOnly,
    ShortRead,
}

impl fmt::Display for GptIoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug)]
pub enum GptError {
    Io(GptIoError),
    Disk(DiskError<GptIoError>),
    InvalidSignature,
    InvalidHeader,
    InvalidHeaderChecksum,
    InvalidEntryArray,
    InvalidEntryArrayChecksum,
    InvalidPartition,
    OverlappingPartitions,
    EntryArrayTooLarge,
}

impl From<GptIoError> for GptError {
    fn from(error: GptIoError) -> Self {
        Self::Io(error)
    }
}

pub struct GptBlockIo {
    device: BlockDeviceRef,
    block_size: BlockSize,
}

impl GptBlockIo {
    pub fn new(
        device: BlockDeviceRef,
    ) -> Result<Self, GptIoError> {
        let size = device.lock().sector_size();

        let block_size = match size {
            512 => BlockSize::BS_512,
            4096 => BlockSize::BS_4096,
            _ => return Err(GptIoError::InvalidBlockSize),
        };

        Ok(Self {
            device,
            block_size,
        })
    }
}

impl BlockIo for GptBlockIo {
    type Error = GptIoError;

    fn block_size(&self) -> BlockSize {
        self.block_size
    }

    fn num_blocks(&mut self) -> Result<u64, Self::Error> {
        Ok(self.device.lock().sector_count())
    }

    fn read_blocks(
        &mut self,
        start_lba: Lba,
        dst: &mut [u8],
    ) -> Result<(), Self::Error> {
        let block_size = self.block_size
            .to_usize()
            .ok_or(GptIoError::InvalidBlockSize)?;

        if dst.len() % block_size != 0 {
            return Err(GptIoError::InvalidBuffer);
        }

        let start = start_lba.0;
        let count = (dst.len() / block_size) as u64;

        let mut device = self.device.lock();

        let end = start.checked_add(count)
            .ok_or(GptIoError::OutOfBounds)?;

        if end > device.sector_count() {
            return Err(GptIoError::OutOfBounds);
        }

        // Read one logical block at a time.
        for (index, buffer) in
            dst.chunks_exact_mut(block_size).enumerate()
        {
            let lba = usize::try_from(start + index as u64)
                .map_err(|_| GptIoError::OutOfBounds)?;

            let sector = device
                .read(lba, block_size)
                .map_err(GptIoError::Device)?;

            if sector.data.len() != block_size {
                return Err(GptIoError::ShortRead);
            }

            buffer.copy_from_slice(&sector.data);
        }

        Ok(())
    }

    fn write_blocks(
        &mut self,
        _start_lba: Lba,
        _src: &[u8],
    ) -> Result<(), Self::Error> {
        Err(GptIoError::ReadOnly)
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl From<DiskError<GptIoError>> for GptError {
    fn from(error: DiskError<GptIoError>) -> Self {
        Self::Disk(error)
    }
}

impl PartitionInfo {
    pub fn from_gpt(
        index: u32,
        entry: &GptPartitionEntry,
    ) -> Option<Self> {
        if !entry.is_used() {
            return None;
        }

        let start_lba = entry.starting_lba.to_u64();
        let end_lba = entry.ending_lba.to_u64();

        let sector_count = end_lba
            .checked_sub(start_lba)?
            .checked_add(1)?;

        let name = entry.name.to_string();

        Some(Self {
            index,
            start_lba,
            sector_count,

            partition_type: PartitionType::Gpt(
                entry.partition_type_guid.0.to_bytes()
            ),

            uuid: Some(
                entry.unique_partition_guid.to_bytes()
            ),

            name: if name.is_empty() {
                None
            } else {
                Some(name)
            },

            attributes: entry.attributes.0.to_u64(),
        })
    }
}

impl PartitionTable {
    pub fn from_gpt(
        device: BlockDeviceRef,
    ) -> Result<Self, GptError> {
        let io = GptBlockIo::new(device.clone())?;
        let block_size = io.block_size();

        let block_bytes = block_size
            .to_usize()
            .ok_or(GptError::InvalidHeader)?;

        let mut io = io;
        let disk_blocks = io.num_blocks()?;

        let mut disk = GptDisk::new(io)?;
        let mut block_buf = vec![0u8; block_bytes];

        // Read the primary GPT header.
        let header = disk.read_primary_gpt_header(
            &mut block_buf
        )?;

        if !header.is_signature_valid() {
            return Err(GptError::InvalidSignature);
        }

        if header.revision != GptHeaderRevision::VERSION_1_0
            || header.header_size.to_u32() != 92
            || header.reserved.to_u32() != 0
        {
            return Err(GptError::InvalidHeader);
        }

        if header.calculate_header_crc32()
            != header.header_crc32
        {
            return Err(GptError::InvalidHeaderChecksum);
        }

        let first_usable =
            header.first_usable_lba.to_u64();

        let last_usable =
            header.last_usable_lba.to_u64();

        if disk_blocks < 3
            || header.my_lba.to_u64() != 1
            || header.alternate_lba.to_u64() != disk_blocks - 1
            || first_usable < 2
            || first_usable > last_usable
            || last_usable >= disk_blocks - 1
        {
            return Err(GptError::InvalidHeader);
        }

        // Validate the entry array size before allocating.
        let entry_count =
            header.number_of_partition_entries.to_u32();

        let entry_size =
            header.size_of_partition_entry.to_u32();

        if entry_count == 0
            || entry_size < 128
            || !entry_size.is_power_of_two()
        {
            return Err(GptError::InvalidEntryArray);
        }

        let array_bytes =
            u64::from(entry_count) * u64::from(entry_size);

        // Limit kernel memory usage for malformed disks.
        const MAX_ARRAY_BYTES: u64 = 16 * 1024 * 1024;

        if array_bytes > MAX_ARRAY_BYTES {
            return Err(GptError::EntryArrayTooLarge);
        }

        let array_blocks =
            array_bytes.div_ceil(block_bytes as u64);

        let array_start =
            header.partition_entry_lba.to_u64();

        let array_end = array_start
            .checked_add(array_blocks)
            .ok_or(GptError::InvalidEntryArray)?;

        if array_start < 2 || array_end > first_usable {
            return Err(GptError::InvalidEntryArray);
        }

        // Obtain the partition entry array layout.
        let layout = header
            .get_partition_entry_array_layout()
            .map_err(|_| GptError::InvalidEntryArray)?;

        let storage_size = layout
            .num_bytes_rounded_to_block_as_usize(block_size)
            .ok_or(GptError::InvalidEntryArray)?;

        let mut storage = vec![0u8; storage_size];

        // Read the complete partition entry array.
        let entries = disk.read_gpt_partition_entry_array(
            layout,
            &mut storage,
        )?;

        if entries.calculate_crc32()
            != header.partition_entry_array_crc32
        {
            return Err(GptError::InvalidEntryArrayChecksum);
        }

        let mut partitions = Vec::new();

        for index in 0..entry_count {
            let entry = entries
                .get_partition_entry(index)
                .ok_or(GptError::InvalidEntryArray)?;

            if !entry.is_used() {
                continue;
            }

            let start = entry.starting_lba.to_u64();
            let end = entry.ending_lba.to_u64();

            if start < first_usable
                || end > last_usable
                || end < start
            {
                return Err(GptError::InvalidPartition);
            }

            let info = PartitionInfo::from_gpt(
                index + 1,
                entry,
            ).ok_or(GptError::InvalidPartition)?;

            partitions.push(Partition {
                parent: Arc::clone(&device),
                info});
        }

        // Verify that partitions do not overlap.
        partitions.sort_unstable_by_key(|p| p.info.start_lba);

        for pair in partitions.windows(2) {
            let previous_end =
                pair[0].info.start_lba + pair[0].info.sector_count;

            if previous_end > pair[1].info.start_lba {
                return Err(GptError::OverlappingPartitions);
            }
        }

        // Restore the original GPT partition ordering.
        partitions.sort_unstable_by_key(|p| p.info.index);

        Ok(Self {
            scheme: PartitionScheme::Gpt,
            disk_uuid: Some(header.disk_guid.to_bytes()),
            partitions,
        })
    }
}
