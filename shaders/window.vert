#version 450

layout(push_constant) uniform Push {
    vec4 rect;
    vec2 screen;
    float radius;
    float border_width;
    vec4 border_color;
} pc;

layout(location = 0) out vec2 out_uv;
layout(location = 1) out vec2 out_pixel_pos;

void main() {
    vec2 corners[4] = vec2[](
        vec2(0.0, 0.0),
        vec2(1.0, 0.0),
        vec2(0.0, 1.0),
        vec2(1.0, 1.0)
    );

    vec2 c = corners[gl_VertexIndex];
    float bw = pc.border_width;

    vec2 outer_pos = pc.rect.xy - vec2(bw);
    vec2 outer_size = pc.rect.zw + vec2(bw * 2.0);
    vec2 pos = outer_pos + c * outer_size;

    out_pixel_pos = pos - (pc.rect.xy + pc.rect.zw * 0.5);

    out_uv = (pos - pc.rect.xy) / pc.rect.zw;

    vec2 ndc = (pos / pc.screen) * 2.0 - 1.0;
    gl_Position = vec4(ndc, 0.0, 1.0);
}
