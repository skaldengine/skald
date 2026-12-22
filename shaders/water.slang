// Wasser: Wellen aus einer FFT, Wellenringe um Figuren, Oberfläche zeichnen, dann Spiegelung, Brechung, Schaum und Lichtnetze.
#include "trace.slang"

/// edge: 1 = Rand des Wassers, der Vorhang eines Falls reicht darüber hinaus. drop: gefallene Meter. turb: Unruhe hinter einem Fall. half: halbe Breite
struct WVert { float3 pos; float steep; float2 flow; float2 uv; float edge; float drop; float turb; float half; };
struct Water {
    WVert* verts; uint cols, rows;     // Band eines Flusses, leer bei einem See
    float3 pos; float waves; float2 size; float clear; float foam;
    float3 color; float murk; float3 absorb; float speed;
};
struct Set {
    uint depth, normal, sun, hdr_in, hdr_out, motion_out, fog;
    uint wdepth, wflow, wnormal, wuv, prev_hdr, prev_depth;
    uint3 wave_a, wave_b;              // je Kaskade: Auslenkung, Steigung
    uint ripple; float2 ripple_pos; float ripple_size; float under;
    uint river, ground; Fall* falls; uint falls_n;
};
struct Push { Frame* f; Water* w; float2* h0; Set* s; uint id, count, src, dst, dir; float patch_size; float2 corner; float2 shift; };
[[vk::push_constant]] Push pc;
static const uint N = 256;
/// Kantenlängen der drei Wellenfelder. Nicht ganzzahlig zueinander, damit sich nichts sichtbar wiederholt
static const float3 PATCH = float3(61, 17.3, 4.7);

// ---------------------------------------------------------------- Wellen
float2 cmul(float2 a, float2 b) { return float2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x); }
[shader("compute")] [numthreads(8, 8, 1)]
void spectrum(uint3 id: SV_DispatchThreadID) {
    int2 n = int2(id.xy); int2 m = select(n < int(N / 2), n, n - int(N)); float2 k = 2 * PI * float2(m) / pc.patch_size; float l = length(k);
    float2 a = pc.h0[id.y * N + id.x]; uint2 q = (N - id.xy) & (N - 1); float2 b = pc.h0[q.y * N + q.x]; b.y = -b.y;
    // Tiefes Wasser, kleine Wellen von der Oberflächenspannung getrieben
    float w = sqrt(9.81 * l + 7.4e-5 * l * l * l) * pc.f->time; float2 e = float2(cos(w), sin(w));
    float2 h = cmul(a, e) + cmul(b, float2(e.x, -e.y)), i = float2(-h.y, h.x); float2 u = l > 0 ? k / l : float2(0);
    if (any(m == -int(N / 2))) { h = 0; i = 0; }
    float2 dx = -i * u.x, dz = -i * u.y;                         // Verschiebung zur Seite: spitze Kämme
    float2 lap = -h * l * l, sx = i * k.x, sz = i * k.y, dxx = h * k.x * u.x, dzz = h * k.y * u.y;
    #define PACK(a, b) (a + float2(-(b).y, (b).x))
    RW[pc.src][id.xy] = float4(PACK(dx, dz), PACK(h, lap)); RW[pc.dst][id.xy] = float4(PACK(sx, sz), PACK(dxx, dzz));
}
groupshared float4 ga[N]; groupshared float4 gb[N];
void butterfly(uint a, uint b, float2 t) {
    float4 x = ga[b], y = gb[b]; x = float4(cmul(x.xy, t), cmul(x.zw, t)); y = float4(cmul(y.xy, t), cmul(y.zw, t));
    float4 u = ga[a], v = gb[a]; ga[a] = u + x; ga[b] = u - x; gb[a] = v + y; gb[b] = v - y;
}
[shader("compute")] [numthreads(128, 1, 1)]
void fft(uint3 g: SV_GroupID, uint i: SV_GroupIndex) {
    for (uint k = 0; k < 2; k++) { uint n = i * 2 + k, r = reversebits(n) >> 24; uint2 p = pc.dir == 0 ? uint2(n, g.x) : uint2(g.x, n); ga[r] = RW[pc.src][p]; gb[r] = RW[pc.dst][p]; }
    for (uint s = 1; s < N; s <<= 1) {
        GroupMemoryBarrierWithGroupSync();
        uint j = i & (s - 1), a = ((i & ~(s - 1)) << 1) | j; float w = PI * float(j) / float(s); butterfly(a, a + s, float2(cos(w), sin(w)));
    }
    GroupMemoryBarrierWithGroupSync();
    for (uint k = 0; k < 2; k++) { uint n = i * 2 + k; uint2 p = pc.dir == 0 ? uint2(n, g.x) : uint2(g.x, n); RW[pc.src][p] = ga[n]; RW[pc.dst][p] = gb[n]; }
}

/// Wellenringe: gedämpfte Wellengleichung in einem Feld, das mit der Kamera wandert. w zeigt hier auf die Tropfen
struct Drop { float2 pos; float size; float power; };
[shader("compute")] [numthreads(8, 8, 1)]
void ripples(uint3 id: SV_DispatchThreadID) {
    const uint R = 512; float2 sh = pc.shift; int2 p = int2(id.xy), o = int2(round(sh));
    // Ringe treiben mit der Strömung, an Stein und Ufer werden sie zurückgeworfen
    float4 fl = T2[pc.id].Load(int3(p, 0)); float2 c = float2(p) + float2(o) - fl.xy * pc.f->dt / pc.patch_size; if (T2[pc.dir].Load(int3(p, 0)).x <= 0) { RW[pc.dst][id.xy] = 0; return; }
    #define AT(q) (any((q) < 1) || any((q) > float(R) - 2) ? float2(0) : T2[pc.src].SampleLevel(S_LINEAR, ((q) + .5) / float(R), 0).xy)
    #define NB(q) (T2[pc.dir].Load(int3(clamp(p + (q), 0, int(R) - 1), 0)).x <= 0 ? v.x : AT(c + float2(q)).x)
    float2 v = AT(c); float s = NB(int2(1, 0)) + NB(int2(-1, 0)) + NB(int2(0, 1)) + NB(int2(0, -1));
    float h = (v.x * 2 - v.y + (s - 4 * v.x) * .24) * .986; float2 w = (float2(p) + .5) * pc.patch_size + pc.corner;
    Drop* d = (Drop*)pc.w; for (uint k = 0; k < pc.count; k++) { float2 q = (w - d[k].pos) / d[k].size; float r = dot(q, q); if (r < 6) h += d[k].power * (1 - r) * exp(-r); }
    h += (vnoise(float3(w * 9, pc.f->time * 7)) - .5) * saturate(fl.z * .5) * min(pc.f->dt * 60, 1) * .0035; // Unruhe im Kehrwasser
    float2 e = min(float2(p), float2(int(R) - 1 - p)) / 24; h *= saturate(min(e.x, e.y));
    RW[pc.dst][id.xy] = float4(clamp(h, -.3, .3), v.x, 0, 0);
}

// ---------------------------------------------------------------- Oberfläche
struct Wave { float2 slope; float lap; float fold; };
/// Steigung aller Wellenfelder an einer Stelle. Der Abstand bestimmt die Stufe, damit nichts flimmert
Wave waves_at(float2 p, float px, float amount) {
    Wave w = {}; float3 amp = float3(.050, .075, .085) * amount;
    [unroll] for (int c = 0; c < 3; c++) {
        float lod = log2(max(px / PATCH[c] * N, 1)); float2 uv = p / PATCH[c];
        float4 b = T2[NonUniformResourceIndex(pc.s->wave_b[c])].SampleLevel(S_REPEAT, uv, lod); w.slope += b.xy * amp[c]; w.fold += (b.z + b.w) * amp[c];
        w.lap += T2[NonUniformResourceIndex(pc.s->wave_a[c])].SampleLevel(S_REPEAT, uv, lod).w * amp[c];
    }
    return w;
}
/// Fließendes Wasser: zwei versetzte Phasen, damit das Muster nicht zerrt
Wave flow_waves(float2 p, float2 flow, float px, float amount) {
    float sp = length(flow); if (sp < .03) return waves_at(p, px, amount);
    float t = pc.f->time * .7, a = frac(t), b = frac(t + .5); float k = abs(a - .5) * 2;
    Wave u = waves_at(p - flow * (a - .5) / .7, px, amount), v = waves_at(p - flow * (b - .5) / .7 + 3.7, px, amount);
    float q = 1 / sqrt(sq(k) + sq(1 - k));  // Mischen soll die Wellen nicht flacher machen
    Wave w; w.slope = lerp(u.slope, v.slope, k) * q; w.lap = lerp(u.lap, v.lap, k) * q; w.fold = lerp(u.fold, v.fold, k); return w;
}
struct WOut { float4 pos: SV_Position; [[vk::location(0)]] float3 world: WORLD; [[vk::location(1)]] float4 flow: FLOW; [[vk::location(2)]] float4 uv: UV; [[vk::location(3)]] float3 n: NORMAL; [[vk::location(4)]] float half: HALF; };
/// Strömung aus der Simulation: x, z, Schaum, Wasserhöhe; w des zweiten Werts: wie weit sie hier gilt
float4 river_at(float2 xz, out float k) {
    k = 0; if (pc.s->river == NONE) return 0; float2 r = (xz - pc.s->ripple_pos) / pc.s->ripple_size + .5; float2 e = min(r, 1 - r) * 14; k = smoothstep(0, 1, min(e.x, e.y)); if (k <= 0) return 0; return T2[pc.s->river].SampleLevel(S_LINEAR, r, 0) * float4(1, 1, 1, k);
}
static const uint2 Q[6] = { uint2(0, 0), uint2(1, 0), uint2(1, 1), uint2(0, 0), uint2(1, 1), uint2(0, 1) };
float3 displace(Frame* f, float3 p, float amount) {
    float d = length(p - f->cam); float3 amp = float3(.050, .075, .085) * amount, o = 0;
    [unroll] for (int c = 0; c < 2; c++) { float3 v = T2[NonUniformResourceIndex(pc.s->wave_a[c])].SampleLevel(S_REPEAT, p.xz / PATCH[c], max(0, log2(max(d * .03 / PATCH[c] * N, 1)))).xyz; o += float3(v.x, v.z, v.y) * amp[c] * float3(.8, 1, .8); }
    return o * smoothstep(400, 60, d);
}
[shader("vertex")]
WOut water_vs(uint vi: SV_VertexID) {
    Frame* f = pc.f; Water* w = pc.w + pc.id; uint q = vi / 6; uint2 c = uint2(q % (w->cols - 1), q / (w->cols - 1)) + Q[vi % 6]; WOut o;
    if (w->verts == nullptr) {
        // See: Gitter, das unter der Kamera dicht ist und nach außen gröber wird
        float2 u = float2(c) / float2(w->cols - 1, w->rows - 1) * 2 - 1, mid = clamp(floor(f->cam.xz - w->pos.xz), -w->size * .5, w->size * .5);
        float2 r = u * (.12 + .88 * u * u) * max(w->size.x, w->size.y); float2 p = clamp(mid + r, -w->size * .5, w->size * .5) + w->pos.xz;
        o.world = float3(p.x, w->pos.y, p.y); o.flow = 0; o.uv = float4(p, 0, 0); o.half = 1; o.n = float3(0, 1, 0);
    } else {
        WVert v = w->verts[c.y * w->cols + c.x]; o.world = v.pos; o.flow = float4(v.flow, v.steep, v.edge); o.uv = float4(v.uv, v.drop, v.turb); o.half = v.half;
        // Normale aus den Nachbarn im Band
        WVert a = w->verts[max(c.y, 1u) * w->cols - w->cols + c.x], b = w->verts[min(c.y + 1, w->rows - 1) * w->cols + c.x], l = w->verts[c.y * w->cols + max(c.x, 1u) - 1], r = w->verts[c.y * w->cols + min(c.x + 1, w->cols - 1)];
        o.n = normalize(cross(r.pos - l.pos, b.pos - a.pos)); if (o.n.y < 0) o.n = -o.n;
    }
    float rk; o.world.y += river_at(o.world.xz, rk).w * (1 - saturate(o.flow.z * 3)); o.world += displace(f, o.world, w->waves) * (1 - saturate(o.flow.z * 1.5));
    o.pos = mul(f->vp, float4(o.world, 1)); return o;
}
struct FOut { float4 flow: SV_Target0; float4 n: SV_Target1; float4 uv: SV_Target2; };
[shader("fragment")]
FOut water_fs(WOut v) {
    if (T2[pc.s->depth].Load(int3(v.pos.xy, 0)).x > v.pos.z) discard;
    FOut o; o.flow = v.flow; o.n = float4(oct_enc(normalize(v.n)), v.half, pc.id + 1); o.uv = v.uv; return o;
}

// ---------------------------------------------------------------- Aussehen
/// Schaum: Blasennetz, das bei mehr Schaum zu einer Decke zusammenwächst
float bubbles(float2 p, float t) {
    float a = vnoise(float3(p * 2.1, t * .5)) - .5, b = vnoise(float3(p * 5.3 + 9, t * .8)) - .5, c = vnoise(float3(p * 13 + 3, t * 1.3)) - .5, e = vnoise(float3(p * 31, t * 2)) - .5;
    float netz = 1 - saturate(abs(a) * 5) * saturate(abs(b) * 5 + .15); return saturate(netz * .62 + b * .25 + c * .35 + e * .30 + .10);
}
float foam_pattern(float2 p, float2 flow, float t) {
    float sp = length(flow); if (sp < .03) return bubbles(p, t);
    float q = t * .45, a = frac(q), b = frac(q + .5); return lerp(bubbles(p - flow * (a - .5) / .45, t), bubbles(p - flow * (b - .5) / .45 + 5.3, t), abs(a - .5) * 2);
}
/// Stürzendes Wasser als Volumen. q: quer in Metern, Laufzeit, Tiefe hinter der Hülle in Metern; e: 1 = Rand; h: gefallene Meter
/// x: Dichte, y: wie weiß
float2 fall_rho(float3 q, float e, float h, float lauf, float seed, float fern) {
    bool fein = fern < .1;
    float auf = smoothstep(.2, 7, h), y = q.y - lauf; q.x += (vnoise(float3(q.x * .55, y * .16, seed)) - .5) * .9 * auf;
    // Der Fall teilt sich an der Kante in Stränge, die bis unten bestehen bleiben
    float strang = smoothstep(.22, .62, vnoise(float3(q.x * .95 + seed * 7, q.y * .035, seed)) * .75 + vnoise(float3(q.x * 2.7 + seed * 3, q.y * .06, seed + 5)) * .25);
    float gross = vnoise(float3(q.x * 1.5, y * .42, q.z * 1.6 + seed)); // Pakete, die gemeinsam fallen
    // Vorn steil, hinten lang auslaufend: Koordinate mit sich selbst verschoben
    float v = y + gross * 1.9, mitte = vnoise(float3(q.x * 3.6, v * .95, q.z * 3.4 + 9)), klein = vnoise(float3(q.x * 9.5, v * 2.1, q.z * 8 + 3)); klein = lerp(klein, .5, fern * .85); mitte = lerp(mitte, .5, fern * .35); float faden = fein ? vnoise(float3(q.x * 31, v * 1.5, q.z * 14 + 21)) * .6 + vnoise(float3(q.x * 64, v * 3.6, q.z * 25)) * .4 : .5;
    float w0 = lerp(.16, .52, smoothstep(0, 2.5, h)) + (vnoise(float3(q.x * .8, y * .25, seed + 31)) - .5) * .5 * auf, dick = lerp(.07, .36, auf) * (.55 + .75 * strang), schicht = exp(-sq((q.z - w0) / dick));
    float rand = 1 - smoothstep(.72, 1.12, abs(e) + (gross - .5) * .55 * auf + (mitte - .5) * .35), n = gross * .34 + mitte * .30 + klein * .20 + faden * .16;
    n = (n - .5) * 1.75 + .5; float weit = lerp(.24, .56 - .20 * strang, auf); float d = smoothstep(weit - .10 * fern, weit + lerp(.30, .46, fern), n) * schicht * rand * lerp(1, .22 + .95 * strang, auf);
    return float2(d * lerp(7, 6, auf), 0);
}
/// Wie weit ist es bis zum nächsten Stein? tmax, wenn keiner da ist
float free_way(Frame* f, float3 o, float3 d, float tmax) {
    RayQuery<RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES> q; RayDesc r; r.Origin = o; r.Direction = d; r.TMin = .02; r.TMax = tmax;
    q.TraceRayInline(TLAS[0], RAY_FLAG_NONE, 8, r); WALK(q, f) return q.CommittedStatus() == COMMITTED_NOTHING ? tmax : q.CommittedRayT();
}
float ggx_sun(float3 n, float3 v, float3 l, float a) { float3 h = normalize(v + l); float nl = saturate(dot(n, l)), nv = max(dot(n, v), .02); return nl * d_ggx(saturate(dot(n, h)), a) * v_smith(nv, nl, a) * (.02 + .98 * pow(1 - saturate(dot(v, h)), 5)); }

[shader("compute")] [numthreads(8, 8, 1)]
void shade_water(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f; int2 px = int2(id.xy); if (any(float2(px) >= f->res)) return;
    PREV_HDR = pc.s->prev_hdr; PREV_DEPTH = pc.s->prev_depth;
    float wz = T2[pc.s->wdepth].Load(int3(px, 0)).x; float2 uv = (float2(px) + .5) * f->res_inv; float3 d = ray_dir(f, uv);
    if (wz <= 0) {
        if (pc.s->under > 0) {
            // Kamera unter Wasser: alles versinkt in der Farbe des Wassers
            Water* u = pc.w; float z = T2[pc.s->depth].Load(int3(px, 0)).x; float t = z <= 0 ? 60 : length(world_of(f, uv, z) - f->cam);
            float3 tr = exp(-u->absorb * t); RW[pc.s->hdr_out][px] = float4(T2[pc.s->hdr_in].Load(int3(px, 0)).rgb * tr + u->color * (f->ambient + f->sun_color * .15) * (1 - exp(-u->murk * t)), 1);
        }
        return;
    }
    float4 nn = T2[pc.s->wnormal].Load(int3(px, 0)), fl = T2[pc.s->wflow].Load(int3(px, 0)); Water w = pc.w[uint(nn.w + .5) - 1]; float hw = max(nn.z, .1);
    float3 p = world_of(f, uv, wz), v = -d, gn = oct_dec(nn.xy); float dist = length(p - f->cam); float pxm = dist / f->lod_px / 2.2 / max(abs(d.y), .12);
    float steep = saturate(fl.z), sp = length(fl.xy); float2 xz = p.xz; float t = f->time; float4 lage = T2[pc.s->wuv].Load(int3(px, 0)); float2 suv = lage.xy;
    float2 bett = fl.xy; float rk; float4 fluss = river_at(xz, rk); rk *= smoothstep(.45, .25, steep); fl.xy = lerp(fl.xy, fluss.xy, rk); if (steep < .42) sp = length(fl.xy);

    // ---- Untergrund hinter dem Pixel: wie dick ist das Wasser?
    float bz = T2[pc.s->depth].Load(int3(px, 0)).x; float3 bp = bz > 0 ? world_of(f, uv, bz) : p + d * 60; float thick = max(p.y - bp.y, 0) * (1 - steep) + length(bp - p) * steep;

    // ---- Wellen
    float amount = w.waves * (1 + min(sp, 4) * .45) * smoothstep(0, .25, thick + steep); Wave wv = flow_waves(xz, fl.xy, pxm, amount);
    float2 sl = wv.slope; float ring = 0;
    if (pc.s->ripple != NONE) {
        float2 r = (xz - pc.s->ripple_pos) / pc.s->ripple_size + .5; if (all(r > .01) && all(r < .99)) { float e = 1.0 / 512; float hx = T2[pc.s->ripple].SampleLevel(S_LINEAR, r + float2(e, 0), 0).x - T2[pc.s->ripple].SampleLevel(S_LINEAR, r - float2(e, 0), 0).x, hz = T2[pc.s->ripple].SampleLevel(S_LINEAR, r + float2(0, e), 0).x - T2[pc.s->ripple].SampleLevel(S_LINEAR, r - float2(0, e), 0).x; float2 g = float2(hx, hz) / (2 * e * pc.s->ripple_size); sl += g; ring = length(g); }
    }
    if (rk > 0) { // Stau vor Steinen, Mulde dahinter
        float e = pc.s->ripple_size / 512, z; float2 g = float2(river_at(xz + float2(e, 0), z).w - river_at(xz - float2(e, 0), z).w, river_at(xz + float2(0, e), z).w - river_at(xz - float2(0, e), z).w) / (2 * e); sl += clamp(g, -1.2, 1.2) * smoothstep(.42, .2, steep) * .8;
    }
    float3 n = normalize(gn + float3(-sl.x, 0, -sl.y) * (1 - steep * .7)); if (dot(n, v) < .03) n = normalize(n + v * (.03 - dot(n, v)));
    bool hinten = dot(gn, v) < 0 && steep < .5; if (hinten) n = -n;

    // ---- Schaum: am Ufer, in Schnellen, auf brechenden Kämmen
    float ufer = (1 - rk * .85) * smoothstep(.16, .0, thick) * (.10 + min(sp, 2) * .34) * smoothstep(.36, .62, vnoise(float3(xz * .55, 3 + t * .05))), schnell = smoothstep(.06, .45, steep + (vnoise(float3(xz * 1.1, 7 + t * .15)) - .5) * .5 * smoothstep(.02, .1, steep)) * 1.15 + smoothstep(1.2, 3.5, sp) * .35, kamm = saturate(-wv.fold * 1.4 - .55);
    float fm = saturate((ufer + schnell + kamm + saturate(ring * 1.5 - .25) + lage.w * 1.1 + fluss.z * rk * .85) * w.foam) * smoothstep(.75, .42, steep);
    for (uint k = 0; k < pc.s->falls_n && steep < .4; k++) { Fall a = pc.s->falls[k]; float2 r = xz - a.base.xz; float l = length(float2(max(abs(dot(r, float2(-a.dir.y, a.dir.x))) - a.width * .4, 0), dot(r, a.dir) - .5)); fm = max(fm, saturate(1.25 * exp(-l * .42) + (vnoise(float3(r * .8 - normalize(r + .01) * t * 1.3, t * .4)) - .5) * .7 * exp(-l * .16))); } float schaum = 0;
    float3 fn = n; float korn = 1, wolke = 0;
    if (fm > .01) {
        // Dünner Schaum ist ein Netz aus Bläschen, dichter eine Decke mit Relief
        float b = foam_pattern(xz, fl.xy, t); schaum = pow(smoothstep(1.02 - fm, 1.50 - fm * .62, b + .10), 1.25) * saturate(fm * 2.0);
        float2 zug = xz * 1.7 - fl.xy * t * .8; wolke = saturate(fm * 1.25 + (b - .45) * .9 + (vnoise(float3(zug, t * .3)) + vnoise(float3(zug * 2.7 + 5, t * .5)) * .5 - .75) * 1.1 - .12);
        if (schaum > .02) { float e = .012 + pxm; float2 g = float2(foam_pattern(xz + float2(e, 0), fl.xy, t), foam_pattern(xz + float2(0, e), fl.xy, t)) - b; fn = normalize(n - float3(g.x, 0, g.y) * .05 / e); korn = lerp(.50, 1.08, smoothstep(.35, .95, b)); }
    }
    float fall = smoothstep(.42, .75, steep), glas = 1;
    // ---- Licht
    float3 o = p + n * (.01 + dist * .001); float2 bl = blue2(f, id.xy, 9); float3 tt, bb; basis(f->sun_dir, tt, bb); float rr = sqrt(bl.x) * f->sun_radius * .5;
    // Im Fall streut das Wasser das Licht: Schattenkanten laufen weich aus
    float3 sd = normalize(f->sun_dir + tt * rr * cos(6.2832 * bl.y) + bb * rr * sin(6.2832 * bl.y)); float sun = 0; uint sn = fall > .05 ? 4 : 1;
    for (uint i = 0; i < sn; i++) { float2 bs = frac(blue2(f, id.xy, 12) + float2(i * .5 + .25, i * .25)) - .5; sun += shadowed(f, o + (float3(-fl.y, 0, fl.x) / max(length(fl.xy), .1) * bs.x * 1.3 + float3(0, bs.y * 2.2, 0)) * fall, sd, .01, 300, 1) ? 0 : 1. / sn; }
    float3 sunc = f->sun_color * sun;
    uint s = seed_of(id.xy, f->number, 3);

    // ---- Brechung: was darunter liegt, verschoben, gefärbt und vom Lichtnetz überzogen
    float3 rn = normalize(mul((float3x3)f->view, n - gn)); float2 off = (rn.xy) * saturate(thick * .8) * .13 / (1 + dist * .06) * smoothstep(.6, .3, steep); float2 ru = clamp(uv + off, f->res_inv, 1 - f->res_inv);
    float rz = T2[pc.s->depth].SampleLevel(S_POINT, ru, 0).x; if (rz > wz) { ru = uv; rz = bz; }
    float3 rp = rz > 0 ? world_of(f, ru, rz) : p + d * 60; float weg = length(rp - p), tief = max(p.y - rp.y, 0); float3 fw = -float3(f->view[2].xyz);
    float3 unten = T2[pc.s->hdr_in].SampleLevel(S_LINEAR, ru, 0).rgb; float bvz = rz > 0 ? f->near / rz : f->fog_far; float4 fb = T3[pc.s->fog].SampleLevel(S_LINEAR, float3(ru, pow(saturate(bvz / f->fog_far), 1 / 2.2)), 0); unten = max(unten - fb.rgb, 0) / max(fb.a, .05);
    if (rz > 0 && tief > .02 && steep < .4) {
        // Wellen bündeln das Sonnenlicht: Krümmung mal Tiefe sagt, wie stark
        float2 cp = rp.xz + f->sun_dir.xz / max(f->sun_dir.y, .2) * tief; Wave cw = flow_waves(cp, fl.xy, max(pxm, tief * .012), max(w.waves, .5) * 1.25); float fk = clamp(1 / max(abs(1 + cw.lap * tief * .30), .16), .3, 5);
        float hell = T2[pc.s->sun].SampleLevel(S_LINEAR, ru, 0).x; float anteil = hell * lum(f->sun_color) * .32 / (hell * lum(f->sun_color) * .32 + lum(f->ambient) + 1e-4); unten *= lerp(1, fk, anteil * smoothstep(.02, .25, tief) * exp(-tief * .25));
    }
    float lang = weg + tief * .7; float3 tr = exp(-w.absorb * lang), sc = 1 - exp(-w.murk * lang);
    float ph = .6 + 1.6 * pow(saturate(dot(d, f->sun_dir)), 4); float3 innen = w.color * (sunc * .30 * ph + f->ambient) * (float3(.4) + .6 * tr);
    float3 c = unten * tr * (1 - sc) + innen * sc;
    // Luftblasen unter der Oberfläche: Wildwasser ist milchig hell
    if (fm > .02 && steep < .6) c = lerp(c, (w.color * 1.1 + float3(.115, .158, .148)) * (sunc * saturate(f->sun_dir.y) / PI + f->ambient), smoothstep(0, 1, wolke) * smoothstep(.02, .25, fm) * .55 * (1 - exp(-thick * 5)));

    // ---- Spiegelung
    float nv = saturate(dot(n, v)), F = .02 + .98 * pow(1 - nv, 5); if (hinten) F = nv < .66 ? 1 : .02 + .98 * pow(1 - nv, 5);
    if (schaum < .92 && F > .015) {
        // Unaufgelöste Wellen verbreitern das Spiegelbild
        float a = .02 + .09 * smoothstep(10, 160, dist) * w.waves; float3 r = reflect(d, normalize(n + (bl.y - .5) * float3(a, 0, 0) + (bl.x - .5) * float3(0, 0, a))); if (!hinten && r.y < .01 && steep < .4) r = normalize(float3(r.x, .01 + abs(r.y) * .2, r.z));
        Hit h = trace(f, o, r, 160, .004 + a * .2); float3 sp_ = h.sky ? sky_full(f, r, false) : limit(shade(f, h, r, s), f, 40);
        if (!h.sky) { float k = 1 - exp(-max(h.t - 8, 0) * f->fog_density * .5); sp_ = lerp(sp_, sky_base(f, normalize(float3(r.x, .05, r.z))) * .8, k); }
        c = lerp(c, sp_, F);
    } else c = lerp(c, f->ambient, F);
    if (fall < 1) c += (1 - fall) * limit(sunc * ggx_sun(n, v, f->sun_dir, .045 + .10 * smoothstep(5, 120, dist)), f, 45) * (1 - schaum);

    // ---- Schaum und Gischt streuen Licht nach allen Seiten
    if (schaum > .003) {
        float wr = saturate(dot(fn, f->sun_dir) * .70 + .30); float3 licht = sunc * (wr + .55 * pow(saturate(dot(d, f->sun_dir)), 3)) / PI + f->ambient * lerp(.45, 1, fn.y * .5 + .5); licht *= korn;
        Light l; float3 ld, e; float di; if (pick_light(f, p, n, s, l, ld, di, e, bl)) licht += e / PI * .8;
        c = lerp(c, float3(.70, .77, .79) * licht, saturate(schaum) * .88);
    }
    // ---- Rand läuft weich aus
    if (steep < .4) { float rd = smoothstep(0, .035, thick); c = lerp(unten, c, rd); } 
    if (fall > 0) {
        // Der Fall ist ein Volumen hinter der gezeichneten Hülle: Strahl hindurch, Wasser sammelt Licht und verdeckt
        float2 fd = normalize(fl.xy + 1e-4); float fs = sqrt(max(1 - steep * steep, 0)); float3 S = float3(-fd.y, 0, fd.x), T = float3(fd.x * fs, -steep, fd.y * fs), N = float3(fd.x * steep, fs, fd.y * steep);
        float h = lage.z, tempo = w.speed * 4.5, je = tempo / max(sp, .5), lauf = t * tempo, seed = nn.w * 1.7; float3 ld = float3(dot(f->sun_dir, S), dot(f->sun_dir, T) * je, -dot(f->sun_dir, N)) * .16;
        // Steine im Fall: darunter reißt der Vorhang auf, darüber staut und spritzt er
        float3 mitte = p - N * .42 + S * (vnoise(float3(suv.x * 3, suv.y * .8 - lauf, 4)) - .5) * .35; float auf = free_way(f, mitte, -T, 3.2), ab = free_way(f, mitte, T, .9); float luecke = smoothstep(3.2, .2, auf) * step(.05, auf) * lerp(1, .3, smoothstep(30, 65, dist)), prall = smoothstep(.9, .05, ab);
        float dw = -dot(d, N), len = min(1.15 / max(abs(dw), .28), 3.2), vor = dw > 0 ? 0 : -len; len = min(len, max(length(bp - p) - vor, 0)); if (vor < 0) len = min(len, dist);
        float fern_ = smoothstep(20, 60, dist); const int M = 14; float ds = len / M, tr_ = 1; float3 ls = 0; float ph2 = .55 + 1.5 * pow(saturate(dot(d, f->sun_dir)), 5);
        // Lampen und Feuer: ein ausgewähltes Licht je Bildpunkt, wie beim Schaum. Ohne das steht ein Fall in Höhlen und bei Nacht schwarz da
        float3 lampen = 0; { Light l; float3 ld_, e_; float di; if (pick_light(f, p, -d, s, l, ld_, di, e_, bl)) lampen = min(e_ / PI * .38, 3); }
        for (int k = 0; k < M && tr_ > .02; k++) {
            float a = vor + (k + blue2(f, id.xy, 5).x) * ds; float3 q = float3(suv.x + dot(d, S) * a, suv.y + dot(d, T) * a * je, a * dw + (dw > 0 ? 0 : 0)); float e = fl.w + dot(d, S) * a / hw, hh = max(h + dot(d, T) * a, 0);
            float rho = fall_rho(q, e, hh, lauf, seed, fern_).x * (1 - .82 * luecke) * (1 + 2.2 * prall); if (rho < .01) continue;
            float davor = fall_rho(q + ld, e, hh, lauf, seed, max(fern_, .1)).x; float sh = lerp(.10, 1, exp(-davor * .62)), aus = 1 - exp(-rho * ds * 1.7); ls += tr_ * aus * (sunc * sh * ph2 * .25 + (f->ambient + lampen) * lerp(.26, .92, exp(-davor * .5))); tr_ *= 1 - aus;
        }
        // An der Kante ist das Wasser noch glatt und durchsichtig, erst im Fall wird es weiß
        glas = smoothstep(1.3, .05, h + (vnoise(float3(suv.x * 2.2, suv.y * .6 - lauf, 8)) - .5) * 1.6) * smoothstep(1.02, .90, abs(fl.w)); float3 hinten_ = lerp(unten * lerp(1, .82, smoothstep(1.1, .7, abs(fl.w)) * .6), c, glas), weiss = ls * float3(.88, .92, .94);
        c = lerp(c, lerp(hinten_ * tr_ + weiss, c, glas * .55), fall);
    }

    float2 j = blue2(f, id.xy, 6) - .5; float vz = f->near / wz; float4 fg = T3[pc.s->fog].SampleLevel(S_LINEAR, float3(uv + j / float2(160, 90) * .8, pow(saturate(vz / f->fog_far), 1 / 2.2) - .5 / 72), 0); c = c * fg.a + fg.rgb;
    float fern = max(min(dist, 900) - f->fog_far, 0); c = lerp(c, sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8, 1 - exp(-fern * f->fog_density * .30));
    if (pc.s->under > 0) { float3 q = exp(-w.absorb * dist); c = c * q + w.color * (f->ambient + f->sun_color * .15) * (1 - exp(-w.murk * dist)); }
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
    // Die Kantenglättung soll der Oberfläche folgen, nicht dem Grund. Schaum wandert mit
    float3 lauf = fall > .5 ? float3(0, -sp * .9, 0) : float3(fl.x, 0, fl.y) * saturate(schaum * 1.5); float4 q = mul(f->vp_prev, float4(p - lauf * f->dt, 1)); float2 ndc = uv * 2 - 1; RW[pc.s->motion_out][px] = float4((q.xy / q.w - (ndc - f->jitter * 2 * f->res_inv)) * .5, 0, 0);
}
