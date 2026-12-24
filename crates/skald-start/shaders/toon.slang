// Toon: light in clear bands, coloured shadows and a bright rim, like a drawn film. It lights the whole scene.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "toon"
//     at = "light"
// Ink lines on top are a second step: the shader `ink` in `skald docs shaders`.
struct Values {
    float3 shade = float3(.55, .6, .85); // colour of what lies in the shadow
    float bands = 3; // steps of the light that comes from around
    float soft = .03; // how wide the edge between light and shadow is
    float shine = .6; // highlights
    float rim = .35; // light along the edges
    float vivid = 1.15; // 1 keeps the colours, more makes them stronger
}

/// Brightness in even steps, the way the eye counts them
float3 bands(float3 c, float white, Values v) {
    float level = sqrt(max(dot(c, float3(.3, .6, .1)) / white, 1e-5)) * max(v.bands, 1);
    float tone = floor(level) + smoothstep(.5 - v.soft * 2, .5 + v.soft * 2, frac(level));
    return c * pow(max(tone, .35) / level, 2);
}

float3 light(Lit l, Values v) {
    float grey = dot(l.color, float3(.3, .6, .1));
    float3 color = max(lerp(float3(grey), l.color, v.vivid), 0);

    // The sun is either there or not
    float sun = smoothstep(.5 - v.soft, .5 + v.soft, l.lit * smoothstep(-.1, .4, dot(l.normal, l.sun_dir)));
    float3 around = bands(l.around, l.white, v) * lerp(v.shade, float3(1), sun);
    float3 c = color * (l.sun * sun * .8 + around);

    // A highlight with an edge: small on what is smooth, none on what is rough
    float3 middle = normalize(l.view + l.sun_dir);
    float spot = pow(saturate(dot(l.normal, middle)), exp2(3 + 6 * (1 - l.rough)));
    c += l.sun * sun * smoothstep(.5 - v.soft, .5 + v.soft, spot) * saturate(1 - l.rough * 1.3) * v.shine;
    // Metal shows what is around it
    c += l.mirror * l.metal;

    // Along the edge, where light arrives
    float edge = 1 - saturate(dot(l.normal, l.view));
    c += (l.sun * sun + around) * smoothstep(.68, .74, edge) * v.rim * (.3 + .7 * color);
    return c + l.glow;
}
