use super::barrier::create_quad_pipeline;
use ash::vk;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WindowPushConstants {
    pub rect: [f32; 4],
    pub screen: [f32; 2],
    pub radius: f32,
    pub border_width: f32,
    pub border_color: [f32; 4],
}

pub struct WindowPipeline {
    pub desc_layout: vk::DescriptorSetLayout,
    pub layout: vk::PipelineLayout,
    pub pipeline: vk::Pipeline,
    pub sampler: vk::Sampler,
}

impl WindowPipeline {
    pub unsafe fn new(device: &ash::Device, color_format: vk::Format) -> Self {
        unsafe {
            let (desc_layout, layout, pipeline, sampler) = create_quad_pipeline(
                device,
                include_bytes!("../../shaders/window.vert.spv"),
                include_bytes!("../../shaders/window.frag.spv"),
                std::mem::size_of::<WindowPushConstants>() as u32,
                color_format,
            );
            Self { desc_layout, layout, pipeline, sampler }
        }
    }

    pub unsafe fn destroy(&self, device: &ash::Device) {
        unsafe {
            device.destroy_sampler(self.sampler, None);
            device.destroy_pipeline(self.pipeline, None);
            device.destroy_pipeline_layout(self.layout, None);
            device.destroy_descriptor_set_layout(self.desc_layout, None);
        }
    }
}
