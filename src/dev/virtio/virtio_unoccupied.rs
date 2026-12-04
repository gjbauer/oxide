use crate::virtio::*;

pub struct VIO_NON {
    dev_num: usize,
}

impl VIO_NON {
    pub fn new(dev_num: usize) -> Self {
        Self { dev_num }
    }
}

impl AsAny for VIO_NON {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

