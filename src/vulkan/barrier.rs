use super::VulkanRenderer;
use ash::vk::{self, Handle};
use wlr_sys::*;

pub unsafe fn image_from_wlr_texture(tex: *mut wlr_texture) -> (vk::Image, vk::ImageLayout) {
    unsafe {
        let mut attribs: wlr_vk_image_attribs = std::mem::zeroed();
        wlr_vk_texture_get_image_attribs(tex, &mut attribs);
        (
            vk::Image::from_raw(attribs.image as u64),
            vk::ImageLayout::from_raw(attribs.layout.0 as i32),
        )
    }
}

pub unsafe fn create_view_2d(device: &ash::Device, image: vk::Image) -> vk::ImageView {
    unsafe {
        let range = vk::ImageSubresourceRange {
            aspect_mask: vk::ImageAspectFlags::COLOR,
            base_mip_level: 0,
            level_count: 1,
            base_array_layer: 0,
            layer_count: 1,
        };
        device
            .create_image_view(
                &vk::ImageViewCreateInfo::default()
                    .image(image)
                    .view_type(vk::ImageViewType::TYPE_2D)
                    .format(vk::Format::B8G8R8A8_UNORM)
                    .subresource_range(range),
                None,
            )
            .unwrap()
    }
}

pub unsafe fn create_quad_pipeline(
    device: &ash::Device,
    vert_bytes: &[u8],
    frag_bytes: &[u8],
    push_size: u32,
    color_format: vk::Format,
) -> (vk::DescriptorSetLayout, vk::PipelineLayout, vk::Pipeline, vk::Sampler) {
    unsafe {
        let vert_spv = ash::util::read_spv(&mut std::io::Cursor::new(vert_bytes)).unwrap();
        let frag_spv = ash::util::read_spv(&mut std::io::Cursor::new(frag_bytes)).unwrap();
        let vert_mod = device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&vert_spv), None).unwrap();
        let frag_mod = device.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&frag_spv), None).unwrap();

        let binding = vk::DescriptorSetLayoutBinding::default()
            .binding(0)
            .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(1)
            .stage_flags(vk::ShaderStageFlags::FRAGMENT);
        let desc_layout = device.create_descriptor_set_layout(&vk::DescriptorSetLayoutCreateInfo::default().bindings(std::slice::from_ref(&binding)), None).unwrap();

        let push_range = vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT)
            .offset(0)
            .size(push_size);
        let layout = device.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default().set_layouts(std::slice::from_ref(&desc_layout)).push_constant_ranges(std::slice::from_ref(&push_range)), None).unwrap();

        let stages = [
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::VERTEX).module(vert_mod).name(c"main"),
            vk::PipelineShaderStageCreateInfo::default().stage(vk::ShaderStageFlags::FRAGMENT).module(frag_mod).name(c"main"),
        ];
        let v_input = vk::PipelineVertexInputStateCreateInfo::default();
        let ia = vk::PipelineInputAssemblyStateCreateInfo::default().topology(vk::PrimitiveTopology::TRIANGLE_STRIP);
        let vp = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
        let rast = vk::PipelineRasterizationStateCreateInfo::default().polygon_mode(vk::PolygonMode::FILL).cull_mode(vk::CullModeFlags::NONE).line_width(1.0);
        let ms = vk::PipelineMultisampleStateCreateInfo::default().rasterization_samples(vk::SampleCountFlags::TYPE_1);
        let blend_att = vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .alpha_blend_op(vk::BlendOp::ADD)
            .color_write_mask(vk::ColorComponentFlags::RGBA);
        let cb = vk::PipelineColorBlendStateCreateInfo::default().attachments(std::slice::from_ref(&blend_att));
        let dyn_states = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
        let ds = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dyn_states);

        let formats = [color_format];
        let mut rendering = vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&formats);
        let info = vk::GraphicsPipelineCreateInfo::default()
            .stages(&stages)
            .vertex_input_state(&v_input)
            .input_assembly_state(&ia)
            .viewport_state(&vp)
            .rasterization_state(&rast)
            .multisample_state(&ms)
            .color_blend_state(&cb)
            .dynamic_state(&ds)
            .layout(layout)
            .push_next(&mut rendering);

        let pipeline = device.create_graphics_pipelines(vk::PipelineCache::null(), std::slice::from_ref(&info), None).unwrap()[0];
        device.destroy_shader_module(vert_mod, None);
        device.destroy_shader_module(frag_mod, None);

        let sampler = device.create_sampler(&vk::SamplerCreateInfo::default().mag_filter(vk::Filter::LINEAR).min_filter(vk::Filter::LINEAR).address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE).address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE), None).unwrap();
        (desc_layout, layout, pipeline, sampler)
    }
}

pub unsafe fn transition_layout(device: &ash::Device, cmd: vk::CommandBuffer, image: vk::Image, old: vk::ImageLayout, new: vk::ImageLayout) {
    unsafe {
        let range = vk::ImageSubresourceRange { aspect_mask: vk::ImageAspectFlags::COLOR, base_mip_level: 0, level_count: 1, base_array_layer: 0, layer_count: 1 };
        let barrier = vk::ImageMemoryBarrier::default()
            .old_layout(old)
            .new_layout(new)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(image)
            .subresource_range(range)
            .src_access_mask(vk::AccessFlags::MEMORY_WRITE)
            .dst_access_mask(vk::AccessFlags::MEMORY_READ | vk::AccessFlags::COLOR_ATTACHMENT_WRITE);

        device.cmd_pipeline_barrier(cmd, vk::PipelineStageFlags::ALL_COMMANDS, vk::PipelineStageFlags::ALL_COMMANDS, vk::DependencyFlags::empty(), &[], &[], &[barrier]);
    }
}

pub unsafe fn run_quad_pass<T: Copy>(vk: &VulkanRenderer, src_tex: *mut wlr_texture, out_w: i32, out_h: i32, pipeline: vk::Pipeline, layout: vk::PipelineLayout, sampler: vk::Sampler, push_data: &T) -> Option<(*mut wlr_texture, *mut wlr_buffer)> {
    unsafe {
        if src_tex.is_null() || vk.allocator.is_null() {
            return None;
        }
        let formats = wlr_renderer_get_texture_formats(vk.wlr_renderer, wlr_buffer_cap::WLR_BUFFER_CAP_DMABUF.0);
        let fmt = wlr_drm_format_set_get(formats, 0x34325241);
        if fmt.is_null() {
            return None;
        }
        let buf = wlr_allocator_create_buffer(vk.allocator, out_w, out_h, fmt);
        if buf.is_null() {
            return None;
        }
        let dst_tex = wlr_texture_from_buffer(vk.wlr_renderer, buf);
        if dst_tex.is_null() {
            wlr_buffer_drop(buf);
            return None;
        }

        let (dst_img, orig_layout) = image_from_wlr_texture(dst_tex);
        let (src_img, _) = image_from_wlr_texture(src_tex);
        let dst_view = create_view_2d(&vk.device, dst_img);
        let src_view = create_view_2d(&vk.device, src_img);

        let img_info = vk::DescriptorImageInfo::default().image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL).image_view(src_view).sampler(sampler);
        let write = vk::WriteDescriptorSet::default().dst_set(vk.desc_set).dst_binding(0).descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER).image_info(std::slice::from_ref(&img_info));
        vk.device.update_descriptor_sets(&[write], &[]);

        vk.submit_immediate(|dev, cmd| {
            transition_layout(dev, cmd, dst_img, orig_layout, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL);

            let att = vk::RenderingAttachmentInfo::default()
                .image_view(dst_view)
                .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .load_op(vk::AttachmentLoadOp::CLEAR)
                .clear_value(vk::ClearValue { color: vk::ClearColorValue { float32: [0.0, 0.0, 0.0, 0.0] } })
                .store_op(vk::AttachmentStoreOp::STORE);
            let area = vk::Rect2D { offset: vk::Offset2D { x: 0, y: 0 }, extent: vk::Extent2D { width: out_w as u32, height: out_h as u32 } };
            let r_info = vk::RenderingInfo::default().render_area(area).layer_count(1).color_attachments(std::slice::from_ref(&att));

            dev.cmd_begin_rendering(cmd, &r_info);
            dev.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, pipeline);
            dev.cmd_set_viewport(cmd, 0, &[vk::Viewport { x: 0.0, y: 0.0, width: out_w as f32, height: out_h as f32, min_depth: 0.0, max_depth: 1.0 }]);
            dev.cmd_set_scissor(cmd, 0, &[area]);
            dev.cmd_bind_descriptor_sets(cmd, vk::PipelineBindPoint::GRAPHICS, layout, 0, &[vk.desc_set], &[]);

            let bytes = std::slice::from_raw_parts(push_data as *const _ as *const u8, std::mem::size_of::<T>());
            dev.cmd_push_constants(cmd, layout, vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT, 0, bytes);
            dev.cmd_draw(cmd, 4, 1, 0, 0);
            dev.cmd_end_rendering(cmd);

            transition_layout(dev, cmd, dst_img, vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL, orig_layout);
        });

        vk.device.destroy_image_view(src_view, None);
        vk.device.destroy_image_view(dst_view, None);
        Some((dst_tex, buf))
    }
}
