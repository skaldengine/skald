// Ein Bild zwischen zwei gezeichneten: Jeder Bildpunkt wandert den halben Weg zurück. Aufbau nach der Idee von
// FSR 3 (Bewegung zur Mitte hin verstreuen, Lücken aus der Umgebung füllen, beide Bilder nach Sichtbarkeit mischen).
#include "bicubic.slang"

struct Push {
    Frame* f;
    uint* field;       // je Bildpunkt der Renderauflösung: vorderster Treffer und woher er kam
    uint depth, motion, old_depth, before, now, pyramid;
    uint dst, level;
    uint blind;        // 1 = die alte Tiefe hat eine andere Auflösung
};
[[vk::push_constant]] Push pc;

/// Nah zählt mehr. 1 = Himmel, 4095 = direkt vor der Kamera
uint priority(float z) { return z <= 0 ? 1 : uint(clamp(4095 + log2(z) * 200, 2, 4095)); }

/// Jeder Punkt des neuen Bildes auf halbem Weg ins alte. Es gewinnt, was näher ist
[shader("compute")] [numthreads(8, 8, 1)]
void fg_scatter(uint3 id: SV_DispatchThreadID) {
    int2 size = int2(pc.f->res), p = int2(id.xy);
    if (any(p >= size)) return;
    uint near = priority(T2[pc.depth].Load(int3(p, 0)).x);
    float2 at = float2(p) + .5 - pc.f->jitter + .5 * T2[pc.motion].Load(int3(p, 0)).xy * pc.f->res;
    int2 b = int2(floor(at - .5));
    float2 w = at - .5 - float2(b);
    for (int i = 0; i < 4; i++) {
        int2 o = int2(i & 1, i >> 1), q = b + o, way = q - p + 512;
        float2 k = lerp(1 - w, w, float2(o));
        if (k.x * k.y < .06 || any(q < 0) || any(q >= size) || any(way < 0) || any(way > 1023)) continue;
        InterlockedMax(pc.field[q.y * size.x + q.x], near << 20 | uint(way.x) << 10 | uint(way.y));
    }
}
/// Bewegung und Tiefe (1/m) an einer Stelle auf halbem Weg. w = 0: Lücke
float4 found(int2 q) {
    uint k = pc.field[q.y * int(pc.f->res.x) + q.x];
    if (k == 0) return 0;
    int2 from = q - (int2(k >> 10 & 1023, k & 1023) - 512);
    return float4(T2[pc.motion].Load(int3(from, 0)).xy, T2[pc.depth].Load(int3(from, 0)).x / pc.f->near, 1);
}
/// Mitteln, was hinten liegt: In einer Lücke kommt der Hintergrund zum Vorschein, nie das, was ihn verdeckt hat
float4 behind(float4 v[9], int n) {
    float far = 1e9;
    for (int i = 0; i < n; i++) if (v[i].w > .01) far = min(far, v[i].z);
    float4 s = 0;
    for (int i = 0; i < n; i++) if (v[i].w > .01 && v[i].z <= far * 1.4 + .002) s += v[i];
    return s.w > 0 ? float4(s.xyz / s.w, 1) : 0;
}
/// Stufen der Pyramide. 0 liest die Treffer, jede weitere die davor
[shader("compute")] [numthreads(8, 8, 1)]
void fg_fill(uint3 id: SV_DispatchThreadID) {
    uint2 size;
    RW[pc.dst].GetDimensions(size.x, size.y);
    if (any(id.xy >= size)) return;
    float4 v[9];
    if (pc.level == 0) {
        float2 step = pc.f->res / float2(size);
        for (int i = 0; i < 9; i++) {
            float2 at = (float2(id.xy) + (float2(i % 3, i / 3) + .5) / 3) * step;
            v[i] = found(min(int2(at), int2(pc.f->res) - 1));
        }
        RW[pc.dst][id.xy] = behind(v, 9);
    } else {
        uint2 last = max(size * 2, 1) - 1;
        for (int i = 0; i < 4; i++)
            v[i] = rw_load(pc.old_depth, min(id.xy * 2 + uint2(i & 1, i >> 1), last)); // dort steht die Stufe davor
        RW[pc.dst][id.xy] = behind(v, 4);
    }
}
bool inside(float2 uv) { return all(uv > 0) && all(uv < 1); }
/// Liegt an dieser Stelle etwas davor? near: Tiefe (1/m) dessen, was wir suchen
float open(uint depth, float2 uv, float near) {
    float4 z = T2[depth].GatherRed(S_POINT, uv) / pc.f->near;
    return min(min(z.x, z.y), min(z.z, z.w)) > near * 1.12 + .004 ? 0 : 1;
}

[shader("compute")] [numthreads(8, 8, 1)]
void fg_blend(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->out_res)) return;
    float2 uv = (float2(id.xy) + .5) / f->out_res;
    float4 m = found(min(int2(uv * f->res), int2(f->res) - 1));
    for (uint l = 0; m.w == 0 && l < 7; l++) {
        float4 s = T2[pc.pyramid].SampleLevel(S_POINT, uv, l);
        if (s.w > 0) m = s;
    }
    float2 a = uv + .5 * m.xy, b = uv - .5 * m.xy;
    float2 shift = f->jitter * f->res_inv;
    float wa = inside(a) ? 1 : 0, wb = inside(b) ? 1 : 0;
    if (pc.blind == 0) wa *= open(pc.old_depth, a, m.z);
    wb *= open(pc.depth, b + shift, m.z);
    // Nirgends zu sehen: lieber das neue Bild an Ort und Stelle als etwas Erfundenes
    if (wa + wb == 0) {
        b = inside(b) ? b : uv;
        wb = 1;
    }
    float3 c = 0;
    if (wa > 0) c += bicubic(T2[pc.before], a, f->out_res).rgb * wa;
    if (wb > 0) c += bicubic(T2[pc.now], b, f->out_res).rgb * wb;
    RW[pc.dst][id.xy] = float4(saturate(c / (wa + wb)), 1);
}
