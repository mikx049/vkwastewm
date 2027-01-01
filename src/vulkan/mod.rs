pub mod barrier;
pub mod blur_pipeline;
pub mod draw;
pub mod pipeline;

use ash::vk::{self, Handle};
use blur_pipeline::BlurPipeline;
use pipeline::WindowPipeline;
use wlr_sys::*;

pub struct VulkanRenderer {
    pub wlr_renderer: *mut wlr_renderer,
    pub allocator: *mut wlr_allocator,
    pub entry: ash::Entry,
    pub instance: ash::Instance,
    pub device: ash::Device,
    pub queue: vk::Queue,
    pub cmd_pool: vk::CommandPool,
    pub cmd_buf: vk::CommandBuffer,
    pub desc_pool: vk::DescriptorPool,
    pub desc_set: vk::DescriptorSet,
    pub win_pipeline: WindowPipeline,
    pub blur_pipeline: BlurPipeline,
    pub fence: vk::Fence,
}

impl VulkanRenderer {
    pub unsafe fn new(backend: *mut wlr_backend, display: *mut wl_display) -> Self {
        unsafe {
            let wlr_renderer = wlr_vk_renderer_create_with_drm_fd(wlr_backend_get_drm_fd(backend));
            wlr_renderer_init_wl_display(wlr_renderer, display);

            let raw_inst = vk::Instance::from_raw(wlr_vk_renderer_get_instance(wlr_renderer) as u64);
            let raw_dev = vk::Device::from_raw(wlr_vk_renderer_get_device(wlr_renderer) as u64);
            let q_fam = wlr_vk_renderer_get_queue_family(wlr_renderer);

            let entry = ash::Entry::load().unwrap();
            let instance = ash::Instance::load(entry.static_fn(), raw_inst);
            let device = ash::Device::load(instance.fp_v1_0(), raw_dev);
            let queue = device.get_device_queue(q_fam, 0);

            let cmd_pool = device
                .create_command_pool(
                    &vk::CommandPoolCreateInfo::default()
                        .queue_family_index(q_fam)
                        .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                    None,
                )
                .unwrap();
            let cmd_buf = device
                .allocate_command_buffers(
                    &vk::CommandBufferAllocateInfo::default()
                        .command_pool(cmd_pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(1),
                )
                .unwrap()[0];

            let win_pipeline = WindowPipeline::new(&device, vk::Format::B8G8R8A8_UNORM);
            let blur_pipeline = BlurPipeline::new(&device, vk::Format::B8G8R8A8_UNORM);

            let pool_size = vk::DescriptorPoolSize::default()
                .ty(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .descriptor_count(8);
            let desc_pool = device
                .create_descriptor_pool(
                    &vk::DescriptorPoolCreateInfo::default()
                        .pool_sizes(&[pool_size])
                        .max_sets(8),
                    None,
                )
                .unwrap();
            let desc_set = device
                .allocate_descriptor_sets(
                    &vk::DescriptorSetAllocateInfo::default()
                        .descriptor_pool(desc_pool)
                        .set_layouts(&[win_pipeline.desc_layout]),
                )
                .unwrap()[0];
            let fence = device
                .create_fence(
                    &vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED),
                    None,
                )
                .unwrap();

            Self {
                wlr_renderer,
                allocator: std::ptr::null_mut(),
                entry,
                instance,
                device,
                queue,
                cmd_pool,
                cmd_buf,
                desc_pool,
                desc_set,
                win_pipeline,
                blur_pipeline,
                fence,
            }
        }
    }

    pub unsafe fn submit_immediate<F: FnOnce(&ash::Device, vk::CommandBuffer)>(&self, record: F) {
        unsafe {
            self.device.wait_for_fences(&[self.fence], true, u64::MAX).unwrap();
            self.device.reset_fences(&[self.fence]).unwrap();
            self.device
                .reset_command_buffer(self.cmd_buf, vk::CommandBufferResetFlags::empty())
                .unwrap();
            self.device
                .begin_command_buffer(
                    self.cmd_buf,
                    &vk::CommandBufferBeginInfo::default()
                        .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
                )
                .unwrap();
            record(&self.device, self.cmd_buf);
            self.device.end_command_buffer(self.cmd_buf).unwrap();

            let submit = vk::SubmitInfo::default().command_buffers(std::slice::from_ref(&self.cmd_buf));
            self.device.queue_submit(self.queue, &[submit], self.fence).unwrap();
            self.device.wait_for_fences(&[self.fence], true, u64::MAX).unwrap();
        }
    }
}

impl Drop for VulkanRenderer {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            self.blur_pipeline.destroy(&self.device);
            self.win_pipeline.destroy(&self.device);
            self.device.destroy_descriptor_pool(self.desc_pool, None);
            self.device.destroy_fence(self.fence, None);
            self.device.destroy_command_pool(self.cmd_pool, None);
        }
    }
}
