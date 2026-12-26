-- szene: yard
-- zeit: 20
local held = world:find("held")
local WANTED = {
    "mark_on", "mark_off", "mark_free", "mark_turn_off", "blade_is_mine", "walk_done", "walks", "attack", "stagger",
    "dead", "scene",
}

return function()
    for _, what in WANTED do
        if not store.seen[what] then return {} end
    end
    pass(`{held.name} beat the foe`)
end
