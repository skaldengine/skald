// Geometrie: Die GPU entscheidet selbst, welche Cluster sichtbar sind und in welcher Stufe.
// 1. Chunks prüfen, 2. Cluster prüfen (Detailgrad, Blickfeld, Rückseite, Verdeckung), 3. mit Mesh-Shadern zeichnen.
// Was im letzten Frame verdeckt war, wird nach dem ersten Zeichnen noch einmal gegen die neue Tiefe geprüft.
#include "common.slang"

struct Lists {
    // Indirekte Befehle: [0] Cluster-Prüfung, [3] zweite Prüfung, [6] Zeichnen 1, [9] Zeichnen 2,
    // Zähler: [12] Chunks, [13] sichtbar 1, [14] zurückgestellt, [15] sichtbar 2, [16] Dreiecke
    uint args[32];
};
struct Push {
    Frame* f;
    Lists* l;
    uint2* chunks;
    uint2* visible;
    uint2* retry;
    uint2* work;
    uint hzb;
    uint hzb_mips;
    uint2 hzb_size;
    uint phase;
    uint work_count;
};
[[vk::push_constant]] Push pc;

static const uint MAX_CHUNKS = 65535;
static const uint MAX_CLUSTERS = 524288;

float3 obj_center(Instance* i, float4 s) { return i->skinned != nullptr ? i->origin.xyz + s.xyz * i->origin.w : xform(i->m0, i->m1, i->m2, s.xyz); }
/// Figuren können sich strecken und drehen: großzügigere Hülle
float slack(Instance* i, Mesh* m) { return i->skinned != nullptr ? m->sphere.w * i->scale * 1.2 : 0; }

/// Projizierter Fehler in Pixeln, konservativ aus dem nächsten Punkt der Hüllkugel
float err_px(Instance* i, float4 sphere, float err) {
    float3 c = obj_center(i, sphere);
    float d = max(length(c - pc.f->cam) - sphere.w * i->scale, pc.f->near);
    return err * i->scale * pc.f->lod_px * i->lod_bias / d;
}
bool in_frustum(float3 c, float r) {
    for (int k = 0; k < 5; k++) if (dot(pc.f->frustum[k].xyz, c) + pc.f->frustum[k].w < -r) return false;
    return true;
}

[shader("compute")] [numthreads(1, 1, 1)]
void reset(uint3 id: SV_DispatchThreadID) {
    for (int i = 0; i < 32; i++) pc.l->args[i] = 0;
    pc.l->args[1] = pc.l->args[2] = 1;
    pc.l->args[4] = pc.l->args[5] = 1;
    pc.l->args[8] = 1; pc.l->args[11] = 1;
}

/// Die CPU liefert nur Instanzen im Blickfeld, zerlegt in Häppchen zu 32 Chunks: Ein Haus aus Millionen Dreiecken
/// beschäftigt so viele Kerne statt eines einzigen.
[shader("compute")] [numthreads(32, 1, 1)]
void cull_instances(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint n = g.y * 4096 + g.x;
    if (n >= pc.work_count) return;
    uint2 w = pc.work[n]; uint k = w.y + t;
    Instance* i = pc.f->instances + w.x;
    Mesh* m = pc.f->meshes + i->mesh;
    if (k >= m->chunk_count) return;
    Chunk* c = m->chunks + k;
    float3 wc = obj_center(i, c->sphere); float r = c->sphere.w * i->scale;
    float d = length(wc - pc.f->cam), e = i->scale * pc.f->lod_px * i->lod_bias;
    // Kein Cluster darin kann passen: alles zu grob oder alles feiner als nötig
    if (i->skinned != nullptr) { if (c->min_error > i->lod_error || c->max_parent <= i->lod_error) return; }
    else if (c->min_error * e / (d + r) > 1 || (c->max_parent < 1e30 && c->max_parent * e / max(d - r, pc.f->near) <= 1)) return;
    if (!in_frustum(wc, r + slack(i, m))) return;
    uint at; InterlockedAdd(pc.l->args[12], 1, at);
    if (at >= MAX_CHUNKS) return;
    pc.chunks[at] = uint2(w.x, k);
    InterlockedMax(pc.l->args[0], at + 1);
}

/// true = verdeckt. Prüft die Hüllkugel gegen die Tiefenpyramide (kleinster Wert = am weitesten weg).
bool occluded(float3 c, float r, bool prev) {
    float4x4 vp = prev ? pc.f->vp_prev : pc.f->vp_clean;
    float3 cam = prev ? pc.f->cam_prev : pc.f->cam;
    float3 d = c - cam; float dist = length(d);
    if (dist <= r * 1.05 + pc.f->near) return false;
    float4 q = mul(vp, float4(c, 1));
    if (q.w <= r) return false;
    float2 uv = q.xy / q.w * .5 + .5;
    float2 ext = r / sqrt(max(q.w * q.w - r * r, 1e-6)) * float2(length(float3(vp[0].xyz)), length(float3(vp[1].xyz))) * .5;
    float2 lo = saturate(uv - ext), hi = saturate(uv + ext);
    if (any(hi <= lo)) return false;
    float2 px = (hi - lo) * float2(pc.hzb_size);
    float mip = ceil(log2(max(max(px.x, px.y), 1)));
    if (mip >= pc.hzb_mips) return false;
    Texture2D<float4> h = T2[pc.hzb];
    float z = min(min(h.SampleLevel(S_MIN, lo, mip).x, h.SampleLevel(S_MIN, hi, mip).x),
                  min(h.SampleLevel(S_MIN, float2(lo.x, hi.y), mip).x, h.SampleLevel(S_MIN, float2(hi.x, lo.y), mip).x));
    return pc.f->near / max(q.w - r, pc.f->near) < z;
}
void emit(uint2 v, uint tris, bool second) {
    uint at; InterlockedAdd(pc.l->args[second ? 15 : 13], 1, at);
    uint total = second ? at + pc.l->args[13] : at;
    if (total >= MAX_CLUSTERS) return;
    pc.visible[total] = v;
    uint a = second ? 9 : 6;
    InterlockedMax(pc.l->args[a], min(at + 1, 256u));
    InterlockedMax(pc.l->args[a + 1], at / 256 + 1);
    InterlockedAdd(pc.l->args[16], tris);
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_clusters(uint3 g: SV_GroupID, uint t: SV_GroupIndex) {
    uint2 w = pc.chunks[g.x];
    Instance* i = pc.f->instances + w.x;
    Mesh* m = pc.f->meshes + i->mesh;
    Chunk* k = m->chunks + w.y;
    if (t >= k->count) return;
    uint ci = k->first + t;
    Cluster* c = m->clusters + ci;
    if (i->skinned != nullptr) { if (c->lod_error > i->lod_error || c->parent_error <= i->lod_error) return; }
    else if (err_px(i, c->lod_sphere, c->lod_error) > 1) return;
    else if (c->parent_error < 1e30 && err_px(i, c->parent_sphere, c->parent_error) <= 1) return;
    uint tris = c->counts >> 8 & 0xff;
    bool soft = i->skinned != nullptr || (i->flags & (I_TERRAIN | I_WIND)) != 0;
    float3 wc = obj_center(i, c->sphere); float r = c->sphere.w * i->scale;
    if (i->skinned != nullptr) { emit(uint2(w.x, ci), tris, false); return; }
    r += soft ? .25 : 0;
    if (!in_frustum(wc, r)) return;
    if (!soft && (pc.f->materials[i->materials[c->counts >> 16]].flags & M_TWO_SIDED) == 0) {
        int4 q = (int4(uint4(c->cone, c->cone >> 8, c->cone >> 16, c->cone >> 24) & 255) ^ 128) - 128;
        // 127 = keine gemeinsame Richtung. Achse wäre dann 0 und der Vergleich mit NaN je nach Treiber verschieden.
        float3 ax = normalize(float3(.00001, 0, 0) + float3(dot(i->m0.xyz, float3(q.xyz)), dot(i->m1.xyz, float3(q.xyz)), dot(i->m2.xyz, float3(q.xyz))));
        float3 v = wc - pc.f->cam;
        if (q.w < 127 && dot(v, ax) >= q.w / 127.0 * length(v) + r) return;
    }
    if (pc.f->reset == 0) {
        float3 pw = xform(i->p0, i->p1, i->p2, c->sphere.xyz);
        if (occluded(pw, r, true)) {
            uint at; InterlockedAdd(pc.l->args[14], 1, at);
            if (at < MAX_CLUSTERS) { pc.retry[at] = uint2(w.x, ci); InterlockedMax(pc.l->args[3], at / 64 + 1); }
            return;
        }
    }
    emit(uint2(w.x, ci), tris, false);
}

[shader("compute")] [numthreads(64, 1, 1)]
void cull_again(uint3 id: SV_DispatchThreadID) {
    if (id.x >= min(pc.l->args[14], MAX_CLUSTERS)) return;
    uint2 v = pc.retry[id.x];
    Instance* i = pc.f->instances + v.x;
    Cluster* c = (pc.f->meshes + i->mesh)->clusters + v.y;
    float r = c->sphere.w * i->scale + ((i->flags & (I_TERRAIN | I_WIND)) != 0 ? .25 : 0);
    if (!occluded(obj_center(i, c->sphere), r, false)) emit(v, c->counts >> 8 & 0xff, true);
}

// ---------------------------------------------------------------- Mesh-Shader
struct VOut {
    float4 pos: SV_Position;
    [[vk::location(0)]] float3 world: WORLD;
    [[vk::location(1)]] float3 normal: NORMAL;
    [[vk::location(2)]] float4 tangent: TANGENT;
    [[vk::location(3)]] float2 uv: UV;
    [[vk::location(4)]] float4 color: COLOR;
    [[vk::location(5)]] nointerpolation float3 shift: SHIFT; // Weg seit dem letzten Bild, in der Welt. Bewusst ohne Verlauf: interpoliert kommt er auf Intel an Kanten falsch an, dann verliert die Glättung dort ihr Gedächtnis
    [[vk::location(7)]] float3 local: LOCAL;
    [[vk::location(8)]] nointerpolation uint2 ids: IDS;
    [[vk::location(9)]] float3 rest: REST;       // Normale im Ruhezustand: wählt bei Figuren die Projektionsachsen
    [[vk::location(10)]] float3 rest_t: REST_T;
};
float3 wind(Frame* f, float3 w, float amount, float t) {
    if (amount <= 0) return 0;
    float g = vnoise(float3(w.xz * .22 - t * float2(.9, .35), t * .25)) * 2 - .35;
    float s = sin(t * 2.3 + w.x * 1.7 + w.z * 1.1) * .35 + sin(t * 5.1 + w.x * 4.1 + w.y * 3.3) * .16;
    return float3(.9, -.10, .4) * (g + s) * amount * f->wind;
}

[shader("mesh")] [outputtopology("triangle")] [numthreads(64, 1, 1)]
void ms(uint3 g: SV_GroupID, uint t: SV_GroupIndex, out OutputVertices<VOut, 64> verts, out OutputIndices<uint3, 124> tris) {
    uint n = g.y * 256 + g.x;
    bool second = pc.phase != 0;
    uint count = second ? pc.l->args[15] : pc.l->args[13];
    if (n >= count || n + (second ? pc.l->args[13] : 0) >= MAX_CLUSTERS) { SetMeshOutputCounts(0, 0); return; }
    uint2 v = pc.visible[n + (second ? pc.l->args[13] : 0)];
    Frame* f = pc.f;
    Instance* i = f->instances + v.x;
    Mesh* m = f->meshes + i->mesh;
    Cluster* c = m->clusters + v.y;
    uint nv = c->counts & 0xff, nt = c->counts >> 8 & 0xff;
    SetMeshOutputCounts(nv, nt);
    if (t < nv) {
        uint vi = m->cverts[c->vert_off + t];
        Vertex a = m->verts[vi];
        float3 p = a.pos, pp = a.pos; uint nn = a.normal, tt = a.tangent;
        if (i->skinned != nullptr) { SkinnedVertex s = i->skinned[vi]; p = s.pos; pp = s.prev; nn = s.normal; tt = s.tangent; }
        VOut o;
        o.color = unpack_u8(a.color);
        if (f->debug == 7) { uint h = (v.y * 2654435761u) ^ (v.x * 40503u); h ^= h >> 15; h *= 2246822519u; h ^= h >> 13; o.color = float4(unpack_u8(h).rgb, 0); }
        o.local = a.pos; o.rest = unpack_n(a.normal); o.rest_t = unpack_n(a.tangent & ~1u);
        float3 w = xform(i->m0, i->m1, i->m2, p), wp = xform(i->p0, i->p1, i->p2, pp);
        o.normal = xform_n(i->m0, i->m1, i->m2, unpack_n(nn));
        float3 tg = unpack_n(tt & ~1u);
        o.tangent = float4(normalize(float3(dot(i->m0.xyz, tg), dot(i->m1.xyz, tg), dot(i->m2.xyz, tg))), (tt & 1) != 0 ? -1 : 1);
        if ((i->flags & I_WIND) != 0) { w += wind(f, w, o.color.a, f->time); wp += wind(f, wp, o.color.a, f->time - f->dt); }
        if ((i->flags & I_TERRAIN) != 0) { float d = trail(f, w.xz).x; w.y -= d; wp.y -= d; }
        o.world = w;
        o.pos = mul(f->vp, float4(w, 1));
        o.shift = wp - w;
        o.uv = a.uv;
        o.ids = uint2(v.x, i->materials[c->counts >> 16]);
        verts[t] = o;
    }
    // 124 Dreiecke auf 64 Aufrufe verteilt
    for (uint k = t; k < nt; k += 64) { uint w = m->ctris[c->tri_off + k]; tris[k] = uint3(w & 255, w >> 8 & 255, w >> 16 & 255); }
}

// ---------------------------------------------------------------- Oberflächen
struct Surf { float3 base; float height; float3 n; float ao, rough, metal, mask; };

struct Proj { float2 uv; float2 dx, dy; };
Surf fetch(Layer l, float2 uv, float2 dx, float2 dy) {
    Surf s;
    float4 b = T2[NonUniformResourceIndex(l.base)].SampleGrad(S_ANISO, uv, dx, dy);
    float2 e = T2[NonUniformResourceIndex(l.norm)].SampleGrad(S_ANISO, uv, dx, dy).xy * 2 - 1;
    float4 o = T2[NonUniformResourceIndex(l.orm)].SampleGrad(S_ANISO, uv, dx, dy);
    s.base = b.rgb * l.tint.rgb; s.height = b.a;
    s.n = float3(e * l.bump, sqrt(saturate(1 - dot(e, e))));
    s.ao = o.r; s.rough = o.g * l.rough; s.metal = o.b * l.metal; s.mask = o.a;
    return s;
}
/// Echte Tiefe in der Textur: Sehstrahl durch das Höhenfeld verfolgen
float2 parallax(Layer l, float2 uv, float2 dx, float2 dy, float3 v, float dist) {
    float k = l.pom * l.tile * smoothstep(14, 5, dist);
    if (k <= 0) return uv;
    int n = int(lerp(20, 7, saturate(v.z)));
    float2 step = -v.xy / max(v.z, .22) * k / n; float h = 1, dh = 1.0 / n; float2 p = uv; float last = 1;
    float lod = max(0, .5 * log2(max(dot(dx, dx), dot(dy, dy)) * 4194304.0));
    for (int i = 0; i < n; i++) {
        float t = T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, p, lod).a;
        if (t >= h) { float w = (t - h) / max((t - h) + (h + dh - last), 1e-4); return p - step * w; }
        last = t; p += step; h -= dh;
    }
    return p;
}
/// Projektion entlang der beiden stärksten Achsen: keine UV-Nähte, halb so teuer wie drei Achsen
Surf biplanar(Layer l, float3 p, float3 n, float3 dpx, float3 dpy) {
    float3 a = abs(n);
    int3 ma = a.x > a.y && a.x > a.z ? int3(0, 1, 2) : a.y > a.z ? int3(1, 0, 2) : int3(2, 0, 1);
    int e = (ma.x + 1) % 3, g = (ma.x + 2) % 3; if (a[g] > a[e]) e = g;
    int3 me = e == 0 ? int3(0, 1, 2) : e == 1 ? int3(1, 0, 2) : int3(2, 0, 1);
    Surf s = fetch(l, float2(p[ma.y], p[ma.z]) * l.tile, float2(dpx[ma.y], dpx[ma.z]) * l.tile, float2(dpy[ma.y], dpy[ma.z]) * l.tile);
    Surf t = fetch(l, float2(p[me.y], p[me.z]) * l.tile + .37, float2(dpx[me.y], dpx[me.z]) * l.tile, float2(dpy[me.y], dpy[me.z]) * l.tile);
    float2 w = saturate((float2(a[ma.x], a[me.x]) - .5773) / (1 - .5773));
    w = pow(w, 1.0 / 1.5) + 1e-4;
    // Höhe entscheidet mit, dadurch greifen die Flächen ineinander statt zu verschwimmen
    float hs = s.height + w.x * 2, ht = t.height + w.y * 2, mx = max(hs, ht) - .25;
    w = max(float2(hs, ht) - mx, 0); w /= w.x + w.y;
    // Tangenten-Normalen in die jeweilige Ebene drehen
    float3 ns = 0, nt = 0;
    ns[ma.y] = s.n.x; ns[ma.z] = s.n.y; nt[me.y] = t.n.x; nt[me.z] = t.n.y;
    Surf o;
    o.base = s.base * w.x + t.base * w.y; o.height = s.height * w.x + t.height * w.y;
    o.n = normalize(n + ns * w.x + nt * w.y);
    o.ao = s.ao * w.x + t.ao * w.y; o.rough = s.rough * w.x + t.rough * w.y; o.metal = s.metal * w.x + t.metal * w.y; o.mask = s.mask * w.x + t.mask * w.y;
    return o;
}
/// Materiallage ohne UV: Projektion im Ruhezustand, dazu feine Struktur aus der Nähe und große Flecken aus der Ferne
Surf project(Layer l, uint flags, VOut v, Instance* i, float3 n, float3 t, float3 b, float3 dx, float3 dy, float dist) {
    float3 r = normalize(v.rest), p = v.local; float3x3 F = float3x3(1, 0, 0, 0, 1, 0, 0, 0, 1);
    bool grain = (flags & M_GRAIN) != 0 && v.uv.x > 1.5;
    if (grain) {
        // Holz: Achsen so drehen, dass die Fasern am Balken entlanglaufen. Nachbarbalken bekommen andere Stellen der Textur.
        float3 g = normalize(oct_dec(v.uv - 3)), a = normalize(cross(g, abs(g.y) > .8 ? float3(1, 0, 0) : float3(0, 1, 0)));
        F = float3x3(a, cross(g, a), g); p = mul(F, p); dx = mul(F, dx); dy = mul(F, dy); r = mul(F, r);
    }
    Surf s = biplanar(l, p, r, dx, dy);
    if (grain) s.base *= lerp(1, .62, smoothstep(.6, .9, abs(r.z)));
    float near = smoothstep(5, 1.4, dist * l.tile) * l.tint.a;
    if (near > .02) {
        // Derselbe Satz noch einmal viel feiner: Poren und Krümel, wo die Grundlage unscharf würde
        Layer q = l; q.tile = l.tile * 5.3; q.bump = l.bump * .75;
        Surf d = biplanar(q, p + 3.7, r, dx, dy);
        s.n = normalize(s.n + (d.n - r) * near * .8);
        s.base *= lerp(1, .72 + .56 * d.height, near * .7); s.ao *= lerp(1, d.ao, near * .6); s.rough = saturate(s.rough + (d.rough - s.rough) * near * .3);
    }
    if (l.tint.a > 0) { float big = fbm3(p * l.tile * .31 + 5, 3); s.base *= 1 + (big - .5) * .55 * l.tint.a; s.rough = saturate(s.rough + (big - .5) * .16 * l.tint.a); }
    if (grain) { s.n = mul(s.n, F); r = mul(r, F); }
    if (i->skinned != nullptr) {
        // Aus dem Ruhezustand in die Haltung drehen
        float3 rt = normalize(v.rest_t - r * dot(r, v.rest_t)), rb = cross(r, rt); float s3 = v.tangent.w;
        s.n = normalize(t * dot(s.n, rt) + b * s3 * dot(s.n, rb) + n * dot(s.n, r));
    } else s.n = normalize(float3(dot(i->m0.xyz, s.n), dot(i->m1.xyz, s.n), dot(i->m2.xyz, s.n)));
    return s;
}
Surf mix_surf(Surf a, Surf b, float t) {
    Surf o; o.base = lerp(a.base, b.base, t); o.height = lerp(a.height, b.height, t); o.n = normalize(lerp(a.n, b.n, t));
    o.ao = lerp(a.ao, b.ao, t); o.rough = lerp(a.rough, b.rough, t); o.metal = lerp(a.metal, b.metal, t); o.mask = lerp(a.mask, b.mask, t); return o;
}
/// Übergang nach Höhe: Schnee füllt zuerst Fugen, Gold bleibt auf Kanten stehen
float height_blend(float ha, float hb, float t, float sharp) { return saturate((t * 2 - 1 + (hb - ha) * (1 - abs(t * 2 - 1))) * sharp * .5 + .5); }

/// Zweite, feine Struktur über einer gescannten Fläche. Farbe relativ zum Mittel der Textur: Der Scan behält seinen Ton
void detail(inout Surf s, Layer l, float3 p, float3 n, float3 dx, float3 dy, float dist, float turn) {
    float3 mean = max(T2[NonUniformResourceIndex(l.base)].SampleLevel(S_REPEAT, float2(.5), 12).rgb * l.tint.rgb, .01); float3 add = 0;
    float k = smoothstep(38, 14, dist) * .85;
    if (k > .01) {
        Surf q = biplanar(l, p, n, dx, dy); add += (q.n - n) * k * 1.9;
        float3 v = lerp(float3(lum(q.base) / lum(mean)), q.base / mean, .45); s.base *= lerp(float3(1), clamp(pow(v, 1.35), .22, 2.2), k); s.ao *= lerp(1, q.ao, k * .8); s.height = lerp(s.height, q.height, k * .6); s.rough = saturate(s.rough + (q.rough - .75) * .5 * k);
    }
    k = smoothstep(9, 2.5, dist);
    if (k > .01) {
        // Noch einmal gedreht und viel kleiner: Körner, Risse und Poren bis auf Millimeter
        l.tile *= 4.7; Surf q = biplanar(l, p + 3.7, n, dx, dy); add += (q.n - n) * k * .9;
        s.base *= lerp(1, clamp(lum(q.base) / lum(mean), .35, 1.9), k * .75); s.ao *= lerp(1, q.ao, k * .7); s.height = saturate(s.height + (q.height - .5) * .3 * k);
    }
    s.n = normalize(s.n + add * turn);
}
/// Moospolster aus der mitgelieferten Textur, von weitem durch Polster und Flecken gegliedert
Surf moss_at(Frame* f, float3 p, float3 n, float3 dx, float3 dy, float dist, float mid) {
    Layer l; l.base = f->moss_base; l.norm = f->moss_norm; l.orm = f->moss_orm; l.tile = dist + (frac(dot(p, float3(311.7, 173.3, 257.1)) + (f->number % 8) * .618) - .5) * 14 > 19 ? .43 : 1.9; l.tint = 1; // Weit weg größer, sonst sieht man das Muster sich wiederholen
    l.rough = 1; l.metal = 0; l.bump = 1.2; l.pom = 0;
    Surf q = biplanar(l, p, n, dx, dy); float e = .035;
    if (dist < 34) { // Polster: Buckel von Handgröße
        float3 c = p * 4.1 + (fbm3(p * 1.7, 2) - .5) * 5; float h = fbm3(c, 3); float3 g = float3(fbm3(c + float3(.25, 0, 0), 3), fbm3(c + float3(0, .25, 0), 3), fbm3(c + float3(0, 0, .25), 3)) - h; q.n = normalize(q.n - g * 2.4 * smoothstep(34, 16, dist)); q.ao *= .35 + .85 * h; q.height = saturate(q.height * .75 + h * .3);
    }
    float w = vnoise(p * 1.3 + 31), z = fbm3(p * 2.9 + 17, 3);
    q.base *= lerp(float3(.30, .40, .30), float3(.66, .64, .42), saturate(z * 1.6 - .35)) * (.45 + 1.0 * mid) * lerp(float3(1), float3(1.15, .80, .55), smoothstep(.66, .84, w) * .7) * lerp(1, .25 + 1.5 * q.height * q.height, .75); return q;
}
/// Moos sitzt in Fugen und auf Absätzen, Flechten als Krusten auf offenen Flächen
void grow(Frame* f, inout Surf s, float3 p, float3 n, float3 dx, float3 dy, float ao, float amount, float dist, float braun) {
    float big = fbm3(p * .55 + 3, 3), mid = fbm3(p * 5.5 + 9, 3);
    float k = (big - .52) * 3.4 + (1 - ao) * 1.0 + (1 - s.ao) * .6 + (s.n.y - .1) * .55 + (mid - .5) * 1.5 + (amount - .5) * 1.5 - .15;
    if (k > .02) {
        Surf q = moss_at(f, p, n, dx, dy, dist, mid); q.base *= lerp(float3(1), float3(1.5, .85, .8), braun * smoothstep(.55, .75, vnoise(p * 1.7 + 31)));
        // Einzelne Triebe laufen über den Rand hinaus
        k = height_blend(s.height, q.height, saturate(k), 7);
        s.base = lerp(s.base, q.base, k * .96); s.rough = lerp(s.rough, q.rough, k); s.metal *= 1 - k; s.ao = lerp(s.ao, q.ao, k); s.n = normalize(lerp(s.n, q.n, k)); s.height = lerp(s.height, q.height, k);
    } else k = 0;
    // Flechten: Krusten mit hellem, ausgefranstem Rand, dazu viele kleine Tupfer
    float fr = dist < 20 ? (vnoise(p * 47) - .5) * .05 + (vnoise(p * 113) - .5) * .03 : 0; float c0 = fbm3(p * 7.5 + 40, 4) + fr, wo = smoothstep(.47, .60, vnoise(p * .8 + 60)), cr = smoothstep(.565, .590, c0) * wo * (1 - k) * saturate(amount * 1.4);
    float tu = dist < 26 ? smoothstep(.70, .74, vnoise(p * 23 + 5) + fr * 2) * smoothstep(.42, .6, vnoise(p * 1.9 + 21)) * (1 - k) * saturate(amount * 1.4) * smoothstep(26, 12, dist) : 0; cr = max(cr, tu * .8);
    if (cr > .01) {
        float w = vnoise(p * 1.1 + 5), korn = dist < 20 ? .72 + .56 * vnoise(p * 85) : 1; float3 c = w > .62 ? float3(.36, .235, .045) : w > .3 ? float3(.33, .35, .29) : float3(.17, .20, .10);
        s.base = lerp(s.base, c * korn * lerp(1.15, .85, smoothstep(.59, .66, c0)), cr * .78); s.rough = lerp(s.rough, .92, cr); if (dist < 14) s.n = normalize(s.n + (float3(vnoise(p * 70), vnoise(p * 70 + 7), vnoise(p * 70 + 13)) - .5) * .8 * cr);
    }
}

struct GOut {
    float4 albedo: SV_Target0;   // rgb, Verdeckung
    float4 normal: SV_Target1;   // Oktaeder
    float4 material: SV_Target2; // Rauheit, Metall, Durchscheinen, Sonderform
    float2 motion: SV_Target3;
    float4 emissive: SV_Target4;
};

[shader("fragment")]
GOut fs(VOut v, bool front: SV_IsFrontFace) {
    Frame* f = pc.f;
    Instance* i = f->instances + v.ids.x;
    Material m = f->materials[v.ids.y];
    // Verworfen wird erst ganz am Ende: Der Intel-Compiler verschiebt sonst das Auslesen von Eckwerten hinter das discard, wo sie auf schmalen Dreiecken Müll sind
    bool weg = false;
    if (i->dissolve > 0) {
        float d = fbm3(v.local * 26, 4) * 1.15;
        if (d < i->dissolve) weg = true;
    }
    // Was zwischen Kamera und Spielfigur steht, wird aufgelöst statt sie zu verdecken
    if (f->see_through > 0 && i->skinned == nullptr && (i->flags & I_TERRAIN) == 0) {
        float3 fw = -f->view[2].xyz, o = v.world - f->cam; float along = dot(o, fw), side = length(o - fw * along);
        float gone = smoothstep(1.15, .55, side) * smoothstep(f->see_through - .8, f->see_through - 1.3, along) * .94;
        gone = max(gone, !front && (m.flags & M_TWO_SIDED) == 0 && along < 6 ? 1 : smoothstep(1.5, .8, length(o))); // nie von innen in eine Mauer sehen
        if (gone > 0 && frac(52.9829189 * frac(dot(v.pos.xy + 5.588238 * (f->number % 8), float2(.06711056, .00583715)))) < gone) weg = true;
    }
    float3 dpx = ddx(v.world), dpy = ddy(v.world);
    float3 ng = normalize(cross(dpy, dpx));
    float3 n = normalize(v.normal);
    float3 view = f->cam - v.world; float dist = length(view); view /= dist;
    if (dot(ng, view) < 0) ng = -ng;
    if ((m.flags & M_TWO_SIDED) != 0 && !front) n = -n;
    float bias = exp2(f->mip_bias);
    float3 lpx = ddx(v.local) * bias, lpy = ddy(v.local) * bias;
    float3 t = normalize(v.tangent.xyz - n * dot(n, v.tangent.xyz)), b = cross(n, t) * v.tangent.w;
    float2 ux = ddx(v.uv) * bias, uy = ddy(v.uv) * bias;
    float3 emissive = 0;
    float sparkle = 0, sss = m.sss, special = 0;
    Surf s;

    if ((m.flags & M_TERRAIN) != 0) {
        // Boden: Neuschnee → festgetretener Schnee → Erde → Asche, nach Höhe verzahnt
        float2 p = v.world.xz; float2 tr = trail(f, p);
        float e = .035; float2 g = float2(trail(f, p + float2(e, 0)).x - trail(f, p - float2(e, 0)).x, trail(f, p + float2(0, e)).x - trail(f, p - float2(0, e)).x) / (2 * e);
        n = normalize(n + float3(g.x, 0, g.y));
        float2 px = dpx.xz * bias, py = dpy.xz * bias;
        float3 vt = float3(view.x, view.z, view.y);
        float2 uv = parallax(m.a, p * m.a.tile, px * m.a.tile, py * m.a.tile, vt, dist);
        // Zweite, gedrehte Lage gegen sichtbare Wiederholung
        float mv = smoothstep(.38, .62, fbm3(float3(p * .23, 3), 3));
        Surf s1 = fetch(m.a, uv, px * m.a.tile, py * m.a.tile);
        float2x2 R = float2x2(.819, -.574, .574, .819);
        Surf s2 = fetch(m.a, mul(R, uv) * .73 + .31, mul(R, px) * m.a.tile * .73, mul(R, py) * m.a.tile * .73);
        s2.n.xy = mul(transpose(R), s2.n.xy);
        s = mix_surf(s1, s2, mv); s.n = normalize(s.n);
        s.base *= .94 + .12 * fbm3(float3(p * .9, 9), 2);
        sparkle = m.sparkle * s.mask; sss = m.sss;
        bool schnee = m.sparkle > 0; // Wiese und Erde bekommen weder Harsch noch Eis
        // Kein Schnee ist überall gleich: alter und frischer Schnee, vom Wind geriffelter Harsch, vereiste Stellen
        float alt = fbm3(float3(p * .045, 1), 3), fl = fbm3(float3(p * .19, 5), 4);
        s.base *= lerp(schnee ? float3(.74, .80, .90) : float3(.86, .80, .72), schnee ? float3(1.03, 1.01, .98) : float3(1.08, 1.05, .96), smoothstep(.30, .62, alt * .6 + fl * .4));
        float harsch = !schnee ? 0 : smoothstep(.50, .60, fbm3(float3(p * .13 + 7, 2), 4) + (fl - .5) * .25);
        if (harsch > .01) {
            float2 wd = float2(.93, .37); float ph = dot(p, wd) * 21 + fbm3(float3(p * 1.3, 4), 3) * 13, sharp = sin(ph + .7 * sin(ph));
            float fade = smoothstep(38, 9, dist) * harsch;
            s.n.xy += wd * sharp * .20 * fade; s.base *= 1 - .10 * fade * (.5 - .5 * sin(ph + 1.2)); s.rough = lerp(s.rough, .46, harsch * .6); sparkle *= 1 - harsch * .6;
        }
        float eis = !schnee ? 0 : smoothstep(.605, .66, fbm3(float3(p * .33 + 23, 3), 4)) * smoothstep(.80, .93, n.y);
        if (eis > .01) { float g = eis * smoothstep(.65, .35, s.height); s.base = lerp(s.base, float3(.50, .63, .74), g * .75); s.rough = lerp(s.rough, .16, g); s.n = normalize(lerp(s.n, float3(0, 0, 1), g * .7)); }
        Layer pk; pk.base = f->packed_base; pk.norm = f->packed_norm; pk.orm = f->packed_orm; pk.tile = .62; pk.tint = 1; pk.rough = 1; pk.metal = 0; pk.bump = 1; pk.pom = 0;
        float pack = schnee ? max(tr.y, v.color.b) : 0;
        if (pack > .01) { Surf q = fetch(pk, p * pk.tile, px * pk.tile, py * pk.tile); float k = height_blend(s.height, q.height, pack * .85, 3); s = mix_surf(s, q, k); sparkle *= 1 - k * .7; }
        if (v.color.g > .01) {
            float2 up = parallax(m.b, p * m.b.tile, px * m.b.tile, py * m.b.tile, vt, dist);
            Surf q = fetch(m.b, up, px * m.b.tile, py * m.b.tile); float k = height_blend(s.height * .7 + .3, q.height, v.color.g, 4);
            // Am Rand taut der Schnee: dunkler und nasser
            float wet = saturate(v.color.g * 2.2) * (1 - k); s.base *= lerp(float3(1), schnee ? float3(.62, .70, .80) : float3(.72, .66, .58), wet); s.rough = lerp(s.rough, schnee ? .22 : .6, wet * .8);
            s = mix_surf(s, q, k); sss *= 1 - k; sparkle *= 1 - k;
            if (v.color.a > 0) { float gl = q.mask * k * v.color.a * (.55 + .45 * sin(f->time * 1.7 + vnoise(float3(p * 9, f->time * .5)) * 9)); emissive += float3(9, 1.9, .16) * gl * i->glow; }
        }
        // Von oben projiziert zieht sich die Höhe am Hang zu Streifen: dort zählt sie nicht mehr
        s.height = lerp(s.height, .5, smoothstep(.93, .74, n.y));
        if (!schnee && v.color.b > .02) {
            // Moosteppich: wächst zuerst in den Mulden der Textur
            float mid = fbm3(v.world * 4.3 + 11, 3), k = height_blend(s.height, .52, saturate(v.color.b * 1.15 + (mid - .5) * .8), 4) * m.moss * (1 - smoothstep(.2, .7, v.color.g));
            if (k > .01) {
                Surf q = moss_at(f, v.world, n, dpx * bias, dpy * bias, dist, mid); float3 mx = normalize(float3(1, 0, 0) - n * n.x), md = q.n - n; k = height_blend(s.height, q.height, saturate(k), 5);
                s.base = lerp(s.base, q.base * 1.15, k); s.rough = lerp(s.rough, q.rough, k); s.ao = lerp(s.ao, q.ao, k); sss = max(sss, .35 * k); s.height = lerp(s.height, q.height, k); s.n = normalize(lerp(s.n, float3(dot(md, mx), dot(md, cross(mx, n)), max(dot(q.n, n), .1)), k));
            }
        }
        s.n = normalize(s.n);
        // Ebene xz: Tangente x, Bitangente z
        float3 tx = normalize(float3(1, 0, 0) - n * n.x), bz = cross(tx, n);
        s.n = normalize(tx * s.n.x + bz * s.n.y + n * s.n.z);
        // Steile Stellen: Fels bricht durch, auf seinen Absätzen bleibt Schnee liegen
        float steep = m.c.tile > 0 ? smoothstep(.86, .60, n.y + (fbm3(v.world * .55, 3) - .5) * .22) : 0;
        if (steep > .01) {
            Surf q = biplanar(m.c, v.world, n, dpx * bias, dpy * bias);
            if (dist < 38) { Layer l = m.c; l.tile *= 3.7; detail(q, l, v.world + 5, n, dpx * bias, dpy * bias, dist, 1); }
            // Dunkle Wasserbahnen und Bewuchs
            float bahn = smoothstep(.52, .70, fbm3(v.world * float3(.9, .07, .9), 3)); q.base *= lerp(1, .52, bahn * .8); q.rough = lerp(q.rough, .5, bahn * .5);
            // Die Verdeckung sitzt an den Ecken des Höhenfelds und zieht sich am Hang in die Länge: hier zählt sie kaum
            if (m.moss > 0 && dist < 160) grow(f, q, v.world, n, dpx * bias, dpy * bias, lerp(.8, v.color.r, .2), m.moss, dist, schnee ? .75 : .12);
            float ledge = smoothstep(.62, .80, q.n.y + (q.height - .5) * -.3);
            float k = height_blend(s.height, q.height, steep, 3) * (1 - ledge * .92);
            s = mix_surf(s, q, k); sss *= 1 - k; sparkle *= 1 - k;
        }
        s.ao *= v.color.r;
    } else if ((i->flags & I_WIND) != 0 && dist > 22 && (m.flags & (M_UV_A | M_LAYER_B)) == 0) {
        // Nadeln und Halme aus der Ferne sind schmaler als ein Pixel: eine Projektion, ein Bild, Schnee im Mittel.
        // Davon gibt es Millionen, deshalb zählt hier jede Texturabfrage.
        float3 an = abs(normalize(v.rest)); bool top = an.y > an.x && an.y > an.z, side = !top && an.x > an.z;
        float2 q = top ? v.local.xz : side ? v.local.yz : v.local.xy, qx = top ? lpx.xz : side ? lpx.yz : lpx.xy, qy = top ? lpy.xz : side ? lpy.yz : lpy.xy;
        float4 c = T2[NonUniformResourceIndex(m.a.base)].SampleGrad(S_REPEAT, q * m.a.tile, qx * m.a.tile, qy * m.a.tile);
        s.base = c.rgb * m.a.tint.rgb * lerp(.82, 1.18, v.color.b) * lerp(float3(1), i->tint.rgb, i->tint.a) * lerp(.92, 1.08, i->variation);
        s.height = c.a; s.n = n; s.ao = v.color.r; s.rough = m.a.rough * .85; s.metal = 0; s.mask = 0;
        float cover = i->snow * m.snow_scale;
        if (cover > 0 && (m.flags & M_NO_SNOW) == 0) {
            float up = n.y + (c.a - .5) * -.25 + (vnoise(v.world * 5) * .875 - .5) * .55 + (v.color.r - 1) * .4;
            float k = max(smoothstep(1.02 - cover * .85, 1.22 - cover * .85, up), v.color.g); k = lerp(.06, .94, smoothstep(.15, .85, k));
            s.base = lerp(s.base, T2[f->snow_base].SampleLevel(S_REPEAT, float2(.5), 12).rgb, k); s.rough = lerp(s.rough, .8, k); sss = max(sss * (1 - k), .55 * k);
        }
    } else {
        if ((m.flags & M_UV_A) != 0) {
            float3 vt = float3(dot(view, t), dot(view, b), dot(view, n));
            float2 uv = m.a.pom > 0 ? parallax(m.a, v.uv * m.a.tile, ux * m.a.tile, uy * m.a.tile, vt, dist) : v.uv * m.a.tile;
            s = fetch(m.a, uv, ux * m.a.tile, uy * m.a.tile);
            if ((m.flags & M_CUT) != 0) {
                // In der Ferne franst der Rand zufällig aus, die Kantenglättung macht daraus weiche Kronen
                float fern = saturate(dist / 30); float z = frac(52.9829189 * frac(dot(v.pos.xy + 5.588238 * (f->number % 8), float2(.06711056, .00583715))));
                if (s.height < lerp(.5, lerp(.12, .42, z), fern)) weg = true;
                s.height = .5; special = LEAF * 4;
            }
            s.n = normalize(t * s.n.x + b * s.n.y + n * s.n.z);
        } else {
            s = project(m.a, m.flags, v, i, n, t, b, lpx, lpy, dist);
        }
        if (m.c.tile > 0 && dist < 38) {
            // Gescannte Flächen werden aus der Nähe unscharf: darüber liegt dann eine zweite, feine Struktur
            if (i->skinned != nullptr) detail(s, m.c, v.local, normalize(v.rest), lpx, lpy, dist, 0); else detail(s, m.c, v.world, n, dpx * bias, dpy * bias, dist, 1);
        }
        float schroff = 0;
        if ((m.flags & M_MOUNTAIN) != 0 && dist < 900) {
            // Berge aus der Nähe: derselbe Fels noch einmal kleiner, Rippen und Blöcke stechen durch den Schnee
            Layer l = m.a; float nah = smoothstep(900, 260, dist);
            l.tile = m.a.tile * 4.6; Surf q = biplanar(l, v.local + 11, n, lpx, lpy);
            s.n = normalize(s.n + (q.n - n) * 1.5 * nah); s.base *= lerp(1, .60 + .8 * q.height, nah); s.ao *= lerp(1, q.ao, nah);
            s.height = lerp(s.height, saturate(s.height * .45 + q.height * .55), nah);
            float z = fbm3(v.local * .045 + 7, 4), y = fbm3(v.local * float3(.21, .09, .21), 3);
            schroff = nah * (smoothstep(.50, .68, z) * .55 + smoothstep(.55, .70, y) * .35 + (q.height - .5) * .55);
            if (dist < 420) grow(f, s, v.world, n, dpx * bias, dpy * bias, .8, m.moss > 0 ? .35 : 0, dist, .75);
        }
        if ((m.flags & M_LAYER_B) != 0 && v.color.a > .004) {
            Surf q;
            if ((m.flags & M_UV_B) != 0) { q = fetch(m.b, v.uv * m.b.tile, ux * m.b.tile, uy * m.b.tile); q.n = normalize(t * q.n.x + b * q.n.y + n * q.n.z); }
            else q = project(m.b, 0, v, i, n, t, b, lpx, lpy, dist);
            s = mix_surf(s, q, height_blend(s.height, q.height, v.color.a, m.blend_sharp));
        }
        if (m.folds > 0 && dist < 26) {
            // Knitterfalten: flach verlaufende Grate, an Bund und Beugen dichter
            float3 q = v.rest_t * 0 + v.local * float3(1, .62, 1) * 7.5; q += (vnoise(q * .5) - .5) * 2.4; float e = .09;
            #define KNICK(o) (abs(vnoise(q + (o)) - .5) * 1.4 + abs(vnoise((q + (o)) * 2.3 + 9) - .5) * .55)
            float k0 = KNICK(float3(0)); float3 g = float3(KNICK(float3(e, 0, 0)), KNICK(float3(0, e, 0)), KNICK(float3(0, 0, e))) - k0; g /= e; float str = m.folds * .55 * smoothstep(26, 12, dist);
            float3 rn = normalize(v.rest); g -= rn * dot(g, rn);
            if (i->skinned != nullptr) { float3 rt = normalize(v.rest_t - rn * dot(rn, v.rest_t)), rb = cross(rn, rt); g = t * dot(g, rt) + b * v.tangent.w * dot(g, rb); } else g = float3(dot(i->m0.xyz, g), dot(i->m1.xyz, g), dot(i->m2.xyz, g));
            s.n = normalize(s.n - g * str); s.ao *= lerp(1, saturate(.45 + k0 * 1.5), str); s.base *= lerp(1, .62 + k0 * .95, str);
            // Verblichen, geflickt, unten nass und schmutzig
            float fl = fbm3(v.local * 3.1 + 40, 4); s.base *= lerp(float3(.70, .68, .66), float3(1.16, 1.14, 1.10), fl); if (i->skinned != nullptr) { float hem = smoothstep(.62, .12, v.local.y + (fl - .5) * .5); s.base = lerp(s.base, s.base * float3(.38, .34, .30), hem * .8); s.rough = lerp(s.rough, .55, hem * .5); }
        }
        if (m.wear > 0) {
            // Gebrauchsspuren: Dreck in den Winkeln, Wasserläufe unter dem Schnee, blank geriebene Kanten, Flecken
            float w1 = fbm3(v.local * 1.9 + 11, 4), w2 = fbm3(v.local * 8.5 + 3, 3);
            float dirt = saturate((1 - v.color.r) * 1.7 + (w1 - .54) * 1.7) * m.wear, edge = saturate((v.color.b - .66) * 2.6 + (w2 - .5) * .5) * m.wear;
            float run = smoothstep(.50, .72, fbm3(v.local * float3(7, .55, 7), 3) + (w1 - .5) * .3) * smoothstep(.5, .2, abs(n.y)) * m.wear;
            s.base *= lerp(float3(1), float3(.42, .37, .32), dirt * .85); s.base *= lerp(1, .58, run * .8); s.base = lerp(s.base, s.base * 1.45 + .012, edge * .7);
            s.rough = saturate(s.rough + dirt * .16 - run * .30 - edge * .08 + (w2 - .5) * .22 * m.wear);
        }
        if (m.moss > 0 && dist < 160) grow(f, s, v.world, n, dpx * bias, dpy * bias, v.color.r, m.moss, dist, i->snow > .05 ? .75 : .12);
        s.ao *= v.color.r;
        s.base *= lerp(.82, 1.18, v.color.b) * lerp(float3(1), i->tint.rgb, i->tint.a) * lerp(.92, 1.08, i->variation);
        if ((m.flags & M_RUNES) != 0) {
            // Gravur: Maske steckt im zweiten Satz, Glühen läuft die Klinge entlang
            float4 e = T2[NonUniformResourceIndex(m.b.base)].SampleGrad(S_ANISO, v.uv, ux, uy);
            s.base = lerp(s.base, float3(.95, .66, .28), e.r); s.metal = lerp(s.metal, 1, e.r); s.rough = lerp(s.rough, .22, e.r);
            s.base = lerp(s.base, float3(.02), e.b * .8); s.rough = lerp(s.rough, .6, e.b * .7);
            float run = saturate(i->glow * 1.6 - v.uv.x * .6);
            float pul = .75 + .25 * sin(f->time * 2.4 - v.uv.x * 14);
            emissive += float3(.10, .62, 1.7) * e.g * run * pul * 16;
        }
        if ((m.flags & M_EMBER) != 0) {
            float e = pow(saturate(fbm3(v.local * 60 + float3(0, f->time * .25, 0), 4) * 1.9 - .55), 2) * v.color.b;
            emissive += float3(8, 1.55, .12) * e * i->glow * 2.4;
        }
        emissive += m.emissive * i->glow * (m.glow_mask < 0 ? sq(v.color.b) : lerp(1, s.mask, m.glow_mask));
        // Automatischer Schnee auf allem, was nach oben zeigt
        float cover = i->snow * m.snow_scale;
        if (cover > 0 && (m.flags & M_NO_SNOW) == 0) {
            float3 sp = i->skinned != nullptr ? v.local : v.world; float2 p = sp.xz;
            float up = lerp(n.y, s.n.y, .35) + (s.height - .5) * -.25 + (fbm3(sp * 5, 3) - .5) * .55 + (v.color.r - 1) * .4 - schroff;
            float k = smoothstep(1.02 - cover * .85, 1.22 - cover * .85, up);
            // Grün ab 5/255: Schnee erzwungen. Darunter 0–4/255: unter einem Dach, dort bleibt es schneefrei
            k = v.color.g < .0177 ? k * saturate(1 - v.color.g * 63.75) : max(k, v.color.g);
            if (k > .003) {
                Layer sl; sl.base = f->snow_base; sl.norm = f->snow_norm; sl.orm = f->snow_orm; sl.tile = .9; sl.tint = 1; sl.rough = 1; sl.metal = 0; sl.bump = 1; sl.pom = 0;
                Surf q = fetch(sl, p * sl.tile, dpx.xz * bias * sl.tile, dpy.xz * bias * sl.tile);
                q.n = normalize(n + float3(q.n.x, 0, q.n.y) * .7);
                k = height_blend(s.height, q.height, k, 3); sparkle = q.mask * k; s = mix_surf(s, q, k); sss = max(sss * (1 - k), .55 * k); emissive *= 1 - k;
            }
        }
        if ((m.flags & M_CLOTH) != 0) special = 1;
        if ((m.flags & M_GEM) != 0) {
            // Edelstein: gebrochene Farbtiefe und innere Flächen
            float3 r = refract(-view, s.n, 1 / 1.7); float3 q = v.local * 420 + r * 3.1; float c = vnoise(q) * .6 + vnoise(q * 2.3) * .4;
            s.base = lerp(float3(.004, .10, .13), float3(.02, .42, .40), c); s.rough = .03; s.metal = 0;
            emissive += float3(.02, .55, .62) * pow(c, 3) * (1.2 + 5 * i->glow);
        }
    }
    if (f->water_map != NONE) {
        // Nasser Saum über dem Wasserspiegel, darunter grünlicher Belag
        float over = v.world.y - water_at(f, v.world.xz) - (vnoise(v.world * 2.7) - .3) * f->water_area.w;
        float wet = smoothstep(f->water_area.w, 0, over) * (sss > .3 ? .4 : 1);
        if (wet > .01) {
            s.base *= lerp(1, .42, wet); s.rough = lerp(s.rough, .20 + .3 * s.rough * s.rough, wet); sparkle *= 1 - wet;
            float alge = smoothstep(.05, -.35, over) * smoothstep(.35, .65, fbm3(v.world * 1.3, 3)); s.base = lerp(s.base, s.base * float3(.75, .95, .45) + float3(.004, .007, .001), alge * .8);
        }
    }
    for (uint k = 0; k < f->falls_n; k++) {
        // Rund um einen Wasserfall ist alles nass: im Vorhang selbst und wo die Gischt niedergeht
        Fall a = f->falls[k]; float3 r = v.world - a.base; if (dot(r.xz, r.xz) > 400) continue;
        float u = abs(dot(r.xz, float2(-a.dir.y, a.dir.x))) - a.width * .5, w = abs(dot(r.xz, a.dir) + .4), h = (v.world.y - a.top.y); float z = (vnoise(v.world * float3(1.3, .25, 1.3)) - .5) * 2.4 + (vnoise(v.world * 4.1) - .5) * .8;
        float nass = max(smoothstep(1.7, .2, max(u, w - 1.8) + z) * smoothstep(.6, -.2, h), smoothstep(6.5, 2, length(r) + z) * .85) * (sss > .3 ? .35 : 1); if (nass <= .01) continue;
        s.base *= lerp(1, .40, nass); s.rough = lerp(s.rough, .10 + .28 * s.rough, nass); s.n = normalize(lerp(s.n, n, nass * .25)); break;
    }
    // Normalen dürfen nicht hinter die Fläche zeigen
    float nv = dot(s.n, view); if (nv < .02) s.n = normalize(s.n + view * (.02 - nv));
    if (sparkle > 0) sparkle *= smoothstep(16, 2, dist);

    GOut o;
    o.albedo = float4(f->debug == 7 ? v.color.rgb : saturate(s.base), saturate(s.ao));
    o.normal = float4(oct_enc(s.n) * .5 + .5, oct_enc(ng) * .5 + .5);
    // Sonderform: 0 normal, .25 Stoff, .5–1 Glitzern
    o.material = float4(clamp(s.rough, .035, 1), saturate(s.metal), saturate(sss), sparkle > 0 ? .5 + .5 * saturate(sparkle) : special * .25);
    float2 ndc = v.pos.xy * f->res_inv * 2 - 1; float4 pc0 = mul(f->vp_prev, float4(v.world + v.shift, 1)); o.motion = (pc0.xy / pc0.w - (ndc - f->jitter * 2 * f->res_inv)) * .5;
    o.emissive = float4(emissive, 0);
    if (weg) discard;
    return o;
}

