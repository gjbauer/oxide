use crate::virtio::*;

pub struct VIO_NON {
    dev_num: usize,
}

impl VIO_NON {
    pub fn new(dev_num: usize) -> Self {
        Self { dev_num }
    }
}
