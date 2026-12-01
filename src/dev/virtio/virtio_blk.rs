use crate::virtio::*;
use crate::get_device_features;

pub struct VIO_BLK {
    dev_num: usize,
    features: u64,
}

impl VIO_BLK {
    pub fn new(dev_num: usize) -> Self {
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, STATUS_RESET);
        let mut status = STATUS_ACKNOWLEDGE;
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, status);
        status |= STATUS_DRIVER;
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, status);
        let features = get_device_features(dev_num);
        set_device_features(dev_num, VIRTIO_F_VERSION_1);
        status |= STATUS_FEATURES_OK;
        get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, status);
        let features_status = get().virtio_read((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG) & STATUS_FEATURES_OK;
        if features_status != 0 {
            println!("Features accepted!");
            /*status |= STATUS_DRIVER_OK;
            get().virtio_write((dev_num * VIRTIO_STRIDE) + VIRTIO_STATUS_REG, status);*/
        }
        println!("Features status = {}", features_status);
        Self { dev_num, features }
    }
}

impl IRQHandler for VIO_BLK {
    fn handle_interrupt(&self) {
        unsafe {
            let status = get().virtio_read((self.dev_num * VIRTIO_STRIDE) + VIRTIO_INTERRUPT_STATUS);

            get().virtio_write((self.dev_num * VIRTIO_STRIDE) + VIRTIO_INTERRUPT_ACK, status);

            if status & VIRTIO_IRQ_USED_BUFFER != 0 {
                // Process completed virtqueue requests.
            }

            if status & VIRTIO_IRQ_CONFIG_CHANGE != 0 {
                // Handle device configuration changes.
            }
        }
    }
}
