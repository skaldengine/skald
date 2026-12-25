// Strahlen verfolgen und Treffer beleuchten. Genutzt von rt.slang (Licht) und water_light.slang (Spiegelbild im
// Wasser).
#pragma once
#include "ambient.slang"
#include "cache_cell.slang"
#include "cloud_shade.slang"
#include "common.slang"
#include "decals_flat.slang"
#include "glass_light.slang"
#include "lamp_seen.slang"
#include "land_types.slang"
#include "lights.slang"
#include "math.slang"
#include "noise.slang"
#include "pane_kind.slang"
#include "rays.slang"
#include "sky.slang"

/// Letztes Bild und seine Tiefe, vom Einstieg gesetzt
static uint PREV_HDR, PREV_DEPTH;
/// Hat der letzte Aufruf von shade() den Treffer selbst beleuchtet? Sonst kam er aus dem letzten Bild
static bool FRESH;

struct Hit {
    float3 pos, n, albedo, emissive;
    float rough, metal, t;
    float pane; // trübe Scheibe: Anteil des Lichts von hinten
    bool sky;
    bool back; // Rückseite: Der Strahl kommt aus dem Inneren
    bool lamp; // gehört zu einer Lampe, siehe I_LAMP
    uint channels;
};
/// Der Strahl hat nichts getroffen
Hit nothing(float tmax) {
    Hit h = {};
    h.sky = true;
    h.t = tmax;
    return h;
}
/// Zweite und dritte Lage: ihre Farbe in 16 × 16 Punkten
float3 blurred(Layer l, float2 uv) {
    let level = tex_level(l.base, 16);
    return T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, uv * l.tile, level).rgb * l.tint.rgb;
}
/// Was ein Strahl als Erstes trifft, noch ohne Netz und Material
struct Struck {
    uint thing, prim;
    float2 bc;
    float t; // < 0: nichts
};
Struck first_hit(Frame* f, float3 o, float3 d, float tmax) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q;
    RayDesc r;
    r.Origin = o;
    r.Direction = d;
    r.TMin = .0005;
    r.TMax = max(tmax, r.TMin);
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 0x3, r);
    WALK(q, f)
    Struck k = { 0, 0, float2(0), -1 };
    if (q.CommittedStatus() == COMMITTED_NOTHING) return k;
    k.thing = q.CommittedInstanceID();
    k.prim = q.CommittedPrimitiveIndex();
    k.bc = q.CommittedTriangleBarycentrics();
    k.t = q.CommittedRayT();
    return k;
}
Hit trace(Frame* f, float3 o, float3 d, float tmax, float cone) {
    Struck k = first_hit(f, o, d, tmax);
    if (k.t < 0) return nothing(tmax);
    return hit_at(f, k.thing, k.prim, k.bc, o, d, k.t, cone);
}
/// Was an einem getroffenen Dreieck ist
Hit hit_at(Frame* f, uint inst, uint prim, float2 bc, float3 o, float3 d, float t, float cone) {
    Hit h = {};
    h.t = t;
    h.pos = o + d * h.t;
    Instance* i = f->instances + inst;
    Mesh* m = f->meshes + i->mesh;
    float3 w = float3(1 - bc.x - bc.y, bc);
    uint4 ix = ray_tri(i, m, prim);
    Point a = ray_point(i, m, ix.x), b = ray_point(i, m, ix.y), c = ray_point(i, m, ix.z);
    float3 n = i->skinned != nullptr ? unpack_n(i->skinned[ix.x].normal) * w.x + unpack_n(i->skinned[ix.y].normal) * w.y
            + unpack_n(i->skinned[ix.z].normal) * w.z
                                     : a.normal * w.x + b.normal * w.y + c.normal * w.z;
    h.n = xform_n(i->m0, i->m1, i->m2, n);
    h.back = dot(h.n, d) > 0;
    if (h.back) h.n = -h.n;
    bool land = (i->flags & I_LAND) != 0;
    Material mt = f->materials[i->materials[land ? land_first(a.color) : ix.w]];
    float4 vc = unpack_u8(a.color) * w.x + unpack_u8(b.color) * w.y + unpack_u8(c.color) * w.z;
    // Bei einer Landschaft stehen dort die Anteile der Böden
    if (land) vc = float4(float(m->verts[ix.x].tangent & 255) / 255, 0, 0, 0);
    float3 lp = a.pos * w.x + b.pos * w.y + c.pos * w.z;
    // Eine Texturprobe in grober Stufe genügt für Spiegelbild und Farbabgabe
    float3 an = abs(a.normal);
    float2 uv = (mt.flags & M_UV_A) != 0 ? a.uv * w.x + b.uv * w.y + c.uv * w.z
        : (mt.flags & M_TERRAIN) != 0    ? h.pos.xz - f->origin.xz
        : an.x > an.y && an.x > an.z     ? float2(lp.z, -lp.y)
        : an.y > an.z                    ? lp.xz
                                         : float2(lp.x, -lp.y);
    float lod = clamp(log2(max(h.t * cone * mt.a.tile * tex_size(mt.a.base), 1)), 0, 9);
    h.albedo = mt.a.tint.rgb;
    if ((mt.flags & M_PLAIN) == 0)
        h.albedo *= T2[NonUniformResourceIndex(mt.a.base)].SampleLevel(S_REPEAT, uv * mt.a.tile, lod).rgb;
    h.lamp = (i->flags & I_LAMP) != 0;
    h.channels = i->channels;
    h.rough = mt.mean_rough;
    h.metal = mt.mean_metal;
    h.pane = mt.pane;
    if ((mt.flags & M_LAYER_B) != 0)
        h.albedo = lerp(h.albedo, blurred(mt.b, uv),
            (mt.flags & M_TERRAIN) != 0 ? vc.g : vc.a);
    if (mt.c.tile > 0 && (mt.flags & M_TERRAIN) != 0)
        h.albedo = lerp(h.albedo, blurred(mt.c, uv),
            smoothstep(.86, .60, h.n.y) * .8);
#ifdef OWN
    float3 glow = 0;
    if ((i->flags & I_OWN) != 0)
        own_trace(f, i, m, uint4(ix.xyz, land ? land_first(a.color) : ix.w), bc, h.pos, d, h.t * cone, h.n, h.albedo,
            h.rough, h.metal, glow);
#endif
    h.albedo *= vc.r * lerp(float3(1), i->tint.rgb, i->tint.a);
    if ((mt.flags & (M_NO_SNOW | M_TERRAIN)) == 0)
        h.albedo = lerp(h.albedo, float3(.85, .90, .95), smoothstep(1.02 - i->snow * .85, 1.22 - i->snow * .85, h.n.y));
    h.emissive = mt.emissive * i->glow * (mt.glow_mask < 0 ? sq(vc.b) : 1);
    if ((mt.flags & M_EMBER) != 0) h.emissive += float3(5, .9, .07) * vc.b * i->glow * .5;
#ifdef OWN
    h.emissive += glow;
#endif
    if (CLEAR && (f->decals_n != 0 || (i->flags >> 16 & 31) != 0)) {
        Flat s = { h.albedo, h.emissive, h.rough, h.metal, 0 };
        float3 ln = normalize(a.normal * w.x + b.normal * w.y + c.normal * w.z);
        decals_flat(f, i, h.pos, h.n, lp, ln, max(t * cone, .002), s);
        h.albedo = s.base;
        h.emissive = s.glow;
        h.rough = s.rough;
        h.metal = s.metal;
    }
    return h;
}

/// Was an einem Treffer außer Sonne und Lampen ankommt. Ohne Lichtfeld eine grobe Schätzung
float3 guess(Frame* f, Hit h) { return ambient_at(f, h.pos, h.n) * (f->indirect->on != 0 ? 1 : .6); }
/// Eine Lampe auswählen, Beleuchtung / PI. shade: mit Schatten, fresh: wie sehr sie sich gerade ändert
float3 lamp_at(Frame* f, float3 p, float3 n, float3 o, uint channels, uint shade, inout uint s, out float fresh) {
    fresh = 0;
    Light l;
    float3 ld, e;
    float di;
    if (!pick_light(f, p, n, s, l, ld, di, e, float2(rnd(s), rnd(s)), channels)) return 0;
    fresh = l.fresh;
    return shade != 0 && shadowed(f, o, ld, .0005, free_way(l, di), 1) ? float3(0) : e / PI;
}

/// Trübe Scheibe: ausgelost von der anderen Seite ansehen. Liefert, wie viel das Licht dort zählt
float pane_side(inout Hit h, inout uint s) {
    if (h.pane <= 0) return 1;
    if (rnd(s) < .5) return 2;
    h.pos -= h.n * PANE;
    h.n = -h.n;
    return 2 * h.pane;
}
/// Stand dieser Ort schon im letzten Bild? Dann ist c seine Farbe, mit allen weiteren Abprallern
bool last_seen(Frame* f, float3 p, out float3 c) {
    c = 0;
    if (f->reset != 0) return false;
    float4 q = mul(f->vp_prev, float4(p, 1));
    if (q.w <= f->near) return false;
    float2 uv = q.xy / q.w * .5 + .5;
    if (any(uv <= .01) || any(uv >= .99)) return false;
    float z = T2[PREV_DEPTH].SampleLevel(S_POINT, uv, 0).x;
    if (abs(f->near / max(z, 1e-7) - q.w) >= q.w * .015 + .01) return false;
    // Deckkraft 0: Davor leuchtet eine Lampe, die nicht im Tiefenbild steht
    float4 last = T2[PREV_HDR].SampleLevel(S_LINEAR, uv, 0);
    c = last.rgb;
    return last.a > .9;
}
/// Wie trace() und shade() hintereinander. Was im letzten Bild steht, kostet hier weder Netz noch Material: Dann hat h
/// nur Ort und Abstand, und FRESH ist false. Trifft der Strahl nichts, ist die Farbe 0
float3 trace_lit(Frame* f, float3 o, float3 d, float tmax, float cone, float own, bool sharp, inout uint s,
    out Hit h) {
    FRESH = false;
    h = nothing(tmax);
    Struck k = first_hit(f, o, d, tmax);
    if (k.t < 0) return 0;
    float3 c;
    bool lamp = own < 1 && (f->instances[k.thing].flags & I_LAMP) != 0;
    bool keyed = (f->instances[k.thing].channels & LF_KEYED) != 0;
    if (!lamp && !keyed && last_seen(f, o + d * k.t, c)) {
        h.sky = false;
        h.t = k.t;
        h.pos = o + d * k.t;
        return c;
    }
    h = hit_at(f, k.thing, k.prim, k.bc, o, d, k.t, cone);
    return shade(f, h, d, s, own, sharp, true);
}
/// Farbe eines getroffenen Punkts. Nutzt wenn möglich das letzte Bild. asked: Dort steht er nicht, das ist geprüft.
/// own: Anteil, zu dem das Leuchten von Lampen zählt. 0, wenn ihr Licht schon direkt gerechnet ist
/// sharp: Spiegelbild, dort zählt jede Schattenkante. Alles andere fragt den Lichtspeicher
float3 shade(Frame* f, Hit h, float3 d, inout uint s, float own = 1, bool sharp = false, bool asked = false) {
    FRESH = false;
    if (h.sky) return sky_map(f, d, 1);
    float3 c;
    bool keyed = (h.channels & LF_KEYED) != 0;
    if (!asked && !(h.lamp && own < 1) && !keyed && last_seen(f, h.pos, c)) return c;
    float3 body = lerp(h.albedo, h.albedo * .6, h.metal), glow = h.emissive * (h.lamp ? own : 1);
    body *= pane_side(h, s);
    if (!sharp && h.t > .25 && h.pane <= 0 && cache_read(f, h.pos, h.n, s, c)) return c * body + glow;
    FRESH = h.pane <= 0;
    c = 0;
    float3 o = h.pos + h.n * (.004 + h.t * .001);
    float nl = dot(h.n, f->sun_dir);
#ifdef ONE_LIGHT
    // Sonne oder Lampe, nach Stärke gewürfelt: ein Schattenstrahl statt zweier
    Light l;
    float3 ld, e, sun = nl > 0 ? f->sun_color * cloud_shade(f, h.pos) * nl : float3(0);
    float di;
    if (!pick_light(f, h.pos, h.n, s, l, ld, di, e, float2(rnd(s), rnd(s)), h.channels)) e = 0;
    float a = lum(sun), b = lum(e), far = 200;
    if (rnd(s) * (a + b) < a) {
        e = sun * (a + b) / a;
        ld = f->sun_dir;
    } else {
        e *= (a + b) / max(b, 1e-9);
        far = free_way(l, di);
    }
    if (a + b > 0 && !shadowed(f, o, ld, .0005, far, 1)) c = e / PI * through(f, o, ld, far);
#else
    float clear = nl > 0 ? cloud_shade(f, h.pos) : 0;
    if (nl > 0 && sunny(f, clear) && !shadowed(f, o, f->sun_dir, .0005, 200, 1))
        c += f->sun_color * clear * nl / PI * through(f, o, f->sun_dir, 200);
    float fresh;
    c += lamp_at(f, h.pos, h.n, o, h.channels, f->hit_shadows, s, fresh);
#endif
    // Rest: das Licht der Umgebung
    c += guess(f, h);
    return c * body + glow;
}

#ifdef RAYS_PIPELINE
#include "rays_pipe.slang"
#else
/// Ein Strahl und das Licht, das er zurückbringt. t: wie weit er kam. Mit eigener Strahlen-Pipeline: rays_pipe.slang
float3 bounce(Frame* f, float3 o, float3 d, float tmax, float cone, inout uint s, out float t) {
    Hit h = trace(f, o, d, tmax, cone);
    t = h.t;
    return shade(f, h, d, s);
}
#endif

float3 limit(float3 c, Frame* f, float k) {
    float m = k / f->exposure, l = lum(c);
    return l > m ? c * (m / l) : c;
}
