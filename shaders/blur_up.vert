#version 450

layout(push_constant) uniform Push {
    vec2 size;
    vec2 halfpixel;
    float offset;
    float radius;
    vec2 _pad;
} pc;

layout(location = 0) out vec2 out_uv;
layout(location = 1) out vec2 out_pixel_pos;

void main() {
    vec2 corners[4] = vec2[](vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 1.0));
    vec2 c = corners[gl_VertexIndex];
    out_uv = c;
    out_pixel_pos = (c - 0.5) * pc.size;
    gl_Position = vec4(c * 2.0 - 1.0, 0.0, 1.0);
}
