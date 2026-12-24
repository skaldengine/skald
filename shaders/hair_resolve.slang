// Jeder Bildpunkt, in dem ein Haar vorn liegt, bekommt dessen Farbe, Richtung und Weg in die Bilder für das Licht, als
// Fell (K_FUR in face.slang). Danach läuft alles wie bei jeder anderen Fläche: Sonne, Lampen, Umgebung, Nebel.
#include "face.slang"
#include "hair_shape.slang"
#include "material_types.slang"
#include "view.slang"

/// Kein Ding gleicht dem anderen. Wie `varied` in material.slang
float3 varied_hair(float a, float k) {
    float b = frac(a * 7.31);
    return (1 + (a - .5) * .8 * k) * lerp(float3(1), float3(1.10, 1, .88), (b - .5) * 2 * max(k - .2, 0));
}
float3 tone_of(Layer l, float2 uv) {
    return T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, uv * l.tile, 2).rgb * l.tint.rgb;
}
float3 way_back(Bead b) {
    return float3(f16tof32(b.was_xy & 0xffff), f16tof32(b.was_xy >> 16), f16tof32(b.was_z & 0xffff));
}

[shader("compute")] [numthreads(8, 8, 1)]
void hair_resolve(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    if (any(float2(id.xy) >= f->res)) return;
    uint who = TU[pc.ids].Load(int3(id.xy, 0));
    if (who == 0) return;
    Hair* h = pc.all + (who >> 24);
    uint at = (who & 0xffffff) - 1, points = h->segs + 1, j = at % points;
    // Der letzte Punkt beginnt kein Stück
    if (j == h->segs) {
        j--;
        at--;
    }
    Bead a = h->beads[at], b = h->beads[at + 1];
    float2 uv = (float2(id.xy) + .5) * f->res_inv;
    float3 p = world_of(f, uv, T2[pc.depth].Load(int3(id.xy, 0)).x);
    float3 d = b.pos - a.pos;
    float t = saturate(dot(p - a.pos, d) / max(dot(d, d), 1e-12)), along = (j + t) / h->segs;
    // Richtung ohne Knick an den Punkten
    float3 da = j > 0 ? b.pos - h->beads[at - 1].pos : d, db = j + 1 < h->segs ? h->beads[at + 2].pos - a.pos : d;
    float3 dir = normalize(lerp(normalize(da + 1e-9), normalize(db + 1e-9), t) + 1e-6);
    float3 world = a.pos + d * t, back = lerp(way_back(a), way_back(b), t);

    Groom g = h->g;
    Strand s = h->strands[a.strand];
    Trait me = self_of(g, a.strand, float(s.shares >> 16 & 255) / 255);
    Plot q = plot_of(h, s);
    Instance* i = f->instances + h->thing;
    Material* m = f->materials + h->material;
    // Farbe der Haut an der Wurzel. Ohne UV am Modell die mittlere: Um die ist es bei Haaren nie schade
    float3 base = m->mean;
    if ((m->flags & M_BODY) == 0) base /= max(float3(m->paint.rough, m->paint.coat_rough, m->paint.flakes), 1e-3);
    float2 tex = h->verts[q.v.x].uv * q.w.x + h->verts[q.v.y].uv * q.w.y + h->verts[q.v.z].uv * q.w.z;
    float4 color = unpack_u8(h->verts[q.v.x].color) * q.w.x + unpack_u8(h->verts[q.v.y].color) * q.w.y
        + unpack_u8(h->verts[q.v.z].color) * q.w.z;
    if ((m->flags & M_UV_A) != 0) base = tone_of(m->a, tex);
    // Zweite Farbe des Fells: dunkle Beine, helle Schnauze
    if ((m->flags & (M_LAYER_B | M_UV_B)) == (M_LAYER_B | M_UV_B)) base = lerp(base, tone_of(m->b, tex), color.a);
    base *= lerp(float3(1), i->tint.rgb, i->tint.a) * varied_hair(i->variation, m->vary) * lerp(.82, 1.18, color.b);
    base *= lerp(g.root, g.tip, smoothstep(0, 1, along)) * lerp(.78, 1.22, me.c) * (me.under ? .7 : 1);
    float wet = soaked_at(h, world.y);
    base *= lerp(1, .5, wet);
    float rough = lerp(clamp(m->mean_rough, .25, .75) * lerp(.9, 1.1, me.b), .22, wet);

    // Unten im Fell ist es dunkel, und Kurzes steckt tiefer als Langes
    float deep = lerp(along, along * me.length / g.length, .5);
    float ao = lerp(.3, 1, smoothstep(0, .65, deep)) * color.r;
    // Kurzes Haar zeigt wie die Haut darunter, langes vom Kopf weg
    float3 skin = skin_normal(h, q.v, q.w), out_ = skin;
    float far = along * me.length * h->scale;
    if (h->ball.w > 0) {
        float3 c = q.at + turned(q.rest, q.now, h->ball.xyz - q.p) * h->scale;
        out_ = normalize(lerp(normalize(world - c + 1e-6), skin, exp(-far / .06)) + 1e-6);
    }
    float3 n = out_ - dir * dot(out_, dir) * .8;
    n = normalize(n + 1e-6);
    float3 v = normalize(f->cam - world);
    float nv = dot(n, v);
    if (nv < .05) n = normalize(n + v * (.05 - nv));
    if (dot(out_, v) < 0) out_ = normalize(out_ - v * dot(out_, v) * 1.1);

    base = saturate(base);
    base = select(base <= .0031308, base * 12.92, 1.055 * pow(max(base, 1e-5), 1 / 2.4) - .055);
    float2 ndc = uv * 2 - 1;
    float4 pc0 = mul(f->vp_prev, float4(world + back, 1));
    float2 move = (pc0.xy / max(pc0.w, 1e-5) - (ndc - f->jitter * 2 * f->res_inv)) * .5;
    RW[pc.dst[0]][id.xy] = float4(base, saturate(ao));
    RW[pc.dst[1]][id.xy] = float4(oct_enc(n) * .5 + .5, oct_enc(out_) * .5 + .5);
    RW[pc.dst[2]][id.xy] = float4(rough, 0, .5, K_FUR); // .5: auch Licht von hinten zählt
    RW[pc.dst[3]][id.xy] = float4(move, 0, 0);
    RW[pc.dst[4]][id.xy] = float4(dir * .5 + .5, 0);
}
