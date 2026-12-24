-- Instrumente auf dem Armaturenbrett: eine Tafel in der Welt, die mit dem Auto fährt. Das Lenkrad verdeckt sie.
--   function draw() drive.dash(player.car) end      -- zu sehen, solange jemand aus dem Cockpit sieht
local hud = require("skald/drive/hud")
local OPTIONS = { at = false, tilt = false, size = 0.055, view = 1, always = false }
local WHITE, DIM = { 1, 1, 1, 0.95 }, { 1, 1, 1, 0.5 }
local GREEN, RED = { 0.4, 0.95, 0.5, 1 }, { 1, 0.3, 0.2, 1 }
-- Wo sie bei jeder Bauart sitzt: hinter dem Lenkrad, etwas höher
local places = {}

local function place(car)
    local p = places[car.make]
    if not p then
        local at, eyes = car:spec("cabin.at"), car.eyes
        -- Ohne Lenkrad: eine Armlänge vor den Augen
        local wheel = v3(at[1], at[2], at[3])
        if vector.magnitude(wheel) < 0.01 then wheel = eyes + v3(0, -0.26, -0.5) end
        p = { at = wheel + v3(0, 0.055, -0.16), tilt = car:spec("cabin.tilt") }
        places[car.make] = p
    end
    return p
end
local function lap(t) return if t then string.format("%d:%05.2f", t // 60, t % 60) else "–:––.––" end

return function(drive, car, o)
    o = o or {}
    for k in o do
        if OPTIONS[k] == nil then error(`drive.dash has no option '{k}', see cars.md`, 3) end
    end
    local n = o.view or 1
    if not o.always and drive.view ~= "cockpit" then return end
    local p = place(car)
    local at, tilt = o.at or p.at, o.tilt or p.tilt
    local look = { size = o.size or OPTIONS.size, yaw = 180, pitch = tilt, turn = car.turn, hide = 0.02, view = n }
    ui:panel(car:point(at), look)
    ui:rect(-290, -145, 580, 290, { 0.012, 0.014, 0.017, 0.92 }, 26)
    hud.dial(car, 0, 4, 0)
    hud.state(car, -262, -52)
    -- Rechts die Zeiten, wenn eine Strecke da ist
    if car.across then
        hud.say(262, -58, `LAP {math.max(car.lap, 0)}`, { size = 24, align = 1, color = DIM })
        hud.say(262, -20, lap(if car.lap > 0 then car.lap_time else nil), { size = 30, align = 1, color = WHITE })
        hud.say(262, 14, lap(car.best), { size = 22, align = 1, color = DIM })
    end
    local hurt = car.damage
    if hurt > 0.05 then
        hud.say(262, 60, string.format("DAMAGE %.0f%%", hurt * 100), { size = 18, align = 1, color = RED })
    elseif car.lights > 0 then
        hud.say(262, 60, "LIGHTS", { size = 18, align = 1, color = GREEN })
    end
    ui:pop()
end
