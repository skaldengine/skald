function start()
    local guest = world:spawn({ prefab = "lamp", name = "guest", pos = v3(3.6, 0, 3.2) })
    guest.glow = 1.5
    local basket =
        world:spawn({ name = "basket", model = "crate", pos = v3(-0.8, 0, 3), scale = 0.5, tags = { "fruit" } })
    for i = 1, 3 do
        world:spawn({ name = `apple_{i}`, model = "barrel", pos = v3(-1.8 + i * 0.5, 0, 3.6), scale = 0.3, glow = 0.5 })
    end
    basket.tint = { 1, 0.5, 0.2, 0.4 }
end
