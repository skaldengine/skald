// Oberfläche des Editors: Dreiecke von egui mit ihrer Textur. Farben sind sRGB-kodiert und mit Alpha multipliziert.
#include "common.slang"

struct Corner {
    float2 pos;
    float2 uv;
    uint color;
};
struct Push {
    Corner* corners;
    uint* order;
    float2 size; // Fenster in Punkten
    uint tex;
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float4 color: C;
    [[vk::location(1)]] float2 uv: UV;
};

[shader("vertex")]
V vs(uint i: SV_VertexID) {
    Corner c = pc.corners[pc.order[i]];
    V o;
    o.pos = float4(c.pos / pc.size * 2 - 1, 0, 1);
    o.color = float4((uint4(c.color) >> uint4(0, 8, 16, 24)) & 255) / 255.;
    o.uv = c.uv;
    return o;
}

[shader("fragment")]
float4 fs(V v): SV_Target { return v.color * T2[pc.tex].SampleLevel(S_LINEAR, v.uv, 0); }
