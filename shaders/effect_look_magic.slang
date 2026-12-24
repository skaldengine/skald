// Aussehen für Kampf und Zauber: Bogen eines Hiebs, Hülle eines Schilds, Blitz, Münze.
#pragma once
#include "effect_look_more.slang"
#include "effect_look_plane.slang"

/// Spur eines Hiebs: Die Schneide läuft im ersten Drittel des Lebens von rechts nach links, vorn ist -z der Quelle.
/// Außen ist sie scharf und fast weiß, nach innen reißt sie in Streifen, dann holt das Ende den Anfang ein
float4 arc(Look v) {
    float2 u;
    float a = hover(v, u), r = length(u);
    if (a < .004 || r > 1 || r < .2) discard;
    float s = v.k.y * 53, q = v.k.z, turn = max(abs(v.k.w), .1), t = .5 - atan2(u.x, u.y) / turn * sign(v.k.w);
    float head = 1 - pow(1 - saturate(q * 2.8), 2.4), tail = smoothstep(.16, 1, q) * .98;
    if (t < 0 || t > head || t < tail) discard;
    float along = (t - tail) / max(head - tail, .01), form = sin(3.1416 * saturate(t));
    // Dick in der Mitte des Bogens, spitz an beiden Enden
    float x = (.965 - r) / (.03 + .52 * form * (.35 + .65 * along));
    if (x < -.3 || x > 1) discard;
    float streak = vnoise(float3(r * 34, t * 2.2 + s, s)) * .6 + vnoise(float3(r * 83, t * 4 - q * 2, s + 7)) * .4;
    float edge = exp(-sq(x * 7)), body = sq(saturate(1 - x)) * sq(streak) * 1.9;
    float k = (edge * 1.5 + body * (1 - q)) * pow(saturate(along), 1.3) * smoothstep(0, .12, form);
    k *= smoothstep(1, .93, along) * .5 + .5;
    float o = saturate(v.color.a) * a;
    float3 c = lerp(v.color.rgb, v.color.rgb * .35 + lum(v.color.rgb) * .9, saturate(edge * along));
    return float4(c * k * o, saturate(k) * .12 * o);
}
/// Hülle aus Kraft: hell am Umriss, wandernde Adern, und ein Saum, wo sie Boden und Dinge schneidet
float4 husk(Look v) {
    float r = length(v.uv), behind = room(v);
    if (r > 1) discard;
    float up = sqrt(1 - r * r), front = behind + v.size * up;
    if (front < 0) discard;
    float3 p = float3(v.uv, up) * 2.1 + v.k.y * 29 + float3(0, -.3, .2) * pc.f->time;
    float n = fbm3(p, 3), vein = smoothstep(.05, 0, abs(n - .44)), rim = pow(1 - up, 2.6) * smoothstep(1, .985, r);
    float touch = min(front, abs(behind - v.size * up)), seam = exp(-touch / (.02 + v.size * .03));
    float k = rim * 1.1 + vein * (.05 + rim * .4) + seam * .7 + .015;
    float o = saturate(v.color.a);
    return float4(v.color.rgb * k * o, rim * .12 * o);
}
/// Gerade Stücke zwischen zufälligen Höhen, -1 bis 1
float jag(float x, float s) {
    float i = floor(x);
    return lerp(hash1(i * 1.37 + s), hash1((i + 1) * 1.37 + s), x - i) * 2 - 1;
}
float bolt_way(float y, float s) {
    return (jag(y * 3, s) * .5 + jag(y * 7 + 3, s + 9) * .24 + jag(y * 17, s + 21) * .10) * (1 - y * y);
}
/// Entladung mit einem Ast. Sie springt drei- bis viermal um, solange sie lebt. Mit `stretch` spannt sie sich entlang
/// ihres Wegs
float4 zap(Look v) {
    if (room(v) < 0) discard;
    float y = v.uv.y, s = floor(v.k.z * 4) * 7.7 + floor(v.k.y * 512), way = bolt_way(y, s);
    float d = abs(v.uv.x - way), from = hash1(s + 2) * 1.2 - .8, far = y - from;
    float twig = far > 0 && far < .7 ? abs(v.uv.x - way - (bolt_way(y, s + 40) * .8 + sign(jag(3, s)) * .5) * far) : 9;
    float k = smoothstep(.05, .012, d) * 2.4 + exp(-d * 13) * .5;
    k += (smoothstep(.03, .008, twig) * 1.2 + exp(-twig * 20) * .25) * (1 - far / .7);
    k *= saturate((1 - abs(v.uv.x)) * 5) * saturate((1 - abs(y)) * 9) * (.6 + .4 * hash1(s + 5));
    float3 c = lerp(v.color.rgb, float3(lum(v.color.rgb) * 1.3), saturate(k - 1) * .7);
    return float4(c * k * saturate(v.color.a), 0);
}
/// Münze: Scheibe aus Metall mit Rand und Prägung, die beim Drehen aufblinkt
float4 coin(Look v) {
    float r = length(v.uv);
    if (r > 1 || room(v) < -.01) discard;
    float3 n = normalize(v.key_dir), eye = to_eye(v);
    if (dot(n, eye) < 0) n = -n;
    float2 b = abs(v.uv);
    float mark = smoothstep(.07, .03, abs(max(b.x, b.y) - .30)) + smoothstep(.10, .06, abs(r - .84));
    float3 sun = pc.f->sun_dir, back = reflect(-eye, n);
    float3 c = v.sun * (saturate(dot(n, sun)) * .16 + pow(saturate(dot(back, sun)), 40) * 5);
    c += v.lamp * (saturate(dot(n, v.lamp_dir)) * .2 + pow(saturate(dot(back, v.lamp_dir)), 24) * 2.5);
    c += v.sky * lerp(.2, 1.5, saturate(back.y * .5 + .5));
    float a = saturate(v.color.a) * smoothstep(1, .94, r);
    return float4(v.color.rgb * c * (.85 - .3 * saturate(mark)) * a, a);
}
