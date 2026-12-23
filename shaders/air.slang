// Luft nach Hillaire 2020: Streuung an Molekülen und Dunst, Ozon, Durchlässigkeit und Mehrfachstreuung aus Tabellen.
// Längen in Kilometern.
#pragma once
#include "common.slang"
#include "math.slang"

static const float GROUND_R = 6360, TOP_R = 6460;
static const float2 TRANS_SIZE = float2(256, 64);
static const float MULTI_SIZE = 32;
static const float2 VIEW_SIZE = float2(256, 128);

/// Streuung und Schwächung je km in der Höhe h
struct AirAt {
    float3 ray;
    float mie;
    float3 ext;
};
AirAt air_at(Air* a, float h) {
    AirAt s;
    float m = exp(-h / 1.2) * a->haze;
    s.ray = float3(5.802, 13.558, 33.1) * 1e-3 * exp(-h / 8);
    s.mie = 3.996e-3 * m;
    s.ext = s.ray + 8.396e-3 * m + float3(.650, 1.881, .085) * 1e-3 * max(0, 1 - abs(h - 25) / 15) * a->ozone;
    return s;
}
float phase_ray(float c) { return 3 / (16 * PI) * (1 + c * c); }
/// Dunst streut stark nach vorn (Cornette-Shanks)
float phase_mie(float c) {
    const float g = .8, k = 3 / (8 * PI) * (1 - g * g) / (2 + g * g);
    return k * (1 + c * c) / pow(max(1 + g * g - 2 * g * c, 1e-4), 1.5);
}

/// Weg bis zur Kugel mit Radius r um den Erdmittelpunkt, -1 = trifft nicht. o: Höhe über dem Mittelpunkt, c: Kosinus
float sphere(float o, float c, float r) {
    float q = o * o * (c * c - 1) + r * r;
    if (q < 0) return -1;
    float s = sqrt(q), a = -o * c - s, b = -o * c + s;
    return a > 0 ? a : b;
}
bool hits_ground(float r, float c) { return c < 0 && r * r * (c * c - 1) + GROUND_R * GROUND_R >= 0; }

/// Zuordnung der Tabelle für die Durchlässigkeit (Bruneton): Zeile Höhe, Spalte Winkel
float2 trans_uv(float r, float c) {
    float H = sqrt(TOP_R * TOP_R - GROUND_R * GROUND_R), rho = sqrt(max(r * r - GROUND_R * GROUND_R, 0));
    float d = max(-r * c + sqrt(max(r * r * (c * c - 1) + TOP_R * TOP_R, 0)), 0);
    float lo = TOP_R - r, hi = rho + H;
    float2 u = float2((d - lo) / (hi - lo), rho / H);
    return (.5 + saturate(u) * (TRANS_SIZE - 1)) / TRANS_SIZE;
}
void trans_from(float2 uv, out float r, out float c) {
    uv = saturate((uv * TRANS_SIZE - .5) / (TRANS_SIZE - 1));
    float H = sqrt(TOP_R * TOP_R - GROUND_R * GROUND_R), rho = H * uv.y;
    r = sqrt(rho * rho + GROUND_R * GROUND_R);
    float lo = TOP_R - r, hi = rho + H, d = lo + uv.x * (hi - lo);
    c = d == 0 ? 1 : clamp((H * H - rho * rho - d * d) / (2 * r * d), -1, 1);
}
/// Wie viel Licht aus Richtung c in der Höhe r ankommt. Unter dem Horizont wirft die Erde weichen Schatten
float3 light_through(Air* a, float r, float c) {
    float horizon = -sqrt(max(1 - sq(GROUND_R / r), 0));
    float3 t = T2[a->trans].SampleLevel(S_LINEAR, trans_uv(r, max(c, horizon + 1e-4)), 0).rgb;
    return t * smoothstep(-.0055, .0055, c - horizon);
}
float3 multi_at(Air* a, float r, float c) {
    float2 uv = float2(c * .5 + .5, (r - GROUND_R) / (TOP_R - GROUND_R));
    return T2[a->multi].SampleLevel(S_LINEAR, (.5 + saturate(uv) * (MULTI_SIZE - 1)) / MULTI_SIZE, 0).rgb;
}
/// Licht, das hier zur Kamera gestreut wird, je km
float3 glow_at(Air* a, AirAt s, float r, float3 up, float3 d, float3 to, float3 light, float seen) {
    float c = dot(d, to), h = dot(up, to);
    return light * (light_through(a, r, h) * seen * (s.ray * phase_ray(c) + s.mie * phase_mie(c))
                       + multi_at(a, r, h) * (s.ray + s.mie));
}

/// Höhe der Kamera über dem Erdmittelpunkt
float eye_r(Frame* f) { return GROUND_R + max(f->air->altitude + f->cam.y, 5) * 1e-3; }

/// Himmelstabelle: rund um den Horizont liegen die Zeilen dichter
float2 view_uv(float3 d) {
    float l = asin(clamp(d.y, -1, 1));
    float v = .5 - .5 * sign(l) * sqrt(abs(l) / (PI * .5));
    v = (.5 + v * (VIEW_SIZE.y - 1)) / VIEW_SIZE.y;
    return float2(atan2(d.z, d.x) / (2 * PI) + .5, v);
}
float3 view_dir(float2 uv) {
    float v = .5 - saturate((uv.y * VIEW_SIZE.y - .5) / (VIEW_SIZE.y - 1));
    float l = sign(v) * sq(v * 2) * PI * .5, a = (uv.x - .5) * 2 * PI;
    return float3(cos(l) * cos(a), sin(l), cos(l) * sin(a));
}
/// Wolkenloser Himmel in Richtung d
float3 sky_air(Frame* f, float3 d) { return T2[f->air->view].SampleLevel(S_REPEAT, view_uv(d), 0).rgb; }
/// Licht von Sonne oder Mond in der Höhe y (Meter) der Szene
float3 key_at(Frame* f, float y) {
    if ((f->air->on & AIR_SKY) == 0) return f->sun_color;
    float r = GROUND_R + max(f->air->altitude + y, 5) * 1e-3;
    // Wolken und Gipfel glühen noch, wenn die Sonne unten schon fort ist
    return f->air->key_light * light_through(f->air, r, f->air->key_y);
}
