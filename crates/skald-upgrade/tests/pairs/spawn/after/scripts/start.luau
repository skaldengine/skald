world:spawn({
    model = "ball",
    pos = pos,
    body = { mass = 70, fast = true },
    collider = { shape = "sphere", size = { 0.2 }, material = "stone" },
})
world:spawn({ sprite = "hero", body2d = { kind = "mover" }, light = { pos = { 0, 1, 0 }, power = 2 } })
local p = { pickup = { heal = 25 } }
world:spawn({ model = "crystal", pos = pos, pickup = p.pickup,
    light = if red then { pos = { 0, 1, 0 }, power = 3 } else nil })
local desc = {
    model = "gate",
    pos = pos,
    health = { hp = 3 },
}
if gate then desc.door = { near = 2 } end
local e = world:spawn(desc)
sword:attach(hero, "hand_r", v3(0, 0, 0))
bow:attach(hero, "hand_l")
bow:attach(hero, "spine")
fx:burst({ kind = "dust", pos = pos, light = 3 })
world:spawn(template):attach(hero, wo)
world:spawn({ model = "box", pos = pos, parts = made(3) })
