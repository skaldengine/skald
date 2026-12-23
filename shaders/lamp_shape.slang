// Eine Lampe für sich: Form, Bündelung, Projektorbild, und wie viel Licht an einem Ort ankommt.
#pragma once
#include "common.slang"
#include "math.slang"
#include "noise.slang"

/// Licht einer Lampe an einem Ort, von einem Punkt ihrer Fläche aus
struct Ray2Lamp {
    float3 dir; // zum Punkt auf der Lampe
    float dist;
    float3 e; // Beleuchtung einer Fläche, die genau dorthin blickt
    float free; // so weit muss der Weg frei sein
};

/// Auslaufen zur Reichweite hin
float fade_out(float d2, float range) { return sq(saturate(1 - sq(d2 / (range * range)))); }

/// Farbe des Projektorbilds oder Profils in Richtung d (von der Lampe weg)
float3 projected(Light l, float3 d, float blur) {
    float3 up = cross(l.dir, l.side);
    float c = dot(d, l.dir);
    if ((l.flags & LF_PROFILE) != 0) {
        float2 uv = float2(acos(clamp(c, -1, 1)) / PI, atan2(dot(d, up), dot(d, l.side)) / (2 * PI) + .5);
        return T2[NonUniformResourceIndex(l.tex)].SampleLevel(S_REPEAT, clamp(uv, .004, .996), 0).rgb;
    }
    if (c <= .01) return 0;
    float k = sqrt(max(1 - l.cone * l.cone, 1e-4)) / max(l.cone, .05); // Tangens des halben Winkels
    float2 uv = float2(dot(d, l.side), -dot(d, up)) / (c * k) * .5 + .5;
    float level = tex_level(l.tex, max(2 * k / max(blur, 1e-3), 4));
    return T2[NonUniformResourceIndex(l.tex)].SampleLevel(S_LINEAR, uv, level).rgb;
}
/// Bündelung und Bild. d: Richtung von der Lampe weg, blur: Größe der Quelle im Verhältnis zur Entfernung
float3 beam(Light l, float3 d, float blur) {
    float3 c = 1;
    if (l.cone > -1.5) c *= sq(smoothstep(l.cone, max(l.inner, l.cone + 1e-4), dot(d, l.dir)));
    if (l.tex != NONE && (l.kind == L_SPOT || l.kind == L_POINT || (l.flags & LF_PROFILE) != 0))
        c *= projected(l, d, blur);
    return c;
}

/// u: Stelle auf der Lampe, zweimal 0 bis 1
Ray2Lamp to_lamp(Light l, float3 p, float2 u) {
    Ray2Lamp r;
    float3 q = l.pos, up = cross(l.dir, l.side);
    float k = 1, own = 0, soft = 0; // Neigung der leuchtenden Fläche, Platz der Quelle selbst, Untergrenze für d²
    float3 tint = 1;
    switch (l.kind) {
    case L_POINT:
    case L_SPOT: {
        // Kugel: Stärke von ihrer Mitte, Weg zu einem Punkt auf der Scheibe, die man von p aus sieht
        float3 c = l.pos - p, t, b;
        float d2 = dot(c, c), d = sqrt(max(d2, 1e-8));
        basis(c / d, t, b);
        float s = sqrt(u.x) * l.radius, a = 2 * PI * u.y;
        q += t * s * cos(a) + b * s * sin(a);
        r.dir = q - p;
        r.dist = max(length(r.dir), 1e-4);
        r.dir /= r.dist;
        r.e = l.color * fade_out(d2, l.range) / (d2 + sq(l.radius)) * beam(l, -c / d, l.radius / d);
        r.free = r.dist - max(max(.03, l.radius * 1.2), l.gap);
        return r;
    }
    case L_RECT:
        q += l.side * (u.x * 2 - 1) * l.size.x + up * (u.y * 2 - 1) * l.size.y;
        // Das Bild steht aufrecht und seitenrichtig für den, der es ansieht
        if (l.tex != NONE && (l.flags & LF_PROFILE) == 0)
            tint = T2[NonUniformResourceIndex(l.tex)].SampleLevel(S_LINEAR, float2(u.x, 1 - u.y), 2).rgb;
        soft = l.size.x * l.size.y * .02;
        break;
    case L_DISC: {
        float s = sqrt(u.x), a = 2 * PI * u.y;
        q += l.side * s * cos(a) * l.size.x + up * s * sin(a) * l.size.x;
        soft = sq(l.size.x) * .02;
        break;
    }
    case L_TUBE: {
        q += l.side * (u.x * 2 - 1) * l.size.x;
        float3 c = q - p;
        c = normalize(c);
        k = sqrt(saturate(1 - sq(dot(c, l.side))));
        // Genau in der Verlängerung der Röhre zeigt nichts zur Seite
        float3 to = cross(c, l.side);
        q += to / max(length(to), 1e-6) * (u.y * 2 - 1) * l.radius;
        own = l.radius * 1.2;
        soft = sq(l.radius) + sq(l.size.x) * .005;
        break;
    }
    default: {
        // Vorn in u.x steckt das Stück, der Rest streut auf ihm: Sonst zeichnet eine große Fläche, die durch ein Loch
        // scheint, je Stück eine harte Kante, und ihr Licht springt mit der Zahl der Stücke, die man gerade sieht
        float at = u.x * l.patches_n;
        uint i = min(uint(at), l.patches_n - 1);
        Patch a = l.patches[i];
        float3 m = unpack_n(a.normal), t, b;
        q = a.pos;
        if (a.wide > 0) {
            basis(m, t, b);
            float s = sqrt(saturate(at - i)) * a.wide, w = 2 * PI * u.y;
            q += t * s * cos(w) + b * s * sin(w);
        }
        k = dot(m, normalize(p - q));
        soft = l.size.x;
        own = .02;
    }
    }
    r.dir = q - p;
    float d2 = max(dot(r.dir, r.dir), 1e-8);
    r.dist = sqrt(d2);
    r.dir /= r.dist;
    if (l.kind == L_RECT || l.kind == L_DISC) k = -dot(r.dir, l.dir);
    k = (l.flags & LF_BOTH) != 0 ? abs(k) : max(k, 0);
    r.e = l.color * tint * k * fade_out(d2, l.range) / (d2 + soft) * beam(l, -r.dir, .1);
    r.free = r.dist - max(max(.01, own), l.gap);
    return r;
}

/// Mitte der Lampe als Stelle auf ihr, siehe to_lamp()
float2 any_centre(Light l) { return float2(l.kind <= L_SPOT || l.kind == L_DISC ? 0 : .5, .5); }
/// Weicher Horizont: Eine große Kugel beleuchtet auch, was ihrer Mitte schon den Rücken kehrt
float facing(Light l, float3 p, float3 n, float3 d) {
    float c = dot(n, d);
    if (l.kind > L_SPOT) return saturate(c);
    float3 q = l.pos - p;
    float m = max(length(q), 1e-4);
    return c > 0 ? saturate(dot(n, q) / m + l.radius / max(m, l.radius)) : 0;
}

/// Leuchtdichte, wenn ein Strahl die sichtbare Fläche einer Lampe trifft. t: Entfernung, -1 = vorbei
float3 lamp_face(Light l, float3 o, float3 d, out float t) {
    t = -1;
    float3 up = cross(l.dir, l.side);
    float2 uv = 0;
    float dl = dot(d, l.dir);
    if (l.kind == L_RECT || l.kind == L_DISC) {
        float s = dot(l.pos - o, l.dir) / (abs(dl) < 1e-6 ? 1e-6 : dl);
        float3 q = o + d * s - l.pos;
        uv = float2(dot(q, l.side), dot(q, up)) / (l.kind == L_RECT ? l.size : l.size.xx);
        if (s <= 0 || (l.kind == L_RECT ? any(abs(uv) > 1) : dot(uv, uv) > 1)) return 0;
        t = s;
        if (dl > 0 && (l.flags & LF_BOTH) == 0) return 0;
    } else {
        // Kapsel um die Achse, ohne Länge eine Kugel
        float half = l.kind == L_TUBE ? l.size.x : 0;
        float3 a = l.pos - l.side * half, ba = l.side * half * 2, oa = o - a;
        float bb = max(dot(ba, ba), 1e-8), bd = half > 0 ? dot(ba, d) : 0, bo = half > 0 ? dot(ba, oa) : 0;
        float A = bb - bd * bd, B = bb * dot(d, oa) - bo * bd, C = bb * dot(oa, oa) - bo * bo - sq(l.radius) * bb;
        float h = B * B - A * C;
        if (h < 0) return 0;
        float s = (-B - sqrt(h)) / A, y = bo + s * bd;
        if (half > 0 && (y <= 0 || y >= bb)) {
            float3 oc = y <= 0 ? oa : o - (a + ba);
            B = dot(d, oc);
            h = B * B - dot(oc, oc) + sq(l.radius);
            if (h < 0) return 0;
            s = -B - sqrt(h);
        }
        if (s <= 0) return 0;
        t = s;
        return l.color * l.shine;
    }
    float3 c = l.color * l.shine * (l.cone > -1.5 ? beam(l, -d, .1) : float3(1));
    if (l.tex != NONE && (l.flags & LF_PROFILE) == 0 && l.kind == L_RECT)
        c *= T2[NonUniformResourceIndex(l.tex)].SampleLevel(S_LINEAR, float2(uv.x, -uv.y) * .5 + .5, 0).rgb;
    return c;
}
