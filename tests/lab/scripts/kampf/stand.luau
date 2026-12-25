-- Der Kampf: was alle Teile gemeinsam kennen, und womit der Bot zählt
local S = {
    held = world:find("hero"),
    waechter = world:find("guard"),
    schwert = world:find("sword"),
    zweites = world:find("second"),
    stein = world:find("stone"),
    RING = 8.4, -- so weit reicht der Kreis der Steine
    ort = "stille", -- stille, kampf, ende
    phase = 1,
    kipp = 0, -- Neigung der Kamera in Grad, klingt ab
    n = {}, -- wie oft was geschehen ist
}
function S.zaehl(was) S.n[was] = (S.n[was] or 0) + 1 end
return S
