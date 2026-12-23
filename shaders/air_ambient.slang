// Umgebungslicht aus dem fertigen Himmel ringsum. Es steht danach in den Rahmendaten, als käme es aus [env].
#include "common.slang"
#include "math.slang"
#include "sky.slang"

struct Push {
    Frame* f;
};
[[vk::push_constant]] Push pc;

[shader("compute")] [numthreads(1, 1, 1)]
void air_ambient() {
    Frame* f = pc.f;
    float3 oben = 0, rand = 0, all = 0;
    float wo = 0, wr = 0, wa = 0;
    for (int y = 0; y < 8; y++)
        for (int x = 0; x < 32; x++) {
            float e = (y + .5) / 16 * PI, a = (x + .5) / 32 * 2 * PI;
            float3 d = float3(sin(e) * cos(a), cos(e), sin(e) * sin(a)), c = sky_map(f, d, 4);
            float w = sin(e), o = w * smoothstep(.3, .9, d.y), r = w * smoothstep(.35, .05, d.y);
            oben += c * o;
            rand += c * r;
            // Was von oben auf einen flachen Boden fällt, etwas zum Horizont hin geöffnet
            all += c * w * (d.y + .25);
            wo += o;
            wr += r;
            wa += w * (d.y + .25);
        }
    f->ambient = all / wa;
    if ((f->air->on & AIR_SKY) == 0) return;
    f->sky_zenith = oben / wo / max(f->sky_intensity, 1e-3);
    f->sky_horizon = rand / wr / max(f->sky_intensity, 1e-3);
    f->fog_color = f->sky_horizon;
}
