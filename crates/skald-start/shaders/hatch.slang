// Hatch: the scene as a pen drawing. Strokes lie on the surfaces, and the darker it is, the more there are.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "hatch"
//     at = "light"
// The sky stays as it is: give the scene a plain one.
struct Values {
    float3 paper = float3(.93, .9, .82); // colour of the paper
    float3 ink = float3(.07, .06, .09); // colour of the pen
    float wash = .35; // how much of the colours stays, like thin watercolour
    float size = 6; // distance of two strokes, in pixels
    float bright = 1; // more leaves more paper
}

/// How much ink lies here. at: place on the surface, one stroke per unit. dark: 0 to 1
float strokes(float2 at, float dark) {
    if (dark <= 0) return 0;
    // The hand is not a ruler: strokes bend, swell and end
    float bend = (noise(float3(at * float2(.11, .35), 1)) - .5) * 1.4;
    float swell = noise(float3(at * float2(.25, .9), 7)) * .5 + .6;
    float mid = abs(frac(at.y + bend) - .5) * 2, wide = dark * swell;
    return 1 - smoothstep(wide - .25, wide + .25, mid);
}

float3 light(Lit l, Values v) {
    // As dark as the engine would paint it, without the colour of the material weighing too much
    float3 usual = l.color * (l.sun * l.lit * saturate(dot(l.normal, l.sun_dir)) + l.around) + l.mirror;
    float grey = dot(l.color, float3(.3, .6, .1));
    float bright = dot(usual, float3(.3, .6, .1)) / max(lerp(grey, 1, .4), .05) / l.white;
    float dark = saturate(1 - sqrt(max(bright, 0)) * 1.6 * v.bright);

    // On the side the surface faces most. The distance of the strokes doubles with the way to the eye, softly
    float3 a = abs(l.normal);
    float2 on = a.y > max(a.x, a.z) ? l.world.xz : a.x > a.z ? l.world.zy : l.world.xy;
    float level = log2(max(l.distance * v.size * .0012, 1e-4)), whole = floor(level);
    float ink = 0;
    for (int k = 0; k < 2; k++) {
        float2 at = on / exp2(whole + k);
        float one = strokes(rotate(at, 35), saturate(dark * 1.5 - .15));
        one = max(one, strokes(rotate(at, -50), saturate(dark * 1.8 - .8)));
        one = max(one, strokes(rotate(at, 80), saturate(dark * 2.4 - 1.6)));
        ink += one * (k == 0 ? 1 - (level - whole) : level - whole);
    }
    // The outline of what turns away from the eye
    ink = max(ink, smoothstep(.8, .9, 1 - saturate(dot(l.normal, l.view))));
    float3 wash = l.color / max(grey, .05) * saturate(grey * 2 + .4);
    float3 paper = v.paper * lerp(float3(1), wash, v.wash);
    return lerp(paper, v.ink, saturate(ink)) * l.white * .8 + l.glow;
}
