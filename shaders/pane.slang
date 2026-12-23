// Trübe Scheiben: mattes Glas, geöltes Papier, dünner Stoff. Man sieht nicht hindurch, aber das Licht der anderen Seite
// kommt zerstreut an. Ein solches Fenster erhellt den Raum dahinter wie eine große Lampe.
#pragma once
#include "ambient.slang"
#include "cloud_shade.slang"
#include "common.slang"
#include "pane_kind.slang"
#include "rays.slang"

/// So dick darf eine Scheibe sein, in Metern
static const float PANE = .4;

/// Was von hinten durch die Scheibe bei p kommt, als Beleuchtung / PI. n zeigt zum Betrachter
float3 pane_light(Frame* f, float3 p, float3 n) {
    // Ein Kasten hat eine Rückwand, ein Blatt nicht
    Hit h = trace(f, p - n * .004, -n, PANE, .1);
    float3 o = p - n * ((!h.sky && h.back ? h.t : 0) + .008), c = 0;
    float nl = -dot(n, f->sun_dir);
    float far = (f->air->on & AIR_SKY) != 0 ? 7000 : 300;
    if (nl > 0 && lum(f->sun_color) > 0 && !shadowed(f, o, f->sun_dir, .0005, far, 1))
        c = f->sun_color * cloud_shade(f, p) * nl / PI;
    // Ein Stück vor der Wand fragen: In ihr endet der Innenraum
    return c + ambient_at(f, o - n * .35, -n);
}
