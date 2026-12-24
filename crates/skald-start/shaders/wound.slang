// Wound: blood creeps in from the edges, veins beat, colours fade. The less life, the more. Over the whole picture.
//
// scenes/start.toml:
//     [[screen]]
//     shader = "wound"
// In a script, in tick(dt), 0 is unhurt and 1 is dying:
//     world:screen("wound", { hurt = 1 - hero.hp / hero.max_hp })
struct Values {
    float hurt = 0; // 0 is unhurt, 1 is dying, 0 to 1
    float3 blood = float3(.32, .005, .01); // colour
    float beat = 1.1; // heartbeats per second at first, twice as many at the end, 0 to 3
    float veins = .7; // how clearly they show, 0 to 1
}

float3 screen(Pixel p, Values v) {
    float hurt = saturate(v.hurt);
    if (hurt <= 0) return p.color;
    // Two beats close together, then a pause
    float t = frac(p.time * v.beat * (1 + step(.75, hurt)));
    float beat = exp(-t * 9) + .6 * exp(-abs(t - .24) * 16);
    float2 q = (p.uv * 2 - 1) * float2(p.size.x / p.size.y, 1);
    float2 e = p.uv * 2 - 1;
    float rim = pow(saturate(max(length(e) * .72, max(abs(e.x), abs(e.y)) * .92)), 2.5);
    float torn = fbm(float3(q * 2.2, 3), 4);
    float edge_of = rim + (torn - .5) * .55 - lerp(1.05, .35, hurt) + beat * .05 * hurt;
    float wet = smoothstep(0, .28, edge_of);

    // Veins are the ridges of a noise, bent by another one
    float2 bent = q * 3 + float2(torn, noise(float3(q * 3, 8))) * 1.4;
    float ridge = 1 - abs(noise(float3(bent * 1.6, 1)) * 2 - 1);
    float vein = smoothstep(.86, .98, ridge) * smoothstep(-.25, .1, edge_of) * v.veins * (.55 + beat * .5);

    float grey = dot(p.color, float3(.3, .6, .1));
    float3 c = lerp(p.color, float3(grey) * float3(1, .86, .84), hurt * .7);
    c = lerp(c, v.blood * (.35 + grey), wet * .9);
    return lerp(c, v.blood * .6, saturate(vein));
}
