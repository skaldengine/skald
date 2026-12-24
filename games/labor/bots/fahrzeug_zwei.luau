-- scene: fahrzeug_zwei
-- time: 100
-- Bot for `skald test`: the motorcycle leans into its rounds with somebody on it, the bicycle keeps its balance, the
-- bulldozer turns on the spot. Then the motorcycle is driven into the bulldozer: the rider falls and rides on.
local bike, bicycle, dozer = world:find("motorcycle"), world:find("bicycle"), world:find("bulldozer")
local rider = world:find("rider")
local lean, tilt, spin, phase, since = 0, 0, 0, "ride", 0
local start = store.machines.falls
return function()
    lean = math.max(lean, math.abs(bike.car.lean))
    tilt = math.max(tilt, math.abs(bicycle.car.lean))
    if math.abs(dozer.car.speed) < 0.6 then spin = math.max(spin, math.abs(dozer.car.spin.y)) end
    if phase == "ride" then
        if store.machines.falls > start then fail(`somebody fell by themselves after {time.now} s`) end
        if time.now < 40 then return {} end
        print(`lean {lean} and {tilt} degrees, the bulldozer turns with {spin} rad/s`)
        if rider.mounted ~= bike then fail("nobody sits on the motorcycle") end
        if lean < 12 then fail(`the motorcycle only leaned {lean} degrees`) end
        if tilt < 4 then fail(`the bicycle only leaned {tilt} degrees`) end
        if spin < 0.15 then fail(`the bulldozer does not turn on the spot: {spin} rad/s`) end
        phase, since = "crash", time.now
        -- From the side, at 50 km/h
        local side = dozer.car.right
        store.machines.who, store.machines.hands = 1, true
        bike.car:place(dozer.pos + side * 14, math.deg(math.atan2(side.x, side.z)), 14)
        return {}
    end
    if store.machines.falls == start then
        if time.now > since + 4 then fail("a crash at 50 km/h did not throw the rider off") end
        return {}
    end
    if rider.mounted == bike and time.now > since + 6 then
        pass(`leaned {math.round(lean)} degrees, fell, and got back on after {math.round(time.now - since)} s`)
    end
    if time.now > since + 25 then fail(`the rider never got back on, they are at {rider.pos}`) end
    return {}
end
