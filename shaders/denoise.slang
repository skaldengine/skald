// Entrauschen: erst über die Zeit sammeln, dann kantenbewusst glätten. Diffus, Spiegelung und Sonnenschatten zusammen.
#include "common.slang"

struct Push {
    Frame* f; uint depth, normal, material, motion, prev_depth, prev_normal;
    uint in_diff, in_spec, in_sun;       // verrauscht
    uint hist_diff, hist_spec, hist_sun; // letzter Frame
    uint hist_len;
    uint out_diff, out_spec, out_sun, out_len; uint step;
};
[[vk::push_constant]] Push pc;
Texture2D<float4> tx(uint i) { return T2[i]; }

[shader("compute")] [numthreads(8, 8, 1)]
void temporal(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f; int2 px = int2(id.xy);
    if (any(float2(px) >= f->res)) return;
    float z = tx(pc.depth).Load(int3(px, 0)).x;
    if (z <= 0) { RW[pc.out_diff][px] = 0; RW[pc.out_spec][px] = 0; RW[pc.out_sun][px] = float4(1, 0, 0, 0); RW[pc.out_len][px] = 0; return; }
    float2 uv = (float2(px) + .5) * f->res_inv; float3 p = world_of(f, uv, z);
    float3 ng = oct_dec(tx(pc.normal).Load(int3(px, 0)).zw * 2 - 1); float4 mt = tx(pc.material).Load(int3(px, 0));
    float3 d = tx(pc.in_diff).Load(int3(px, 0)).rgb, s = tx(pc.in_spec).Load(int3(px, 0)).rgb; float su = tx(pc.in_sun).Load(int3(px, 0)).x;

    // Nachbarschaft: räumliche Streuung und Grenzen gegen Nachziehen
    float3 dm = 0, sm = 0, s2 = 0; float d2 = 0, um = 0, u2 = 0, c = 0;
    for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
        int2 q = clamp(px + int2(x, y), int2(0), int2(f->res) - 1);
        float3 a = tx(pc.in_diff).Load(int3(q, 0)).rgb, b = tx(pc.in_spec).Load(int3(q, 0)).rgb; float u = tx(pc.in_sun).Load(int3(q, 0)).x;
        dm += a; d2 += sq(lum(a)); sm += b; s2 += b * b; um += u; u2 += u * u; c++;
    }
    dm /= c; sm /= c; um /= c; float dv = max(d2 / c - sq(lum(dm)), 0); float3 ss = sqrt(max(s2 / c - sm * sm, 0)); float us = sqrt(max(u2 / c - um * um, 0));

    // Vorherige Position mit vier geprüften Nachbarn
    float2 pu = uv + tx(pc.motion).Load(int3(px, 0)).xy; float2 q = pu * f->res - .5; int2 b0 = int2(floor(q)); float2 fr = q - float2(b0);
    float4 hd = 0, hs = 0; float2 hu = 0; float4 hl = 0; float ws = 0; float3 cam = f->cam_prev; float dist = length(p - f->cam);
    if (f->reset == 0) for (int k = 0; k < 4; k++) {
        int2 o = b0 + int2(k & 1, k >> 1); if (any(o < 0) || any(float2(o) >= f->res)) continue;
        float pz = tx(pc.prev_depth).Load(int3(o, 0)).x; if (pz <= 0) continue;
        float4 pw = mul(f->inv_vp_prev, float4((float2(o) + .5) * f->res_inv * 2 - 1, pz, 1)); pw /= pw.w;
        float3 pn = oct_dec(tx(pc.prev_normal).Load(int3(o, 0)).zw * 2 - 1);
        // Bewegte Figuren: Tiefe vergleichen, nicht Weltposition
        float mv = length(tx(pc.motion).Load(int3(px, 0)).xy * f->res);
        if (abs(dot(ng, pw.xyz - p)) > dist * .012 + mv * .004 + .006 || dot(pn, ng) < .6) continue;
        float w = ((k & 1) != 0 ? fr.x : 1 - fr.x) * ((k >> 1) != 0 ? fr.y : 1 - fr.y); w = max(w, 1e-3);
        hd += tx(pc.hist_diff).Load(int3(o, 0)) * w; hs += tx(pc.hist_spec).Load(int3(o, 0)) * w; hu += tx(pc.hist_sun).Load(int3(o, 0)).xy * w; hl += tx(pc.hist_len).Load(int3(o, 0)) * w; ws += w;
    }
    float n = 0; float2 mo = float2(lum(d), sq(lum(d)));
    if (ws > .01) {
        hd /= ws; hs /= ws; hu /= ws; hl /= ws; n = min(hl.x * 255, 40);
        // Diffus: nur bei deutlichem Lichtwechsel schneller nachführen (Feuer flackert)
        float hist = lum(hd.rgb), now = lum(dm); float ch = saturate(abs(hist - now) / max(sqrt(dv) * .9 + now * .5, 1e-5) - .55); n = lerp(n, min(n, 5), ch);
        float ad = max(1 / (n + 1), .035); d = lerp(hd.rgb, d, ad); mo = lerp(hl.yz * 0 + float2(hist, sq(hist) + hd.a), mo, ad);
        // Spiegelungen wandern anders als die Fläche: Verlauf auf Nachbarschaft begrenzen
        float tight = lerp(1.1, 3.2, smoothstep(.12, .6, mt.x)); hs.rgb = clamp(hs.rgb, sm - ss * tight, sm + ss * tight);
        float nsp = min(n, lerp(9, 30, smoothstep(.1, .6, mt.x))); s = lerp(hs.rgb, s, 1 / (nsp + 1));
        hu.x = clamp(hu.x, um - us * 1.1 - .03, um + us * 1.1 + .03); su = lerp(hu.x, su, max(1 / (n + 1), .07));
    }
    float vr = max(mo.y - sq(mo.x), 0); if (n < 5) vr = max(vr, dv) * (6 - n);
    RW[pc.out_diff][px] = float4(d, vr);
    RW[pc.out_spec][px] = float4(s, lum(ss) * lum(ss) / (n + 1));
    RW[pc.out_sun][px] = float4(su, us * us / (n * .3 + 1), 0, 0);
    RW[pc.out_len][px] = float4((n + 1) / 255, 0, 0, 0);
}

[shader("compute")] [numthreads(8, 8, 1)]
void atrous(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f; int2 px = int2(id.xy);
    if (any(float2(px) >= f->res)) return;
    float z = tx(pc.depth).Load(int3(px, 0)).x;
    float4 d0 = tx(pc.in_diff).Load(int3(px, 0)), s0 = tx(pc.in_spec).Load(int3(px, 0)); float2 u0 = tx(pc.in_sun).Load(int3(px, 0)).xy;
    if (z <= 0) { RW[pc.out_diff][px] = d0; RW[pc.out_spec][px] = s0; RW[pc.out_sun][px] = float4(u0, 0, 0); return; }
    float4 nn = tx(pc.normal).Load(int3(px, 0)); float3 n = oct_dec(nn.xy * 2 - 1); float r = tx(pc.material).Load(int3(px, 0)).x; float len = tx(pc.hist_len).Load(int3(px, 0)).x * 255;
    float ld = f->near / z; float3 p = world_of(f, (float2(px) + .5) * f->res_inv, z); float3 ng = oct_dec(nn.zw * 2 - 1);
    // Streuung leicht vorglätten
    float vd = 0, vu = 0; { float w = 0; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { int2 q = clamp(px + int2(x, y), int2(0), int2(f->res) - 1); float k = (2 - abs(x)) * (2 - abs(y)); vd += tx(pc.in_diff).Load(int3(q, 0)).a * k; vu += tx(pc.in_sun).Load(int3(q, 0)).y * k; w += k; } vd /= w; vu /= w; }
    float sd = 3.2 * sqrt(vd) + 1e-4 + lum(d0.rgb) * .02, ss = 2.6 * sqrt(s0.a) + 1e-4 + lum(s0.rgb) * .04, su = 2.2 * sqrt(vu) + .012;
    float3 d = d0.rgb, s = s0.rgb; float u = u0.x, wd = 1, wsp = 1, wu = 1, ad = d0.a, as = s0.a, au = u0.y;
    // Glatte Flächen behalten scharfe Spiegelbilder
    float reach = saturate(r * 4.5 - .12) * (pc.step <= 1 ? 1 : saturate(r * 3 - .3 * log2(float(pc.step)) * .5));
    float2 jit = pc.step > 1 ? (blue2(f, id.xy, pc.step) - .5) * float(pc.step) * .7 : 0;
    for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
        // Weite Schritte kommen mit 12 statt 24 Nachbarn aus
        if ((x == 0 && y == 0) || (pc.step > 1 && abs(x) + abs(y) > 2)) continue;
        int2 q = px + int2(round(float2(x, y) * float(pc.step) + jit)); if (any(q < 0) || any(float2(q) >= f->res)) continue;
        float qz = tx(pc.depth).Load(int3(q, 0)).x; if (qz <= 0) continue;
        float3 qp = world_of(f, (float2(q) + .5) * f->res_inv, qz);
        float k = exp(-(x * x + y * y) * .28);
        float wz = exp(-abs(dot(ng, qp - p)) / (ld * .0035 + .0015)); float3 qn = oct_dec(tx(pc.normal).Load(int3(q, 0)).xy * 2 - 1); float c = saturate(dot(n, qn));
        float wn = pow(c, 28); float b = k * wz;
        if (b < 1e-4) continue;
        float4 qd = tx(pc.in_diff).Load(int3(q, 0)); float w = b * wn * exp(-abs(lum(qd.rgb) - lum(d0.rgb)) / sd); d += qd.rgb * w; wd += w; ad += qd.a * w * w;
        if (reach > 0) { float4 qs = tx(pc.in_spec).Load(int3(q, 0)); float qr = tx(pc.material).Load(int3(q, 0)).x; w = b * reach * pow(c, lerp(500, 40, saturate(r * 1.6))) * exp(-abs(qr - r) * 14) * exp(-abs(lum(qs.rgb) - lum(s0.rgb)) / ss); s += qs.rgb * w; wsp += w; as += qs.a * w * w; }
        if (pc.step <= 4) { float2 qu = tx(pc.in_sun).Load(int3(q, 0)).xy; w = b * wn * exp(-abs(qu.x - u0.x) / su); u += qu.x * w; wu += w; au += qu.y * w * w; }
    }
    RW[pc.out_diff][px] = float4(d / wd, ad / (wd * wd));
    RW[pc.out_spec][px] = float4(s / wsp, as / (wsp * wsp));
    RW[pc.out_sun][px] = float4(u / wu, au / (wu * wu), 0, 0);
}
