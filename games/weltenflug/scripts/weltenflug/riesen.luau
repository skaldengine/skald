-- Weltenflug, Riesen: Frostwächter ziehen ihre Runden im Tempel, einer watet weit hinten durch den Fluss.
local W, weg = require("weltenflug/wege"), require("weltenflug/mensch").weg

return function()
    for i, s in { 0.05, 0.55 } do
        local r = world:spawn({
            name = "riese_" .. i,
            character = "waechter",
            pos = { 0, 7, -92 },
            ground = true,
            scale = 1.05,
            snow = 0.5,
            glow = 1,
            tags = { "riese" },
        })
        weg(r, W.TEMPEL, s, { ring = true, speed = 1.5, side = 0 })
    end
    local g = world:spawn({
        name = "koloss",
        character = "waechter",
        pos = { 30, 0, -40 },
        ground = true,
        scale = 3.4,
        snow = 0.7,
        glow = 1.2,
        tags = { "riese" },
    })
    local fluss = {}
    for i = 0, 9 do
        local z = 26 - i * 22
        fluss[i + 1] = v3(24 + 9 * math.sin(z * 0.028 + 0.6), 0, z)
    end
    weg(g, fluss, 0.18, { speed = 2.6, side = 0 })
end
