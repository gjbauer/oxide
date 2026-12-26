use alloc::boxed::Box;
use alloc::sync::Arc;
use spin::Mutex;

use crate::block::{
    BlockDevice as KernelBlockDevice,
    Sector,
};

use crate::errno::errno;
use block_device::BlockDevice as Fat32BlockDevice;

pub struct Fat32Adapter {
    device: Arc<Mutex<Box<dyn KernelBlockDevice>>>,
}

#[derive(Debug)]
pub enum Fat32Error {
    Device(errno),
    InvalidBufferSize,
    InvalidSectorSize,
    OutOfBounds,
    Overflow,
    ShortRead,
}

impl Fat32Adapter {
    pub fn new(
        device: Arc<Mutex<Box<dyn KernelBlockDevice>>>,
    ) -> Self {
        Self { device }
    }

    fn validate_request(
        device: &dyn KernelBlockDevice,
        address: usize,
        number_of_blocks: usize,
        buffer_size: usize,
    ) -> Result<usize, Fat32Error> {
        let sector_size = device.sector_size() as usize;

        if sector_size == 0 {
            return Err(Fat32Error::InvalidSectorSize);
        }

        let size = number_of_blocks
            .checked_mul(sector_size)
            .ok_or(Fat32Error::Overflow)?;

        if buffer_size != size {
            return Err(Fat32Error::InvalidBufferSize);
        }

        let end = address
            .checked_add(number_of_blocks)
            .ok_or(Fat32Error::Overflow)?;

        if end as u64 > device.sector_count() {
            return Err(Fat32Error::OutOfBounds);
        }

        Ok(size)
    }
}

impl Fat32BlockDevice for Fat32Adapter {
    type Error = Fat32Error;

    fn read(
        &self,
        buf: &mut [u8],
        address: usize,
        number_of_blocks: usize,
    ) -> Result<(), Self::Error> {
        let mut device = self.device.lock();

        let size = Self::validate_request(
            device.as_ref(),
            address,
            number_of_blocks,
            buf.len(),
        )?;

        if size == 0 {
            return Ok(());
        }

        let sector = device
            .read(address, size)
            .map_err(Fat32Error::Device)?;

        if sector.data.len() != size {
            return Err(Fat32Error::ShortRead);
        }

        buf.copy_from_slice(&sector.data);

        Ok(())
    }

    fn write(
        &self,
        buf: &[u8],
        address: usize,
        number_of_blocks: usize,
    ) -> Result<(), Self::Error> {
        let mut device = self.device.lock();

        let size = Self::validate_request(
            device.as_ref(),
            address,
            number_of_blocks,
            buf.len(),
        )?;

        if size == 0 {
            return Ok(());
        }

        let mut sector = Sector::new(Box::from(buf));

        device
            .write(address, size, &mut sector)
            .map_err(Fat32Error::Device)
    }
}
