#version 450

layout(binding = 0) uniform sampler2D win_tex;

layout(push_constant) uniform Push {
    vec4 rect;
    vec2 screen;
    float radius;
    float border_width;
    vec4 border_color;
} pc;

layout(location = 0) in vec2 in_uv;
layout(location = 1) in vec2 in_pixel_pos;

layout(location = 0) out vec4 out_color;

float rounded_box_sdf(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - half_size + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 half_size = pc.rect.zw * 0.5;
    float r = min(pc.radius, min(half_size.x, half_size.y));

    float dist = rounded_box_sdf(in_pixel_pos, half_size, r);

    float outer_alpha = 1.0 - smoothstep(pc.border_width - 0.75, pc.border_width + 0.5, dist);
    if (outer_alpha <= 0.001) {
        discard;
    }

    float border_mix = smoothstep(-0.75, 0.5, dist);

    vec4 tex_color = texture(win_tex, clamp(in_uv, 0.0, 1.0));
    vec4 final_color = mix(tex_color, pc.border_color, border_mix);
    final_color.a *= outer_alpha;

    out_color = final_color;
}
