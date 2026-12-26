-- scene: riding
-- time: 150
-- Rides once around: over both jumps, through the lake, past the guard with a stroke from the saddle, dismounts, calls
-- the horse, and then flies a round on the serpent and lands.
local hero = world:find("hero")
local step, since, high, far = 1, 0, 0, 0
local seated = 0 -- how far the rider sat from his saddle at most

-- Stick towards a place, seen from the camera
local function to(at, more)
    local e = hero.mounted or hero
    local way = flat(at - e.pos)
    local d = vector.magnitude(way)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local i = more or {}
    if d > 0.05 then
        way = way / d
        i.x, i.y = vector.dot(way, vector.cross(ahead, UP)), vector.dot(way, ahead)
    end
    return i, d
end
local function next_step()
    step += 1
    since = 0
    return {}
end
local function seen(what) return ride.seen[what] or 0 end
local function tap(name, i)
    i = i or {}
    i[name] = math.floor(since * 2) % 2 == 1
    return i
end

local STEPS = {
    function()
        if hero.mounted then return if hero.seated >= 1 then next_step() else {} end
        return tap("use")
    end,
    -- Over the trunks
    function()
        local i, d = to(v3(17, 0, -8.5), { sprint = true })
        if d < 3 then
            if seen("jump") < 2 then fail(`the horse jumped {seen("jump")} times instead of twice`) end
            if seen("throw") > 0 or seen("crash") > 0 then fail("the rider fell at a jump") end
            next_step()
        end
        return i
    end,
    function()
        local i, d = to(v3(20, 0, 1))
        if d < 2 then next_step() end
        return i
    end,
    -- Through the lake and out again
    function()
        local i, d = to(v3(20, 0, 31))
        local e = ride.horse.e
        if e.swimming then far += time.dt end
        if d < 2 then
            if far < 5 then fail(`the horse swam for {far} s only`) end
            next_step()
        end
        return i
    end,
    -- Past the guard, or over them
    function()
        local i, d = to(v3(-3, 0, 31), { sprint = hero.pos.x > 6 })
        i.attack = math.abs(hero.pos.x - 9) < 3 and math.floor(since * 8) % 2 == 1
        if d < 2.5 then
            if ride.blows == 0 then fail("no stroke from the saddle") end
            if ride.foe.hp >= ride.foe.max_hp then fail("neither the blade nor the hooves reached the guard") end
            next_step()
        end
        return i
    end,
    function()
        if not hero.mounted then return next_step() end
        return tap("use")
    end,
    -- On foot, then call
    function()
        local i, d = to(v3(-10, 0, 26))
        if d < 0.8 then next_step() end
        return i
    end,
    function()
        if seen("here") > 0 then
            if dist(hero.pos, ride.horse.e.pos) > 4 then fail("the horse says it is here, but it is not") end
            ride.horse:stay()
            next_step()
        end
        return if since < 1 then tap("lock") else {}
    end,
    function()
        local s = ride.serpent.e.saddle
        local i, d = to(s + v3(1.6, 0, 0))
        if hero.mounted then
            return if hero.seated >= 1 then next_step() else {}
        elseif d < 1.2 then
            return tap("use")
        end
        return i
    end,
    -- Up, across the valley, and back down to the meadow
    function()
        local i = to(v3(0, 0, -30), { jump = true })
        if since > 9 then
            if high < 12 then fail(`the serpent only climbed to {high} m`) end
            next_step()
        end
        return i
    end,
    function()
        local i, d = to(v3(-4, 0, -14))
        if d < 14 or since > 25 then next_step() end
        return i
    end,
    function()
        if not hero.mounted then
            local gaits = {}
            for p in ride.paces do
                table.insert(gaits, p)
            end
            table.sort(gaits)
            for _, p in { "walk", "trot", "gallop", "swim", "air" } do
                if not ride.paces[p] then fail(`the horse never showed the pace {p}`) end
            end
            if seated > 0.3 then fail(`the rider sat {seated} m off the saddle`) end
            local text = `{seen("jump")} jumps, {math.floor(far)} s in the water, {math.floor(high)} m up, `
            pass(text .. table.concat(gaits, " "))
            return next_step()
        end
        local slow = ride.serpent.s.speed < 0.5
        return if slow then tap("use", { dodge = true }) else { dodge = true }
    end,
    function() return {} end,
}

return function()
    if time.now < 1.2 then return {} end
    since += time.dt
    local on = hero.mounted
    if on then
        high = math.max(high, hero.pos.y)
        if hero.seated >= 1 then
            -- Rising to the trot and out of the saddle at a gallop is part of it
            seated = math.max(seated, vector.magnitude(hero:bone("hips") - on.saddle) - 0.35)
        end
    end
    if since > 40 then fail(`stuck in step {step} at {hero.pos}, speed {ride.horse.s.speed}`) end
    return STEPS[step]()
end
