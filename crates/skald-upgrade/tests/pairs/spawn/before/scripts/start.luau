world:spawn({
    model = "ball",
    pos = pos,
    mass = 70,
    collider = { shape = "sphere", size = { 0.2 }, material = "stone", fast = true },
})
world:spawn({ sprite = "hero", body = { kind = "mover" }, light = { power = 2 } })
local p = { pickup = { heal = 25 } }
world:spawn({ model = "crystal", pos = pos, parts = p,
    light = if red then { power = 3 } else nil })
local desc = {
    model = "gate",
    pos = pos,
    parts = { health = { hp = 3 } },
}
if gate then desc.parts.door = { near = 2 } end
local e = world:spawn(desc)
sword:attach(hero, "hand", v3(0, 0, 0))
bow:attach(hero, "hand_links")
bow:attach(hero, "spine")
fx:burst({ kind = "dust", pos = pos, light = 3 })
world:spawn(template):attach(hero, wo)
world:spawn({ model = "box", pos = pos, parts = made(3) })
