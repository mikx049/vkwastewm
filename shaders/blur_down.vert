#version 450

layout(push_constant) uniform Push {
    vec4 uv_rect;
    vec2 halfpixel;
    float offset;
    float _pad;
} pc;

layout(location = 0) out vec2 out_uv;

void main() {
    vec2 corners[4] = vec2[](vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 1.0));
    vec2 c = corners[gl_VertexIndex];
    out_uv = pc.uv_rect.xy + c * pc.uv_rect.zw;
    gl_Position = vec4(c * 2.0 - 1.0, 0.0, 1.0);
}
