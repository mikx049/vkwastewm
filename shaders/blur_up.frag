#version 450

layout(binding = 0) uniform sampler2D tex;
layout(push_constant) uniform Push {
    vec2 size;
    vec2 halfpixel;
    float offset;
    float radius;
    vec2 _pad;
} pc;

layout(location = 0) in vec2 in_uv;
layout(location = 1) in vec2 in_pixel_pos;
layout(location = 0) out vec4 out_color;

float rounded_box_sdf(vec2 p, vec2 half_size, float r) {
    vec2 q = abs(p) - half_size + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 half_size = pc.size * 0.5;
    float r = min(pc.radius, min(half_size.x, half_size.y));
    float dist = rounded_box_sdf(in_pixel_pos, half_size, r);

    float alpha = 1.0 - smoothstep(-0.75, 0.5, dist);
    if (alpha <= 0.001) {
        discard;
    }

    vec2 uv = in_uv;
    vec2 hp = pc.halfpixel * pc.offset;

    vec4 sum = texture(tex, uv + vec2(-hp.x * 2.0, 0.0));
    sum += texture(tex, uv + vec2(-hp.x, hp.y)) * 2.0;
    sum += texture(tex, uv + vec2(0.0, hp.y * 2.0));
    sum += texture(tex, uv + vec2(hp.x, hp.y)) * 2.0;
    sum += texture(tex, uv + vec2(hp.x * 2.0, 0.0));
    sum += texture(tex, uv + vec2(hp.x, -hp.y)) * 2.0;
    sum += texture(tex, uv + vec2(0.0, -hp.y * 2.0));
    sum += texture(tex, uv + vec2(-hp.x, -hp.y)) * 2.0;

    out_color = vec4((sum / 12.0).rgb, alpha);
}
