-- Belongs to the scene

local crystal = world:find("crystal")
crystal:add("use", {
    text = "Hold", -- short
    run = function() crystal:drop("use") end,
})
for _, n in { "spikes1", "spikes2" } do
    if world:find(n):get("hurt").on then signal("won", true) end
end
local b = if world:find("beam"):get("hurt").on then world:components("part_light") else {}
world:spawn({ model = "raider", health = { hp = 3 } })
