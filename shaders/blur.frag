#version 450

layout(binding = 0) uniform sampler2D bg_tex;

layout(push_constant) uniform BlurPush {
    vec4 rect;
    vec2 screen;
    float radius;
    float strength;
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

    float alpha = 1.0 - smoothstep(-0.75, 0.5, dist);
    if (alpha <= 0.001) {
        discard;
    }

    vec2 texel = pc.strength / pc.screen;
    vec4 sum = texture(bg_tex, in_uv) * 0.2;

    const float golden_angle = 2.39996323;
    for (int i = 1; i <= 16; i++) {
        float fi = float(i);
        float radius_step = sqrt(fi / 16.0);
        float theta = fi * golden_angle;
        vec2 offset = vec2(cos(theta), sin(theta)) * radius_step * texel;
        sum += texture(bg_tex, clamp(in_uv + offset, 0.001, 0.999)) * 0.05;
    }

    out_color = vec4(sum.rgb, alpha);
}
