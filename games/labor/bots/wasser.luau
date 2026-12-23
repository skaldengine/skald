-- scene: wasser
-- time: 110
-- Bot for `skald test`: walks to the lever and pulls it. The chamber has to fill, the boat has to rise with the water and
-- stay level, the gate has to open, and the surge has to reach the far end of the harbour and move the cargo.
local hero, boat = world:find("hero"), world:find("boat")
local LEVER = v3(5.0, 3.3, -11.0)
local cargo = world:all("cargo")
local from = {}
for k, c in cargo do
    from[k] = c.pos
end
local total = world:pool("harbour").volume
local low = boat.pos.y
local opened, wave, top

local function level(x, z)
    local w = world:water(x, z, 0)
    return if w then w.y else -9
end

return function()
    if not store.lock then
        if math.abs(boat.pos.y - low) > 0.25 then fail(`the boat does not float: {boat.pos}`) end
        if dist(hero.pos, LEVER) < 1.4 then return { use = math.floor(time.now * 3) % 2 == 0 } end
        local d, ahead = vector.normalize(flat(LEVER - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
        return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead) }
    end
    if store.lock == 1 then
        if time.now > 60 then fail(`the chamber only fills to {level(0, -11)}`) end
        if math.abs(level(0, 10)) > 0.12 then fail(`the closed gate leaks: {level(0, 10)}`) end
        return {}
    end
    if not opened then
        opened, top, wave = time.now, boat.pos.y, -9
        if top < 2 then fail(`the boat rose only to {top}`) end
        local tilt = math.max(math.abs(boat.forward.y), math.abs(boat.right.y))
        if tilt > 0.4 then fail(`the boat does not lie level: {tilt}`) end
    end
    wave = math.max(wave, level(0, 14))
    if time.now - opened < 25 then return {} end
    local moved = 0
    for k, c in cargo do
        if dist(c.pos, from[k]) > 1 then moved += 1 end
        if c.pos.y < -2.4 then fail(`cargo sank at {c.pos}`) end
    end
    if wave < 0.25 then fail(`the surge is only {wave} m high in the middle of the harbour`) end
    if moved < 5 then fail(`the surge moved only {moved} of {#cargo} pieces`) end
    if boat.pos.y > 1.2 then fail(`the boat did not come down: {boat.pos}`) end
    local inside, out = level(0, -14), level(0, 10)
    if math.abs(inside - out) > 0.15 then fail(`chamber {inside} and harbour {out} did not become level`) end
    -- The spring adds water, but nothing may get lost
    if world:pool("harbour").volume < total - 5 then fail("water got lost") end
    pass(`filled in {math.floor(opened)} s, surge {math.floor(wave * 100)} cm, {moved} pieces moved`)
end
