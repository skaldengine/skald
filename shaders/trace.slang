// Strahlen verfolgen und Treffer beleuchten. Genutzt von rt.slang (Licht) und water.slang (Spiegelbild im Wasser).
#ifndef SKALD_TRACE
#define SKALD_TRACE
#include "common.slang"
/// Letztes Bild und seine Tiefe, vom Einstieg gesetzt
static uint PREV_HDR, PREV_DEPTH;

/// Lokale Lichter: eines nach Stärke auswählen, dessen Beitrag hochrechnen
bool pick_light(Frame* f, float3 p, float3 n, inout uint s, out Light l, out float3 dir, out float dist, out float3 e, float2 u) {
    float sum = 0, best = 0; uint id = 0; float3 be = 0;
    for (uint k = 0; k < f->light_count; k++) {
        Light c = f->lights[k]; float3 d = c.pos - p; float d2 = dot(d, d);
        if (d2 > c.range * c.range) continue;
        float di = sqrt(d2); d /= di;
        float w = saturate((dot(n, d) + c.radius / max(di, c.radius)) * 1.0) / (d2 + c.radius * c.radius) * sq(saturate(1 - sq(d2 / (c.range * c.range))));
        if (c.cone > 0) w *= smoothstep(c.cone, lerp(c.cone, 1, .35), dot(-d, c.dir));
        float3 ce = c.color * w; float g = lum(ce); if (g <= 0) continue;
        sum += g; if (rnd(s) * sum < g) { id = k; best = g; be = ce; }
    }
    l = {}; dir = 0; dist = 0; e = 0;
    if (sum <= 0) return false;
    l = f->lights[id];
    // Punkt auf der Lichtkugel: ergibt weiche Halbschatten
    float z = 1 - 2 * u.x, r = sqrt(max(0, 1 - z * z)); float3 q = l.pos + l.radius * float3(r * cos(2 * PI * u.y), z, r * sin(2 * PI * u.y));
    dir = q - p; dist = length(dir); dir /= dist;
    e = be * (sum / best);
    return true;
}

struct Hit { float3 pos, n, albedo, emissive; float rough, metal, t; bool sky; };
Hit trace(Frame* f, float3 o, float3 d, float tmax, float cone) {
    Hit h = {}; h.sky = true; h.t = tmax;
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r; r.Origin = o; r.Direction = d; r.TMin = .0005; r.TMax = tmax;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 0x3, r); WALK(q, f)
    if (q.CommittedStatus() == COMMITTED_NOTHING) return h;
    h.sky = false; h.t = q.CommittedRayT(); h.pos = o + d * h.t;
    Instance* i = f->instances + q.CommittedInstanceID(); Mesh* m = f->meshes + i->mesh;
    uint pr = q.CommittedPrimitiveIndex() + i->rt_first; float2 bc = q.CommittedTriangleBarycentrics(); float3 w = float3(1 - bc.x - bc.y, bc);
    uint3 ix = uint3(m->rt_idx[pr * 3], m->rt_idx[pr * 3 + 1], m->rt_idx[pr * 3 + 2]);
    Vertex a = m->verts[ix.x], b = m->verts[ix.y], c = m->verts[ix.z];
    float3 n = i->skinned != nullptr ? unpack_n(i->skinned[ix.x].normal) * w.x + unpack_n(i->skinned[ix.y].normal) * w.y + unpack_n(i->skinned[ix.z].normal) * w.z
                                     : unpack_n(a.normal) * w.x + unpack_n(b.normal) * w.y + unpack_n(c.normal) * w.z;
    h.n = xform_n(i->m0, i->m1, i->m2, n);
    if (dot(h.n, d) > 0) h.n = -h.n;
    Material mt = f->materials[i->materials[m->rt_mat[pr]]];
    float4 vc = unpack_u8(a.color) * w.x + unpack_u8(b.color) * w.y + unpack_u8(c.color) * w.z;
    float3 lp = a.pos * w.x + b.pos * w.y + c.pos * w.z;
    // Eine Texturprobe in grober Stufe genügt für Spiegelbild und Farbabgabe
    float3 an = abs(unpack_n(a.normal)); float2 uv = (mt.flags & M_UV_A) != 0 ? a.uv * w.x + b.uv * w.y + c.uv * w.z : (mt.flags & M_TERRAIN) != 0 ? h.pos.xz : an.x > an.y && an.x > an.z ? lp.yz : an.y > an.z ? lp.zx : lp.xy;
    float lod = clamp(log2(max(h.t * cone * mt.a.tile * 2048, 1)), 0, 9);
    h.albedo = T2[NonUniformResourceIndex(mt.a.base)].SampleLevel(S_REPEAT, uv * mt.a.tile, lod).rgb * mt.a.tint.rgb;
    h.rough = mt.mean_rough; h.metal = mt.mean_metal;
    if ((mt.flags & M_LAYER_B) != 0) h.albedo = lerp(h.albedo, T2[NonUniformResourceIndex(mt.b.base)].SampleLevel(S_REPEAT, uv * mt.b.tile, 7).rgb * mt.b.tint.rgb, (mt.flags & M_TERRAIN) != 0 ? vc.g : vc.a);
    if (mt.c.tile > 0 && (mt.flags & M_TERRAIN) != 0) h.albedo = lerp(h.albedo, T2[NonUniformResourceIndex(mt.c.base)].SampleLevel(S_REPEAT, uv * mt.c.tile, 7).rgb * mt.c.tint.rgb, smoothstep(.86, .60, h.n.y) * .8);
    h.albedo *= vc.r * lerp(float3(1), i->tint.rgb, i->tint.a);
    if ((mt.flags & (M_NO_SNOW | M_TERRAIN)) == 0) h.albedo = lerp(h.albedo, float3(.85, .90, .95), smoothstep(1.02 - i->snow * .85, 1.22 - i->snow * .85, h.n.y));
    h.emissive = mt.emissive * i->glow * (mt.glow_mask < 0 ? sq(vc.b) : 1);
    if ((mt.flags & M_EMBER) != 0) h.emissive += float3(5, .9, .07) * vc.b * i->glow * .5;
    return h;
}

/// Farbe eines getroffenen Punkts. Nutzt wenn möglich das letzte Bild, das enthält bereits alle weiteren Abpraller.
float3 shade(Frame* f, Hit h, float3 d, inout uint s) {
    if (h.sky) return sky_map(f, d, 1);
    float3 o = h.pos + h.n * (.004 + h.t * .001);
    if (f->reset == 0) {
        float4 q = mul(f->vp_prev, float4(h.pos, 1));
        if (q.w > f->near) {
            float2 uv = q.xy / q.w * .5 + .5;
            if (all(uv > .01) && all(uv < .99)) {
                float z = T2[PREV_DEPTH].SampleLevel(S_POINT, uv, 0).x;
                if (abs(f->near / max(z, 1e-7) - q.w) < q.w * .015 + .01) return T2[PREV_HDR].SampleLevel(S_LINEAR, uv, 0).rgb;
            }
        }
    }
    float3 c = 0; float nl = dot(h.n, f->sun_dir);
    if (nl > 0 && !shadowed(f, o, f->sun_dir, .0005, 200, 1)) c += f->sun_color * nl / PI;
    Light l; float3 ld, e; float di;
    if (pick_light(f, h.pos, h.n, s, l, ld, di, e, float2(rnd(s), rnd(s))) && !shadowed(f, o, ld, .0005, di - max(.03, l.radius * 1.2), 1)) c += e / PI;
    // Rest: Himmelslicht von oben, etwas vom Schnee zurückgeworfen
    c += lerp(f->ambient * .30, f->ambient, h.n.y * .5 + .5) * .6;
    return c * lerp(h.albedo, h.albedo * .6, h.metal) + h.emissive;
}

float3 limit(float3 c, Frame* f, float k) { float m = k / f->exposure, l = lum(c); return l > m ? c * (m / l) : c; }

#endif
