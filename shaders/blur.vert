#version 450

layout(push_constant) uniform BlurPush {
    vec4 rect;
    vec2 screen;
    float radius;
    float strength;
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
    vec2 pos = pc.rect.xy + c * pc.rect.zw;

    out_pixel_pos = pos - (pc.rect.xy + pc.rect.zw * 0.5);
    out_uv = pos / pc.screen;

    vec2 ndc = (pos / pc.screen) * 2.0 - 1.0;
    gl_Position = vec4(ndc, 0.0, 1.0);
}
