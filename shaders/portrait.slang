// Ferne Bäume als Bilder: ein Viereck statt hundert Cluster, mit eigener Tiefe, und je Bildpunkt das Material aus dem
// Bild. Welche es sind, sucht `look` in fields.slang heraus. Zwischen Netz und Bild wechselt ein Baum gestreut, nie auf
// einmal.
#include "geometry_draw.slang"
#include "material_crown.slang"
#include "material_foliage.slang"
#include "material_weather.slang"
#include "portrait_look.slang"

struct Card {
    float4 pos: SV_Position;
    [[vk::location(0)]] nointerpolation uint id: IDS; // Platz in Sieve::visible
};
[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms_portrait(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<Card, 64> verts,
    out OutputIndices<uint3, 32> tris) {
    uint n = g.y * WIDE + g.x, first = pc.w->l->q[Q_PORTRAIT].n, end = first;
    uint from = n * PORTRAIT_GROUP;
    if ((pc.phase & 1) != 0) {
        from += first;
        end += pc.w->l->q[Q_PORTRAIT + 1].n;
    }
    end = min(end, pc.w->max_portraits);
    uint count = from < end ? min(PORTRAIT_GROUP, end - from) : 0;
    SetMeshOutputCounts(count * 4, count * 2);
    if (t < count * 4) {
        Frame* f = pc.f;
        uint k = pc.w->max_clusters + pc.w->max_patches + from + t / 4;
        uint2 v = pc.w->visible[k];
        Instance* i = f->instances + thing_of(v);
        Portrait* p = pc.w->portraits + v.y;
        // Vorn an die Hüllkugel gelegt und so breit, dass jeder Sehstrahl durch die Kugel hindurchgeht
        float3 mid = xform(i->m0, i->m1, i->m2, p->ball.xyz), to = f->cam - mid, x, y;
        float d = length(to), r = p->ball.w * i->scale * PORTRAIT_WIDE;
        if (portrait_sways(f, i, d)) r += .3 * f->wind;
        to /= d;
        basis(to, x, y);
        d = max(d, r * 1.1);
        float wide = (d - r) * r / sqrt(d * d - r * r) * 1.01;
        float2 q = float2(t & 1, t >> 1 & 1) * 2 - 1;
        verts[t].pos = mul(f->vp, float4(mid + to * r + (x * q.x + y * q.y) * wide, 1));
        verts[t].id = k;
    }
    if (t < count * 2) tris[t] = (t & 1) == 0 ? t * 2 + uint3(0, 1, 2) : t * 2 - 2 + uint3(1, 3, 2);
}

struct Marked {
    uint id: SV_Target0;
    // Nie vor dem Viereck: Dann prüft die Karte die Tiefe weiter vor dem Shader
    float depth: SV_DepthLessEqual;
};
[shader("fragment")]
Marked fs_portrait(Card v) {
    Frame* f = pc.f;
    uint2 c = pc.w->visible[v.id];
    Instance* i = f->instances + thing_of(c);
    Portrait* p = pc.w->portraits + c.y;
    float2 px = v.pos.xy;
    uint pic = portrait_of(f, i, p, dither(f, px + float2(17, 5)));
    Shot s = portrait_shot(f, i, p, pic, px);
    float n = (f->tests & T_LEAVES) != 0 ? .5 : dither(f, px + float2(3, 29));
    bool gone = s.cover < lerp(.1, .75, n) || dither(f, px) >= -i->dissolve;
    // Einen Bildpunkt näher als gemessen: Sonst läge das Bild stellenweise im Schatten seines eigenen Strahlennetzes
    float3 to = f->cam - s.world;
    float4 q = mul(f->vp, float4(s.world + to * pixel_size(f) * 1.5, 1));
    Marked o;
    o.id = (v.id << 7 | pic) + 1;
    o.depth = min(q.z / max(q.w, f->near), v.pos.z);
    if (gone) discard;
    return o;
}

/// Weiter weg, als Strahlen Bäume finden, nimmt keiner dem anderen das Licht. Ein dichter Wald ist unten trotzdem
/// dunkel
float under_trees(Instance* i, Portrait* p, float3 world, float dist) {
    float r = p->ball.w * i->scale;
    // Kleine Bäume lassen die Strahlen schon früher aus, siehe reach() in fields/near.rs
    float far = smoothstep(.7, 1.05, dist / min(pc.w->lit, r / .004 + 4));
    if (far <= 0) return 1;
    float low = i->m1.w, high = xform(i->m0, i->m1, i->m2, p->ball.xyz).y + r;
    return lerp(1, lerp(.35, 1, smoothstep(.15, .85, (world.y - low) / max(high - low, .1))), far);
}

/// Dasselbe wie foliage_snow, im Mittel über alle Nadeln eines Bildpunkts: Die Schwelle verschwimmt um das, was sie
/// und die Flocken streuen. laid: x von Hand gemalter Schnee, y wie weit es nach oben zeigt
void portrait_snow(inout Work w, float2 laid) {
    float cover = w.i->snow * w.m.snow_scale;
    if (cover <= 0 || (w.m.flags & M_NO_SNOW) != 0) return;
    float mid = 1.02 - cover * .85, k = smoothstep(mid - .4, mid + .4, laid.y) * saturate(cover * 5);
    snow_mean(w, lerp(.06, .94, 1 - (1 - k) * (1 - saturate(laid.x))));
}

[shader("compute")] [numthreads(8, 8, 1)]
void resolve_portrait(uint3 id: SV_DispatchThreadID) {
    if (any(id.xy >= pc.size)) return;
    uint n = TU[pc.vis].Load(int3(id.xy, 0));
    if (n == 0) return;
    uint at = (n - 1) >> 7;
    if (at < pc.w->max_clusters + pc.w->max_patches) return;
    Frame* f = pc.f;
    uint2 c = pc.w->visible[at];
    Instance* i = f->instances + thing_of(c);
    Portrait* p = pc.w->portraits + c.y;
    VOut v = {};
    v.pixel = float2(id.xy) + .5;
    Shot s = portrait_shot(f, i, p, n - 1 & 127, v.pixel);
    float4 color = T2[NonUniformResourceIndex(p->color)].SampleLevel(S_LINEAR, s.uv, s.mip);
    float3 shape = T2[NonUniformResourceIndex(p->shape)].SampleLevel(S_LINEAR, s.uv, s.mip).rgb;
    float4 inner = T2[NonUniformResourceIndex(p->inner)].SampleLevel(S_LINEAR, s.uv, s.mip);
    float all = max(color.a, .02);
    Work w = {};
    w.f = f;
    w.i = i;
    w.m = f->materials[p->material];
    v.world = s.world;
    v.shift = s.shift;
    v.place = v.world - f->origin;
    w.view = f->cam - v.world;
    w.dist = length(w.view);
    w.view /= w.dist;
    float3 ln = shape / all * 2 - 1;
    w.n = dot(ln, ln) > 1e-4 ? xform_n(i->m0, i->m1, i->m2, ln) : w.view;
    w.geo = dot(w.n, w.view) < 0 ? -w.n : w.n;
    w.bias = exp2(f->mip_bias);
    float foot = w.dist * pixel_size(f);
    float3 x, y;
    basis(w.view, x, y);
    v.dwx = x * foot;
    v.dwy = y * foot;
    w.wx = v.dwx * w.bias;
    w.wy = v.dwy * w.bias;
    v.color = float4(saturate(inner.r / all), 0, .5, 0);
    w.s.base = color.rgb / all * lerp(float3(1), i->tint.rgb, i->tint.a);
    // Karten mit Blättern färben sich wie Gegenstände, Nadeln und Halme wie in foliage_far
    w.s.base *= (w.m.flags & M_UV_A) != 0 ? varied(w) : float3(lerp(.92, 1.08, i->variation));
    w.s.height = .5;
    w.s.n = w.n;
    w.s.ao = v.color.r;
    w.s.rough = w.m.a.rough * .85;
    w.sss = saturate(inner.g / all);
    if ((w.m.flags & M_CUT) != 0 && w.sss > w.m.sss * .5) w.special = LEAF * 4;
    portrait_snow(w, inner.ba / all);
    crown(w, v);
    w.s.base *= under_trees(i, p, v.world, w.dist);
    weathered(w, v);
    float nv = dot(w.s.n, w.view);
    if (nv < .02) w.s.n = normalize(w.s.n + w.view * (.02 - nv));
    float3 al = saturate(w.s.base);
    if (f->debug == 7) al = float3(1, .35, .05);
    al = select(al <= .0031308, al * 12.92, 1.055 * pow(max(al, 1e-5), 1 / 2.4) - .055);
    RW[pc.dst[0]][id.xy] = float4(al, saturate(w.s.ao));
    RW[pc.dst[1]][id.xy] = float4(oct_enc(w.s.n) * .5 + .5, oct_enc(w.geo) * .5 + .5);
    RW[pc.dst[2]][id.xy] = float4(clamp(w.s.rough, .035, 1), 0, saturate(w.sss), w.special * .25);
    float2 ndc = v.pixel * f->res_inv * 2 - 1;
    float4 q = mul(f->vp_prev, float4(v.world + v.shift, 1));
    RW[pc.dst[3]][id.xy] = float4((q.xy / q.w - (ndc - f->jitter * 2 * f->res_inv)) * .5, 0, 0);
    RW[pc.dst[4]][id.xy] = 0;
}
