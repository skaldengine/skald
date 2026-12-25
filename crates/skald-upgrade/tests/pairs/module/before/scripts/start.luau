-- Belongs to the scene
local parts = require("skald/parts")

local crystal = world:find("crystal")
parts.add(crystal, "use", {
    text = "Hold", -- short
    run = function() parts.remove(crystal, "use") end,
})
for _, n in { "spikes1", "spikes2" } do
    if parts.of(n, "hurt").on then parts.signal("won", true) end
end
local b = if parts.of("beam", "hurt").on then parts.all("light") else {}
world:spawn({ model = "raider", parts = { health = { hp = 3 } } })
