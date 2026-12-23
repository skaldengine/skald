// Die Tabellen der Atmosphäre füllen. Die ersten beiden ändern sich nur mit dem Dunst, die anderen in jedem Bild.
#include "air.slang"
#include "cloud_shade.slang"
#include "view.slang"

struct Push {
    Frame* f;
    uint dst;
    uint3 size;
    float reach; // Ferne der letzten Schicht in km
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(8, 8, 1)]
void air_trans(uint3 id: SV_DispatchThreadID) {
    float r, c;
    trans_from((float2(id.xy) + .5) / TRANS_SIZE, r, c);
    float way = max(sphere(r, c, TOP_R), 0), dt = way / 40;
    float3 sum = 0;
    for (int i = 0; i < 40; i++) {
        float t = (i + .5) * dt, h = sqrt(r * r + t * t + 2 * r * c * t) - GROUND_R;
        sum += air_at(pc.f->air, h).ext * dt;
    }
    RW[pc.dst][id.xy] = float4(exp(-sum), 1);
}

/// Alles Licht, das öfter als einmal gestreut wurde: Reihe aus dem Anteil je Runde (Hillaire, Gleichung 10)
[shader("compute")] [numthreads(8, 8, 1)]
void air_multi(uint3 id: SV_DispatchThreadID) {
    Air* a = pc.f->air;
    float2 uv = saturate(float2(id.xy) / (MULTI_SIZE - 1));
    float sc = uv.x * 2 - 1, r = GROUND_R + .001 + uv.y * (TOP_R - GROUND_R - .002);
    float3 sun = float3(0, sc, sqrt(max(1 - sc * sc, 0))), first = 0, part = 0;
    for (int k = 0; k < 64; k++) {
        float y = 1 - (k + .5) / 32, w = k * 2.39996323, q = sqrt(max(1 - y * y, 0));
        float3 d = float3(cos(w) * q, y, sin(w) * q);
        bool ground = hits_ground(r, y);
        float way = sphere(r, y, ground ? GROUND_R : TOP_R), dt = way / 20;
        float3 tr = 1, l = 0, s1 = 0;
        for (int i = 0; i < 20; i++) {
            float3 p = float3(0, r, 0) + d * (i + .3) * dt;
            float pr = length(p);
            AirAt s = air_at(a, pr - GROUND_R);
            float3 st = exp(-s.ext * dt), sm = s.ray + s.mie, w1 = tr * (1 - st) / max(s.ext, 1e-7);
            l += w1 * sm * light_through(a, pr, dot(p / pr, sun)) / (4 * PI);
            s1 += w1 * sm;
            tr *= st;
        }
        if (ground) {
            float3 p = float3(0, r, 0) + d * way;
            float nl = saturate(dot(normalize(p), sun));
            l += tr * light_through(a, GROUND_R + .001, dot(normalize(p), sun)) * nl * .3 / PI;
        }
        first += l / 64;
        part += s1 / 64;
    }
    RW[pc.dst][id.xy] = float4(first / (1 - part), 1);
}

/// Einmal ringsum: der wolkenlose Himmel mit Sonne und Mond als Quellen
[shader("compute")] [numthreads(8, 8, 1)]
void air_view(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    Air* a = f->air;
    float3 d = view_dir((float2(id.xy) + .5) / VIEW_SIZE);
    float r = eye_r(f);
    bool ground = hits_ground(r, d.y);
    float way = sphere(r, d.y, ground ? GROUND_R : TOP_R);
    float3 tr = 1, l = 0;
    float last = 0;
    const int n = 32;
    for (int i = 0; i < n; i++) {
        float t1 = way * sq((i + 1.) / n), dt = t1 - last, t = last + dt * .4;
        last = t1;
        float3 p = float3(0, r, 0) + d * t;
        float pr = length(p);
        float3 up = p / pr;
        AirAt s = air_at(a, pr - GROUND_R);
        float3 st = exp(-s.ext * dt);
        float3 q = glow_at(a, s, pr, up, d, a->sun_dir, a->sun_light, 1)
            + glow_at(a, s, pr, up, d, a->moon_dir, a->moon_light, 1);
        l += tr * q * (1 - st) / max(s.ext, 1e-7);
        tr *= st;
    }
    if (ground) {
        float3 n0 = normalize(float3(0, r, 0) + d * way);
        float h = a->key_y < .01 ? a->key_y : dot(n0, f->sun_dir);
        l += tr * a->key_light * light_through(a, GROUND_R + .001, h) * saturate(h) * .12 / PI;
    } else
        // Eigenlicht der Nacht, am Horizont stärker, weil der Weg durch die Schicht länger ist
        l += lerp(lum(tr), tr, .15) * a->glow * float3(.42, .66, 1) * lerp(1, 2.4, pow(1 - saturate(d.y), 5));
    RW[pc.dst][id.xy] = float4(l, 1);
}

/// Luft zwischen Kamera und Ferne, je Schicht. Wolken werfen Schatten hinein: Strahlen bis zum Horizont. Den Nebel aus
/// [env] rechnet fog_beyond.slang, hier zählte er sonst doppelt
[shader("compute")] [numthreads(8, 8, 1)]
void air_far(uint3 id: SV_DispatchThreadID) {
    Frame* f = pc.f;
    Air* a = f->air;
    float3 d = ray_dir(f, (float2(id.xy) + .5) / float2(pc.size.xy));
    float r = eye_r(f), last = 0, tr = 1;
    float3 l = 0;
    // In der Dämmerung leuchten beide, sonst nur einer. So springt nichts, wenn der Mond die Sonne ablöst
    float dusk = smoothstep(.1, 0, a->sun_dir.y), open = min(f->sky_intensity, 1);
    float3 sun = a->sun_light * open, moon = a->moon_light * (open * dusk);
    bool day = a->sun_dir.y > -.22, night = dusk > 0 && a->moon_dir.y > -.1;
    for (uint z = 0; z < pc.size.z; z++) {
        float t1 = pc.reach * sq((z + 1.) / pc.size.z);
        const int n = 3;
        float dt = (t1 - last) / n;
        for (int i = 0; i < n; i++) {
            float t = last + (i + .5) * dt;
            float3 p = float3(0, r, 0) + d * t, w = f->cam + d * t * 1000;
            float pr = max(length(p), GROUND_R + .001);
            float3 up = p / pr;
            AirAt s = air_at(a, pr - GROUND_R);
            float seen = cloud_shade(f, w);
            float3 q = 0;
            if (day) q += glow_at(a, s, pr, up, d, a->sun_dir, sun, seen);
            if (night) q += glow_at(a, s, pr, up, d, a->moon_dir, moon, seen);
            float3 st = exp(-s.ext * dt);
            l += tr * q * (1 - st) / max(s.ext, 1e-7);
            tr *= lum(st);
        }
        last = t1;
        RW3[pc.dst][uint3(id.xy, z)] = float4(l, tr);
    }
}
