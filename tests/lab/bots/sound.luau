-- scene: sound
-- time: 150
-- sound: true
-- Bot for `skald test`: walks from the meadow into the cave and measures what is heard with test signals. It fails when
-- a room does not sound like itself, when the door does not muffle, or when a wall lets everything through.
local hero = world:find("hero")
local TAVERN = v3(11.4, 1.5, 9.4)
local said, use = {}, false

local function near(what, x, low, high)
    print(string.format("%s: %.2f (expected %.2f to %.2f)", what, x, low, high))
    if x < low or x > high then
        fail(`{what} is {x}, expected {low} to {high}`)
        wait(1000) -- otherwise a later `pass` would hide it
    end
end
-- A clap beside the head, then the decay of the middle band in seconds
local function decay(where)
    audio:snapshot("measure", 1, 0.05)
    wait(1.6) -- until older sound has died away
    audio:play("sound_clap", { pos = cam.pos + v3(0.4, 0, 0) })
    wait(2.6)
    local m = audio:measure(2.5)
    audio:snapshot("measure", 0, 0.3)
    local room = audio:space()
    said[where] = { heard = m.decays[2], room = room }
    print(string.format(
        "%s: heard %.2f s, computed %.2f s, open %.2f, size %.1f m, path %.1f m",
        where, m.decays[2], room.decay[2], room.open, room.size, room.path
    ))
    return m, room
end
-- How loud a steady noise in the tavern arrives here
local function noise()
    audio:snapshot("measure", 1, 0.05)
    audio:loop("probe", "sound_probe", 1, 0.05, { pos = TAVERN })
    wait(1.6)
    local m, way = audio:measure(0.8), audio:path(TAVERN)
    print(string.format("probe: %.1f dB, centre %.0f Hz, way %.1f m", m.rms, m.centre, way.way or 0))
    audio:loop("probe", "sound_probe", 0, 0.05, { pos = TAVERN })
    audio:snapshot("measure", 0, 0.3)
    return m
end

local walking = nil
local function go_to(points, run)
    for _, p in points do
        walking = { at = p, run = run }
        local since = time.now
        while dist(hero.pos, p) > 0.4 do
            wait(0.05)
            if time.now - since > 25 then fail(`stuck at {hero.pos} on the way to {p}`) end
        end
    end
    walking = nil
end

go(function()
    wait(1)
    local _, meadow = decay("meadow")
    near("openness of the meadow", meadow.open, 0.4, 1)

    go_to({ v3(0.5, 0, 14), v3(5.0, 0, 8) })
    local shut = noise()
    use = true
    wait(0.1)
    use = false
    wait(1.4)
    local wide = noise()
    near("door open against shut in dB", wide.rms - shut.rms, 6, 40)
    near("brightness open against shut", wide.centre / shut.centre, 1.15, 20)

    go_to({ v3(0.5, 0, 8), v3(0, 0, 2) }, true)
    go_to({ v3(0.2, 0, -5), v3(2.6, 0, -11) }, true)
    local _, tunnel = decay("tunnel")
    near("openness of the tunnel", tunnel.open, 0, 0.35)

    go_to({ v3(4.4, 0, -17), v3(2.6, 0, -23), v3(-0.4, 0, -29), v3(-1, 0, -37) }, true)
    local _, cave = decay("cave")
    near("openness of the cave", cave.open, 0, 0.3)
    -- Not `size`: down a long tunnel one sees far, and that counts as volume
    near("way between walls, cave against tunnel", cave.path / tunnel.path, 1.6, 20)
    near("decay in the tunnel in s", said.tunnel.heard, 0.35, 2.2)
    near("decay in the cave in s", said.cave.heard, 1.2, 6)
    near("cave against tunnel", said.cave.heard / said.tunnel.heard, 1.3, 12)
    near("cave: heard against computed", said.cave.heard / cave.decay[2], 0.7, 1.4)
    local hidden = audio:path(TAVERN).hidden
    near("tavern hidden behind the hill", hidden, 0.9, 1)
    pass(`meadow, tunnel {said.tunnel.heard} s, cave {said.cave.heard} s, measured after {math.floor(time.now)} s`)
end)

return function()
    if not walking then return { use = use } end
    -- Input is relative to the camera
    local d, ahead = vector.normalize(flat(walking.at - hero.pos)), vector.normalize(flat(cam.target - cam.pos))
    return { x = vector.dot(d, vector.cross(ahead, UP)), y = vector.dot(d, ahead), sprint = walking.run }
end
