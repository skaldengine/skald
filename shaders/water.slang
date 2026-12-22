// Wasser: Wellen aus einer FFT, Wellenringe um Figuren, Oberfläche zeichnen, dann Spiegelung, Brechung, Schaum und Lichtnetze.
#include "trace.slang"

struct WVert { float3 pos; float steep; float2 flow; float2 uv; float edge; float pad; };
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
    #define AT(q) (any((q) < 1) || any((q) > int(R) - 2) ? float2(0) : T2[pc.src].Load(int3(q, 0)).xy)
    int2 c = p + o; float2 v = AT(c); float s = AT(c + int2(1, 0)).x + AT(c - int2(1, 0)).x + AT(c + int2(0, 1)).x + AT(c - int2(0, 1)).x;
    float h = (v.x * 2 - v.y + (s - 4 * v.x) * .24) * .986; float2 w = (float2(p) + .5) * pc.patch_size + pc.corner;
    Drop* d = (Drop*)pc.w; for (uint k = 0; k < pc.count; k++) { float2 q = (w - d[k].pos) / d[k].size; float r = dot(q, q); if (r < 6) h += d[k].power * (1 - r) * exp(-r); }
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
struct WOut { float4 pos: SV_Position; [[vk::location(0)]] float3 world: WORLD; [[vk::location(1)]] float4 flow: FLOW; [[vk::location(2)]] float2 uv: UV; [[vk::location(3)]] float3 n: NORMAL; };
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
        o.world = float3(p.x, w->pos.y, p.y); o.flow = 0; o.uv = p; o.n = float3(0, 1, 0);
    } else {
        WVert v = w->verts[c.y * w->cols + c.x]; o.world = v.pos; o.flow = float4(v.flow, v.steep, v.edge); o.uv = v.uv;
        // Normale aus den Nachbarn im Band
        WVert a = w->verts[max(c.y, 1u) * w->cols - w->cols + c.x], b = w->verts[min(c.y + 1, w->rows - 1) * w->cols + c.x], l = w->verts[c.y * w->cols + max(c.x, 1u) - 1], r = w->verts[c.y * w->cols + min(c.x + 1, w->cols - 1)];
        o.n = normalize(cross(r.pos - l.pos, b.pos - a.pos)); if (o.n.y < 0) o.n = -o.n;
    }
    o.world += displace(f, o.world, w->waves) * (1 - saturate(o.flow.z * 1.5));
    o.pos = mul(f->vp, float4(o.world, 1)); return o;
}
struct FOut { float4 flow: SV_Target0; float4 n: SV_Target1; float2 uv: SV_Target2; };
[shader("fragment")]
FOut water_fs(WOut v) {
    if (T2[pc.s->depth].Load(int3(v.pos.xy, 0)).x > v.pos.z) discard;
    FOut o; o.flow = v.flow; o.n = float4(normalize(v.n), pc.id + 1); o.uv = v.uv; return o;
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
/// Stürzendes Wasser: Strähnen, die schneller fallen als das Wasser dazwischen. x: Dichte, yz: Steigung quer und längs
float strands(float2 uv, float t, float sp, float k) {
    float2 p = float2(uv.x, uv.y - t * sp); p.x += (vnoise(float3(uv.x * .8, uv.y * .35 - t * sp * .25, k)) - .5) * .7;
    float a = vnoise(float3(p.x * 1.5, p.y * .22, k)), b = vnoise(float3(p.x * 5.2, p.y * .55, k + 7)), c = vnoise(float3(p.x * 15, p.y * 1.3, k + 13)), e = vnoise(float3(p.x * 37, p.y * 4.2, k + 21));
    return a * .40 + b * .30 + c * .20 + e * .10;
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
    float4 nn = T2[pc.s->wnormal].Load(int3(px, 0)), fl = T2[pc.s->wflow].Load(int3(px, 0)); Water w = pc.w[uint(nn.w + .5) - 1];
    float3 p = world_of(f, uv, wz), v = -d, gn = normalize(nn.xyz); float dist = length(p - f->cam); float pxm = dist / f->lod_px / 2.2 / max(abs(d.y), .12);
    float steep = saturate(fl.z), sp = length(fl.xy); float2 xz = p.xz; float t = f->time; float2 suv = T2[pc.s->wuv].Load(int3(px, 0)).xy;

    // ---- Untergrund hinter dem Pixel: wie dick ist das Wasser?
    float bz = T2[pc.s->depth].Load(int3(px, 0)).x; float3 bp = bz > 0 ? world_of(f, uv, bz) : p + d * 60; float thick = max(p.y - bp.y, 0) * (1 - steep) + length(bp - p) * steep;

    // ---- Wellen
    float amount = w.waves * (1 + min(sp, 4) * .45) * smoothstep(0, .25, thick + steep); Wave wv = flow_waves(xz, fl.xy, pxm, amount);
    float2 sl = wv.slope; float ring = 0;
    if (pc.s->ripple != NONE) {
        float2 r = (xz - pc.s->ripple_pos) / pc.s->ripple_size + .5; if (all(r > .01) && all(r < .99)) { float e = 1.0 / 512; float hx = T2[pc.s->ripple].SampleLevel(S_LINEAR, r + float2(e, 0), 0).x - T2[pc.s->ripple].SampleLevel(S_LINEAR, r - float2(e, 0), 0).x, hz = T2[pc.s->ripple].SampleLevel(S_LINEAR, r + float2(0, e), 0).x - T2[pc.s->ripple].SampleLevel(S_LINEAR, r - float2(0, e), 0).x; float2 g = float2(hx, hz) / (2 * e * pc.s->ripple_size); sl += g; ring = length(g); }
    }
    float3 n = normalize(gn + float3(-sl.x, 0, -sl.y) * (1 - steep * .7)); if (dot(n, v) < .03) n = normalize(n + v * (.03 - dot(n, v)));
    bool hinten = dot(gn, v) < 0 && steep < .5; if (hinten) n = -n;

    // ---- Schaum: am Ufer, in Schnellen, auf brechenden Kämmen
    float ufer = smoothstep(.16, .0, thick) * (.10 + min(sp, 2) * .34) * smoothstep(.36, .62, vnoise(float3(xz * .55, 3 + t * .05))), schnell = smoothstep(.06, .45, steep + (vnoise(float3(xz * 1.1, 7 + t * .15)) - .5) * .5 * smoothstep(.02, .1, steep)) * 1.15 + smoothstep(1.2, 3.5, sp) * .35, kamm = saturate(-wv.fold * 1.4 - .55);
    float fm = saturate((ufer + schnell + kamm + saturate(ring * 1.5 - .25) + fl.w * 0) * w.foam); float schaum = 0;
    if (fm > .01) { float b = foam_pattern(xz * float2(1, 1), fl.xy, t); schaum = smoothstep(1 - fm, 1.25 - fm * .6, b + .12) * saturate(fm * 2.2); }
    float fall = smoothstep(.42, .75, steep), dichte = 0, streif = 1;
    if (fall > 0) {
        // uv.y ist Laufzeit: Alle Muster wandern überall gleich schnell hindurch
        float tempo = w.speed * 4.5;
        // Mehrere Schleier hintereinander, jeder fällt anders schnell
        float zack = vnoise(float3(suv.x * 1.1 + 3, suv.y * .55 - t * tempo * .5, 2)) * .5 + vnoise(float3(suv.x * 4, suv.y * 1.6 - t * tempo * .8, 6)) * .25;
        float rand = smoothstep(1.0, .80, abs(fl.w) + (zack - .30) * .75), s0 = strands(suv, t, tempo, 1), s1 = strands(suv * float2(1.3, 1) + 4, t, tempo * .72, 5), s2 = strands(suv * float2(.8, 1) + 9, t, tempo * 1.25, 9); float e = .03;
        float gx = strands(suv + float2(e, 0), t, tempo, 1) - s0; float3 quer = normalize(cross(gn, float3(0, 1, 0)) + 1e-4); n = normalize(n + quer * gx * 14);
        dichte = saturate(1 - (1 - smoothstep(.36, .66, s0)) * (1 - .75 * smoothstep(.40, .68, s1)) * (1 - .6 * smoothstep(.42, .70, s2))) * rand; dichte = saturate(dichte * w.foam);
        // Fallende Pakete mit hellem Kopf, dazwischen dünne Schleier; feine Fäden geben Tiefe
        float paket = vnoise(float3(suv.x * 1.9, suv.y * .75 - t * tempo * .95, 17)), fein = vnoise(float3(suv.x * 26 + paket * 3, suv.y * 1.1 - t * tempo * 1.1, 23)) * .6 + vnoise(float3(suv.x * 61, suv.y * 2.6 - t * tempo * 1.15, 29)) * .4;
        streif = lerp(.34, 1.28, saturate(smoothstep(.25, .75, s0) * .55 + smoothstep(.3, .75, fein) * .40 + (paket - .5) * .55)); schaum = lerp(schaum, dichte * (.62 + .38 * smoothstep(.3, .7, paket)), fall);
    }

    // ---- Licht
    float3 o = p + n * (.01 + dist * .001); float2 bl = blue2(f, id.xy, 9); float3 tt, bb; basis(f->sun_dir, tt, bb); float rr = sqrt(bl.x) * f->sun_radius;
    float sun = shadowed(f, o, normalize(f->sun_dir + tt * rr * cos(6.2832 * bl.y) + bb * rr * sin(6.2832 * bl.y)), .01, 300, 1) ? 0 : 1; float3 sunc = f->sun_color * sun;
    uint s = seed_of(id.xy, f->number, 3);

    // ---- Brechung: was darunter liegt, verschoben, gefärbt und vom Lichtnetz überzogen
    float3 rn = normalize(mul((float3x3)f->view, n - gn)); float2 off = (rn.xy) * saturate(thick * .8) * .13 / (1 + dist * .06); float2 ru = clamp(uv + off, f->res_inv, 1 - f->res_inv);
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

    // ---- Spiegelung
    float nv = saturate(dot(n, v)), F = .02 + .98 * pow(1 - nv, 5); if (hinten) F = nv < .66 ? 1 : .02 + .98 * pow(1 - nv, 5);
    if (schaum < .92 && F > .015) {
        // Unaufgelöste Wellen verbreitern das Spiegelbild
        float a = .02 + .09 * smoothstep(10, 160, dist) * w.waves; float3 r = reflect(d, normalize(n + (bl.y - .5) * float3(a, 0, 0) + (bl.x - .5) * float3(0, 0, a))); if (!hinten && r.y < .01 && steep < .4) r = normalize(float3(r.x, .01 + abs(r.y) * .2, r.z));
        Hit h = trace(f, o, r, 160, .004 + a * .2); float3 sp_ = h.sky ? sky_full(f, r, false) : limit(shade(f, h, r, s), f, 40);
        if (!h.sky) { float k = 1 - exp(-max(h.t - 8, 0) * f->fog_density * .5); sp_ = lerp(sp_, sky_base(f, normalize(float3(r.x, .05, r.z))) * .8, k); }
        c = lerp(c, sp_, F);
    } else c = lerp(c, f->ambient, F);
    c += limit(sunc * ggx_sun(n, v, f->sun_dir, .045 + .10 * smoothstep(5, 120, dist)), f, 45) * (1 - schaum);

    // ---- Schaum und Gischt streuen Licht nach allen Seiten
    if (schaum > .003) {
        float wr = saturate(dot(n, f->sun_dir) * .55 + .45); float3 licht = sunc * (wr + .55 * pow(saturate(dot(d, f->sun_dir)), 3)) / PI + f->ambient * lerp(.75, 1, n.y * .5 + .5);
        Light l; float3 ld, e; float di; if (pick_light(f, p, n, s, l, ld, di, e, bl)) licht += e / PI * .8;
        c = lerp(c, lerp(float3(.80, .86, .88), float3(.86, .89, .90) * streif, fall) * licht, saturate(schaum) * lerp(.88, .96, fall));
    }
    // ---- Rand läuft weich aus
    if (steep < .4) { float rd = smoothstep(0, .035, thick); c = lerp(unten, c, rd); } else c = lerp(unten, c, saturate(dichte * 1.3 + .12) * fall + (1 - fall));

    float2 j = blue2(f, id.xy, 6) - .5; float vz = f->near / wz; float4 fg = T3[pc.s->fog].SampleLevel(S_LINEAR, float3(uv + j / float2(160, 90) * .8, pow(saturate(vz / f->fog_far), 1 / 2.2) - .5 / 72), 0); c = c * fg.a + fg.rgb;
    float fern = max(min(dist, 900) - f->fog_far, 0); c = lerp(c, sky_base(f, normalize(float3(d.x, max(d.y, .02), d.z))) * .8, 1 - exp(-fern * f->fog_density * .30));
    if (pc.s->under > 0) { float3 q = exp(-w.absorb * dist); c = c * q + w.color * (f->ambient + f->sun_color * .15) * (1 - exp(-w.murk * dist)); }
    RW[pc.s->hdr_out][px] = float4(select(isfinite(c), max(c, 0), float3(0)), 1);
    // Die Kantenglättung soll der Oberfläche folgen, nicht dem Grund. Schaum wandert mit
    float3 lauf = fall > .5 ? float3(0, -sp, 0) : float3(fl.x, 0, fl.y) * saturate(schaum * 1.5); float4 q = mul(f->vp_prev, float4(p - lauf * f->dt, 1)); float2 ndc = uv * 2 - 1; RW[pc.s->motion_out][px] = float4((q.xy / q.w - (ndc - f->jitter * 2 * f->res_inv)) * .5, 0, 0);
}
