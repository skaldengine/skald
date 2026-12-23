// Wo Wolken sind und wie dicht: Lageplan, Höhenprofil je Wolkenart, ausgefranst mit feinem Rauschen (nach Nubis).
#pragma once
#include "air.slang"
#include "noise.slang"

static const float EARTH = 6.36e6;
static const float CLOUD_EXT = .055; // Schwächung je Meter in dichter Wolke
static const float PLAN_SIZE = 26000, BIG_SIZE = 4600, FINE_SIZE = 540;

/// Höhe über der gekrümmten Erde. Die Kamera steht auf dem Scheitel
float bent(Frame* f, float3 p) {
    float2 q = p.xz - f->cam.xz;
    return p.y + dot(q, q) / (2 * EARTH);
}
/// Weg entlang d bis zur Höhe h, vorn und hinten. false: nie erreicht
bool shell(Frame* f, float3 d, float h, out float a, out float b) {
    float k = (1 - d.y * d.y) / (2 * EARTH), c = f->cam.y - h;
    a = b = 0;
    if (k < 1e-12) {
        a = b = -c / d.y;
        return true;
    }
    float q = d.y * d.y - 4 * k * c;
    if (q < 0) return false;
    // Ohne Auslöschung, auch wenn der Strahl fast senkrecht steht
    float s = sqrt(q), m = -.5 * (d.y + (d.y >= 0 ? s : -s));
    float t0 = m / k, t1 = abs(m) > 1e-9 ? c / m : 0;
    a = min(t0, t1);
    b = max(t0, t1);
    return true;
}

/// Wetterlage an einem Ort: Bedeckung, Art, Dichte, Schleier. Eine Front trennt altes und neues Wetter
float4 lage(Air* a, float2 q) {
    float k = smoothstep(-a->front_width, a->front_width, a->front.z - dot(q, a->front.xy));
    return lerp(a->cloud_a, a->cloud_b, k);
}
float remap(float x, float a, float b) { return saturate((x - a) / (b - a)); }
/// Höhenprofil. art: 0 Schichtwolke, .5 Haufenwolke, 1 Gewitterturm
float profile(float h, float art) {
    float schicht = remap(h, 0, .06) * remap(h, .30, .14);
    float haufen = remap(h, 0, .08) * remap(h, .72, .22);
    float turm = remap(h, 0, .05) * remap(h, 1, .78);
    return art < .5 ? lerp(schicht, haufen, art * 2) : lerp(haufen, turm, art * 2 - 1);
}

/// Dichte ohne Fransen, 0 bis 1. Grob genug, um leere Luft schnell zu durchqueren
float cloud_form(Frame* f, float3 p, float y, float mip, out float h) {
    Air* a = f->air;
    h = (y - a->cloud_low) / (a->cloud_high - a->cloud_low);
    if (h <= 0 || h >= 1) return 0;
    float2 q = p.xz - f->origin.xz;
    float4 w = lage(a, q);
    if (w.x <= .01) return 0;
    // Oben treibt der Wind die Wolke voraus. Ohne Böen, sonst schwankten die Türme mit jeder
    float2 zug = q - a->cloud_drift - a->cloud_lean * h;
    float4 plan = T2[a->plan].SampleLevel(S_REPEAT, zug / PLAN_SIZE, 0);
    // Eine geschlossene Decke hat keine Löcher
    float platz = max(remap(plan.r, .80 - w.x * .74, 1.02 - w.x * .62), saturate(w.x * 5 - 3.6) * .65);
    if (platz <= .01) return 0;
    float art = saturate(w.y + (plan.g - .5) * .5 * (1 - abs(w.y * 2 - 1)));
    float prof = profile(h / lerp(.55 + .45 * platz, 1, saturate(w.x * 1.6 - .8)), art);
    if (prof <= .01) return 0;
    float4 n = T3[a->noise].SampleLevel(S_REPEAT, float3(zug.x, y * 1.15, zug.y) / BIG_SIZE, mip);
    float knaeuel = n.g * .625 + n.b * .25 + n.a * .125;
    float d = remap(n.r, .92 * (1 - knaeuel) - .05, 1);
    float voll = saturate(platz * lerp(.62, 1.05, saturate(w.x)));
    // Schichtwolken sind geschlossen, Haufen quellen einzeln
    d = lerp(d, .5 + .5 * d, saturate(w.x * 2.2 - 1.2) * (1 - art * .55));
    return remap(d * prof, 1 - voll, 1) * voll;
}
/// Fransen in die Form schneiden: unten faserig, oben knollig. nah: 1 dicht vor der Kamera, 0 ab 400 m. Dort zählen
/// auch Fetzen, und im Inneren wechseln dichte mit lichten Stellen
float cloud_frayed(Frame* f, float3 p, float y, float form, float h, float mip, float nah = 0) {
    Air* a = f->air;
    float2 q = p.xz - f->origin.xz - a->cloud_drift * 1.06;
    float4 n = T3[a->fine].SampleLevel(S_REPEAT, float3(q.x, y - f->time * 1.5, q.y) / FINE_SIZE, mip);
    float k = n.r * .625 + n.g * .25 + n.b * .125;
    if (mip < 1) {
        // Von nahem zerfallen auch die Knollen noch einmal
        float3 u = float3(q.x, y - f->time * 2.5, q.y) / (FINE_SIZE * .23) + .37;
        float4 m = T3[a->fine].SampleLevel(S_REPEAT, u, mip);
        k += (m.r * .6 + m.g * .4 - .42) * .55 * (1 - mip);
    }
    if (nah > 0) {
        float3 u = float3(q.x, (y - f->time * 1.2) * .8, q.y) / (FINE_SIZE * .057) + .71;
        float4 m = T3[a->fine].SampleLevel(S_REPEAT, u, 0);
        k += (m.r * .5 + m.a * .5 - .45) * .7 * nah;
    }
    k = saturate((k - .20) * 1.7);
    k = lerp(k * n.a, 1 - k, saturate(h * 7));
    // Wo die Form schon ausläuft, blieben sonst lauter lose Krümel stehen
    k = max(k, .34 * smoothstep(.30, .04, form));
    // Der Rand ist scharf: Schon wenige Meter tief sieht man nichts mehr
    float r = saturate(remap(form, k * .80 * (1 - form * .45), 1) * (3 + 2 * nah));
    if (nah <= 0) return r;
    float3 u = float3(q.x, (y - f->time * 2) * 1.3, q.y) / (FINE_SIZE * .43) + .19;
    float2 m = T3[a->fine].SampleLevel(S_REPEAT, u, 0).ra;
    return r * lerp(1, .12 + 1.2 * smoothstep(.30, .72, m.x * .6 + m.y * .4 + (k - .5) * .25), nah * .9);
}
/// Was die Dichte an Schwächung bedeutet. Türme sind unten dichter als Schönwetterwolken
float cloud_ext(Air* a, float2 q, float d, float h) {
    return d * CLOUD_EXT * lage(a, q).z * lerp(.45, 1.15, saturate(h * 2.5));
}

/// Nebelbank im Tal, treibt mit dem Wind und reißt oben auf. Schwächung je Meter
float bank_at(Frame* f, float3 p) {
    Air* a = f->air;
    float h = (p.y - a->bank_y) / a->bank_h;
    if (a->bank <= 0 || h > 1.5 || h < -4) return 0;
    float2 q = p.xz - f->origin.xz - a->drift * .55;
    float2 w = T2[a->plan].SampleLevel(S_REPEAT, q / 5200, 0).ra;
    float dach = .35 + .95 * w.y;
    float3 r = float3(q.x, p.y * 1.6 - f->time * .35, q.y);
    float n = vnoise(r / 46) * .55 + vnoise(r / 19 + 7) * .28 + vnoise(r / 7.3 + 3) * .17;
    return a->bank * smoothstep(dach, dach - .75, h + (n - .5) * .9) * smoothstep(.12, .62, n * .75 + w.x * .4);
}
