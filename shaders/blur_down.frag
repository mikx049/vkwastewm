#version 450

layout(binding = 0) uniform sampler2D tex;
layout(push_constant) uniform Push {
    vec4 uv_rect;
    vec2 halfpixel;
    float offset;
    float _pad;
} pc;

layout(location = 0) in vec2 in_uv;
layout(location = 0) out vec4 out_color;

void main() {
    vec2 uv = in_uv;
    vec2 hp = pc.halfpixel * pc.offset;

    vec4 sum = texture(tex, uv) * 4.0;
    sum += texture(tex, uv - hp.xy);
    sum += texture(tex, uv + hp.xy);
    sum += texture(tex, uv + vec2(hp.x, -hp.y));
    sum += texture(tex, uv - vec2(hp.x, -hp.y));

    out_color = sum / 8.0;
}
