#include "common.slang"

struct Corner {
    float4 pos;
    float4 color;
    float4 uv;
};
struct Push {
    Corner* vertices;
    uint tex;
    uint pad;
};
[[vk::push_constant]] Push pc;

struct V {
    float4 pos: SV_Position;
    [[vk::location(0)]] float4 color: C;
    [[vk::location(1)]] float4 uv: UV;
};

[shader("vertex")]
V vs(uint i: SV_VertexID) {
    Corner c = pc.vertices[i];
    V o;
    o.pos = c.pos;
    o.color = c.color;
    o.uv = c.uv;
    return o;
}

[shader("fragment")]
float4 fs_color(V v): SV_Target { return v.color; }

[shader("fragment")]
float4 fs_letter(V v): SV_Target {
    float d = T2[pc.tex].SampleLevel(S_LINEAR, v.uv.xy, 0).r;
    return v.color * smoothstep(v.uv.z - v.uv.w, v.uv.z + v.uv.w, d);
}

[shader("fragment")]
float4 fs_picture(V v): SV_Target {
    float4 c = T2[pc.tex].SampleLevel(S_LINEAR, v.uv.xy, 0);
    return v.color * float4(c.rgb * c.a, c.a);
}
