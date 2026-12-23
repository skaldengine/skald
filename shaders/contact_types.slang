// Was die Shader über den Boden unter den Dingen wissen, siehe contact_map.slang.
// Gegenstück: crates/skald-render/src/view/contact.rs
#pragma once

/// Karte des Bodens und wie er sich mit dem mischt, was auf ihm steht, siehe contact_map.slang
struct Contact {
    uint height, color, tilt; // nahe Karte: Höhe und Nähe, Mischung der Lagen, Neigung und Material
    uint far_height, far_color, far_tilt;
    float2 size; // Kante der nahen und der fernen Karte in Metern
    float reach, creep, dirt, damp; // siehe crates/skald-render/src/view/contact.rs
    float3 dust_color;
    float dust;
    float litter;
    float pad0;
    float2 pad1;
};
