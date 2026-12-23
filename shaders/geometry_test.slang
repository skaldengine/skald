// Prüfungen der Auswahl: Detailgrad, Blickfeld, Verdeckung.
#pragma once
#include "geometry_lists.slang"

/// Figuren können sich strecken und drehen: großzügigere Hülle. Halme und Spuren im Schnee bewegen sich ein wenig
float slack(Instance* i, Mesh* m) {
#ifdef OWN_ROOM
    // Ein Shader des Spiels darf Ecken verschieben, siehe own_cull.slang
    float more = i->reach;
#else
    const float more = 0;
#endif
    if (i->skinned != nullptr) return m->sphere.w * i->scale * 1.2 + more;
    return ((i->flags & (I_TERRAIN | I_WIND)) != 0 ? .25 : 0) + more;
}
/// Projizierter Fehler in Pixeln, konservativ aus dem nächsten Punkt der Hüllkugel. Eine Gruppe und ihr Ersatz rechnen
/// mit denselben Zahlen und müssen auf dasselbe Ergebnis kommen, sonst reißt die Fläche auf
float err_px(Instance* i, float4 sphere, float err) {
    precise float3 c = obj_center(i, sphere);
    precise float d = max(length(c - pc.f->cam) - sphere.w * i->scale, pc.f->near);
    precise float e = err * i->scale * pc.f->lod_px * i->lod_bias / d;
    return e;
}
/// Liegt die Kugel im Blickfeld?
bool in_frustum(float3 c, float r) {
    for (int k = 0; k < 5; k++)
        if (dot(pc.f->frustum[k].xyz, c) + pc.f->frustum[k].w < -r) return false;
    return true;
}
/// true = verdeckt. Prüft die Hüllkugel gegen die Tiefenpyramide (kleinster Wert = am weitesten weg).
bool occluded(float3 c, float r, bool prev) {
    float4x4 vp = prev ? pc.f->vp_prev : pc.f->vp_clean;
    float3 cam = prev ? pc.f->cam_prev : pc.f->cam;
    float3 d = c - cam;
    float dist = length(d);
    if (dist <= r * 1.05 + pc.f->near) return false;
    float4 q = mul(vp, float4(c, 1));
    if (q.w <= r) return false;
    float2 uv = q.xy / q.w * .5 + .5;
    float2 ext =
        r / sqrt(max(q.w * q.w - r * r, 1e-6)) * float2(length(float3(vp[0].xyz)), length(float3(vp[1].xyz))) * .5;
    float2 lo = saturate(uv - ext), hi = saturate(uv + ext);
    if (any(hi <= lo)) return false;
    float2 px = (hi - lo) * float2(pc.w->hzb_size);
    float mip = ceil(log2(max(max(px.x, px.y), 1)));
    if (mip >= pc.w->hzb_mips) return false;
    Texture2D<float4> h = T2[pc.w->hzb];
    float z = min(min(h.SampleLevel(S_MIN, lo, mip).x, h.SampleLevel(S_MIN, hi, mip).x),
        min(h.SampleLevel(S_MIN, float2(lo.x, hi.y), mip).x, h.SampleLevel(S_MIN, float2(hi.x, lo.y), mip).x));
    return pc.f->near / max(q.w - r, pc.f->near) < z;
}
/// Im letzten Bild verdeckt, dort, wo das Ding damals stand?
bool was_hidden(Instance* i, float4 s, float r) {
    return pc.f->reset == 0 && i->skinned == nullptr && occluded(xform(i->p0, i->p1, i->p2, s.xyz), r, true);
}
