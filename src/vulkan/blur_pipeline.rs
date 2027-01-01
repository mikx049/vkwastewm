use super::barrier::create_quad_pipeline;
use ash::vk;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DownPushConstants {
    pub uv_rect: [f32; 4],
    pub halfpixel: [f32; 2],
    pub offset: f32,
    pub _pad: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpPushConstants {
    pub size: [f32; 2],
    pub halfpixel: [f32; 2],
    pub offset: f32,
    pub radius: f32,
    pub _pad: [f32; 2],
}

pub struct BlurPipeline {
    pub down_desc: vk::DescriptorSetLayout,
    pub down_layout: vk::PipelineLayout,
    pub down_pipe: vk::Pipeline,
    pub down_sampler: vk::Sampler,
    pub up_desc: vk::DescriptorSetLayout,
    pub up_layout: vk::PipelineLayout,
    pub up_pipe: vk::Pipeline,
    pub up_sampler: vk::Sampler,
}

impl BlurPipeline {
    pub unsafe fn new(device: &ash::Device, color_format: vk::Format) -> Self {
        unsafe {
            let (down_desc, down_layout, down_pipe, down_sampler) = create_quad_pipeline(
                device,
                include_bytes!("../../shaders/blur_down.vert.spv"),
                include_bytes!("../../shaders/blur_down.frag.spv"),
                std::mem::size_of::<DownPushConstants>() as u32,
                color_format,
            );
            let (up_desc, up_layout, up_pipe, up_sampler) = create_quad_pipeline(
                device,
                include_bytes!("../../shaders/blur_up.vert.spv"),
                include_bytes!("../../shaders/blur_up.frag.spv"),
                std::mem::size_of::<UpPushConstants>() as u32,
                color_format,
            );
            Self {
                down_desc,
                down_layout,
                down_pipe,
                down_sampler,
                up_desc,
                up_layout,
                up_pipe,
                up_sampler,
            }
        }
    }

    pub unsafe fn destroy(&self, device: &ash::Device) {
        unsafe {
            device.destroy_sampler(self.down_sampler, None);
            device.destroy_pipeline(self.down_pipe, None);
            device.destroy_pipeline_layout(self.down_layout, None);
            device.destroy_descriptor_set_layout(self.down_desc, None);
            device.destroy_sampler(self.up_sampler, None);
            device.destroy_pipeline(self.up_pipe, None);
            device.destroy_pipeline_layout(self.up_layout, None);
            device.destroy_descriptor_set_layout(self.up_desc, None);
        }
    }
}
