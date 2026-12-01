use crate::virtio::*;

pub struct VIO_NON {
    dev_num: usize,
}

impl VIO_NON {
    pub fn new(dev_num: usize) -> Self {
        Self { dev_num }
    }
}

impl IRQHandler for VIO_NON {
    fn handle_interrupt(&self) {
        return;
    }
}

