// Haare dieses Bildes: aussortieren, was niemand sieht, und die Punkte der übrigen ausrechnen. Danach entsteht der
// Befehl zum Zeichnen.
#include "hair_shape.slang"

/// Liegt die Kugel außerhalb des Blickfelds oder ganz hinter etwas? Wie `occluded` in geometry_test.slang
bool unseen(float3 c, float r) {
    Frame* f = pc.f;
    for (int k = 0; k < 5; k++)
        if (dot(f->frustum[k].xyz, c) + f->frustum[k].w < -r) return true;
    float4 q = mul(f->vp_clean, float4(c, 1));
    if (q.w <= r + f->near) return false;
    float2 uv = q.xy / q.w * .5 + .5;
    float2 ext = r / q.w * float2(length(float3(f->vp_clean[0].xyz)), length(float3(f->vp_clean[1].xyz))) * .5;
    float2 lo = saturate(uv - ext), hi = saturate(uv + ext);
    float2 px = (hi - lo) * float2(pc.hzb_size);
    float mip = ceil(log2(max(max(px.x, px.y), 1)));
    if (any(hi <= lo) || mip >= pc.hzb_mips) return false;
    Texture2D<float4> z = T2[pc.hzb];
    float far = min(min(z.SampleLevel(S_MIN, lo, mip).x, z.SampleLevel(S_MIN, hi, mip).x),
        min(z.SampleLevel(S_MIN, float2(lo.x, hi.y), mip).x, z.SampleLevel(S_MIN, float2(hi.x, lo.y), mip).x));
    return f->near / max(q.w - r, f->near) < far;
}
uint half2_of(float2 v) { return f32tof16(v.x) | f32tof16(v.y) << 16; }

[shader("compute")] [numthreads(64, 1, 1)]
void hair_grow(uint3 id: SV_DispatchThreadID) {
    Hair* h = pc.all + pc.n;
    uint i = id.x;
    if (i >= h->count) return;
    Strand s = h->strands[i];
    Groom g = h->g;
    Trait me = self_of(g, i, float(s.shares >> 16 & 255) / 255);
    if (me.length < g.length * .04) return;
    Plot t = plot_of(h, s);
    float len = me.length * h->scale;
    bool shadow = h->sun != NONE;
    float3 up = skin_normal(h, t.v, t.w);
    if (!shadow && unseen(t.at + up * len * .4, len * .75 + .002)) return;
    // Was der Kamera zu nahe kommt, wäre nur ein Balken vor dem Bild
    if (!shadow && dot(t.at - pc.f->cam, t.at - pc.f->cam) < sq(.05)) return;
    uint slot;
    InterlockedAdd(h->args[0], 1, slot);
    if (slot >= h->room) return;
    float3 n = rest_normal(h, t), shape[POINTS];
    float wet = soaked_at(h, t.at.y);
    lie(g, me, t.p, n, unpack_n(s.pull) * s.far, lerp(g.clump, 1, wet * .8), h->ball, h->segs, shape);
    uint3 who = uint3(s.guides & 1023, s.guides >> 10 & 1023, s.guides >> 20);
    float3 share = float3(s.shares & 255, s.shares >> 8 & 255, 0) / 255;
    share.z = max(1 - share.x - share.y, 0);
    uint segs = h->segs, stride = SEGS / segs;
    // Ein kurzes Haar bewegt sich wie das erste Stück einer langen Führung
    float reach = saturate(me.length / g.length);
    // Das Strahlennetz ist gröber als die gezeichnete Haut: Die Wurzel sitzt etwas tiefer
    float sink = min(.0015, len * .1);
    float3 now = t.at - up * sink, was = t.was - up * sink, first = now, before = was;
    Bead* o = nth(h->beads, slot * (segs + 1));
    [loop]
    for (uint k = 0; k <= segs; k++) {
        if (k > 0) {
            float at = k * stride * reach;
            uint a = min(uint(at), SEGS - 1);
            float f = at - a;
            float3 bend = 0, bent = 0;
            [loop]
            for (uint q = 0; q < 3; q++) {
                Bend* b = nth(h->bends, who[q] * POINTS + a);
                bend += lerp(b[0].now, b[1].now, f) * share[q];
                bent += lerp(b[0].old, b[1].old, f) * share[q];
            }
            float3 aim = first + turned(t.rest, t.now, shape[k]) * h->scale + bend;
            float3 aim0 = before + turned(t.rest, t.old, shape[k]) * h->scale + bent;
            // Weit ausgelenkt behält es seine Länge
            float span = length(shape[k] - shape[k - 1]) * h->scale;
            now += normalize(aim - now + 1e-7) * min(length(aim - now), span * 1.05);
            was += normalize(aim0 - was + 1e-7) * min(length(aim0 - was), span * 1.05);
        }
        Bead b;
        b.pos = now;
        b.was_xy = half2_of(was.xy - now.xy);
        b.was_z = f32tof16(was.z - now.z) | pc.n << 16;
        b.strand = i;
        o[k] = b;
    }
}

/// Aus der Zahl der Haare einen Befehl für die Mesh-Shader machen
[shader("compute")] [numthreads(1, 1, 1)]
void hair_args(uint3 id: SV_GroupID) {
    Hair* h = pc.all + id.x;
    h->args[0] = min(h->args[0], h->room);
    uint n = (h->args[0] + per_group(h->segs) - 1) / per_group(h->segs);
    h->args[1] = min(n, ACROSS);
    h->args[2] = (n + ACROSS - 1) / ACROSS;
    h->args[3] = n > 0 ? 1 : 0;
}
