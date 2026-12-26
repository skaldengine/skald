function start()
    local guest = world:spawn({ prefab = "lamp", name = "guest", pos = v3(2, 0, 0) })
    local flame = guest:find("flame")
    flame.local_pos = v3(0.42, 1.5, 0)
    flame:get("light").power = 4
    world:spawn({ name = "moth", parent = flame, pos = v3(0, 0.2, 0) })
    local stall = world:spawn({ prefab = "stand", name = "stall", pos = v3(-2, 0, 0) })
    stall:find("goods/sack"):remove()
    world:spawn({ name = "gate", pos = v3(0, 0, 2), gate = { needs = "post" } })
end
