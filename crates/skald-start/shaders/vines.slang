// Vines: they climb over a thing while you watch, first the stems, then the leaves. For a ruin, a spell, long years.
//
// materials.toml, the layers of the thing stay as they are:
//     [ruin]
//     a = { set = "stone", size = 2 }
//     shader = "vines"
// In a script:
//     go(function() tween(20, function(k) tower:shade{ grown = k } end) end)
struct Values {
    float grown = .6; // 0 is nothing, 1 covers it up to `height`, 0 to 1
    float height = 4; // how high they climb, in metres of the model, 0.1 to 50
    float size = 1; // of stems and leaves, 0.2 to 5
    float leaves = .7; // how many, 0 to 1
    float3 leaf = float3(.05, .16, .025); // colour of the leaves
    float3 stem = float3(.13, .085, .045); // colour of the stems
}

void surface(inout Surface s, Point p, Values v) {
    if (v.grown <= 0) return;
    float size = max(v.size, .01);
    float3 q = p.local / size;
    // How long ago did they reach this place? They are faster in some places than in others
    float front = v.grown * 1.3 - p.local.y / max(v.height, .01) - (fbm(q * .9, 3) - .5) * .7;
    if (front <= 0) return;

    // Stems are the lines on which a bent noise is just one half. They rise, so the noise is drawn out upwards
    float3 b = q * float3(1.7, .55, 1.7);
    b += (float3(noise(q * 1.9), noise(q * 1.9 + 31), noise(q * 1.9 + 67)) - .5) * .9;
    float a1 = abs(noise(b * 1.4) - .5), a2 = abs(noise(b * 2.7 + 13) - .5);
    float young = saturate(front * 5), px = p.pixel() / size;
    float wide = .028 * young;
    float thin = smoothstep(wide * .8 + px, wide * .3, a2) * step(.12, front);
    float line_of = max(smoothstep(wide + px, wide * .4, a1), thin);

    // Leaves sit close to them, each a cell with a tip
    float2 c = cells(q * 9);
    float close = smoothstep(.2, .02, min(a1, a2 * 1.4)) + front * .35;
    float some = noise(q * 3.1 + 7);
    float there = saturate(front * 3 - .15) * v.leaves * 1.35 * close;
    float leaf = smoothstep(0, .12, there - some) * smoothstep(.02, .1 + px * 4, c.y - c.x);
    float vein = smoothstep(.0, .5, c.x);

    float each = noise(q * 9 + 3);
    s.color = lerp(s.color, v.stem * (.7 + .6 * noise(q * 40)), line_of);
    s.color = lerp(s.color, v.leaf * (.55 + each * 1.1) * (1.25 - vein * .5), leaf);
    float cover = max(line_of, leaf);
    s.rough = lerp(s.rough, lerp(.85, .5, leaf), cover);
    s.metal *= 1 - cover;
    // Leaves tilt this way and that, and what lies under them gets less light
    float3 tilt = float3(noise(q * 7), noise(q * 7 + 17), noise(q * 7 + 43)) - .5;
    s.normal = normalize(s.normal + tilt * leaf * 1.3);
    s.ao *= 1 - saturate(close * there) * (1 - cover) * .5;
}
