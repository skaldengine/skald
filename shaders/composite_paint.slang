// Autolack beleuchten. Oben liegt der Klarlack: Er bekommt den Spiegelstrahl und spiegelt scharf. Was er durchlässt,
// trifft den Grundlack: dessen weicher Schein kommt mit dem Streulicht (indirect_ray in rt_parts.slang), die Sonne rechnet
// diese Datei. Flocken sind kleine Spiegel mit eigener Neigung.
#pragma once
#include "composite_surface.slang"

/// e: Normale der Flocke, oktaedrisch in x und y, und wie deutlich sie sich abhebt, siehe paint_done()
float3 paint(Frame* f, Pixel s, float3 e) {
    float nv = max(dot(s.n, s.v), .02), nl = dot(s.n, f->sun_dir);
    float3 fn = oct_dec(e.xy * 2 - 1);
    float base_a = max(s.sss * s.sss, .02), coat_a = max(s.rough * s.rough, .010);
    // Der Klarlack nimmt beim Hinein und beim Hinaus etwas weg
    float through = 1 - f_schlick(float3(.04), nv).x;
    // Im Schatten sieht jede Flocke ein anderes Stück Himmel
    float up = reflect(-s.v, fn).y - reflect(-s.v, s.n).y;
    float3 c = s.albedo * s.diff * lerp(float3(s.ao), float3(1), s.albedo * .45 * (1 - s.ao)) * through
        * (1 + e.z * clamp(up * 2.2, -.65, 1.4));
    float so = saturate(pow(nv + s.ao, exp2(-16 * s.rough - 1)) - 1 + s.ao);
    c += s.spec * env_brdf(float3(.04), s.rough, nv) * so;
    if (nl <= 0) return c;
    float3 sun = f->sun_color * s.sun * nl * saturate(nl * 1.35 + 2.1 * s.ao * s.ao - 1);
    float3 h = normalize(s.v + f->sun_dir);
    float nh = saturate(dot(s.n, h));
    float soft = d_ggx(nh, base_a), glint = min(d_ggx(saturate(dot(fn, h)), .07), 40);
    float metal = lerp(soft, glint, e.z) * v_smith(nv, nl, base_a);
    c += s.albedo * sun * lerp(1 / PI, metal, s.metal) * through * (1 - f_schlick(float3(.04), nl).x);
    return c + sun * d_ggx(nh, coat_a) * v_smith(nv, nl, coat_a) * f_schlick(float3(.04), dot(s.v, h));
}
