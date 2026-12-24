-- scene: flach_netz_oben
-- net: players=2 loss=4 delay=80 jitter=16
-- time: 60
-- 2D von oben über eine schlechte Leitung: Zwei Funken färben zusammen zehnmal einen Kristall um und rollen dabei.
-- Der eine schiebt zuerst die Kisten in der Mitte nach oben. Danach laufen beide denselben Ring entlang: Liefen sie
-- einander entgegen, stünden sie sich an den Kisten für immer im Weg. Keiner darf in einem Felsen stecken.
local net = require("skald/net")
local woke, moved = 0, false
local crates, home = world:all("flach_crate"), {}
for _, c in crates do
    home[c] = c.pos
end
net.on("flach_wake", function() woke += 1 end)
net.on("closed", function(why) fail("the connection ended: " .. why) end)

local crystals, turn = world:all("flach_crystal"), nil
local function goal(e)
    if net.me.id % 2 == 1 and not moved and time.now < 20 then
        -- Unter die Kisten und dann gegen sie
        return if math.abs(e.pos.x - 12.2) > 0.3 then v2(12.2, 4.2) else v2(12.2, 9)
    end
    if not turn then
        turn = 1
        for i, c in crystals do
            if vector.magnitude(c.pos - e.pos) < vector.magnitude(crystals[turn].pos - e.pos) then turn = i end
        end
    end
    -- Sie stehen in der Reihenfolge der Szene, einmal im Kreis. Was schon seine Farbe hat, lässt er aus
    for _ = 1, #crystals do
        if crystals[turn].net.by ~= net.me.id then break end
        turn = turn % #crystals + 1
    end
    return crystals[turn].pos + v2(0, 0.4)
end
return function()
    local e = net.me and net.me.figure
    if not e or not net.online then
        if time.now > 20 then fail("no figure after 20 s") end
        return {}
    end
    for _, c in crates do
        moved = moved or vector.magnitude(c.pos - home[c]) > 0.3
    end
    local at = e.pos
    if at.x < 1.2 or at.y < 1.2 or at.x > 22.8 or at.y > 11.8 then
        fail(`the figure is inside the rock at {math.floor(at.x)}, {math.floor(at.y)}`)
    end
    if woke >= 10 and moved then
        pass(`{woke} crystals, corrections {net.stats().corrections}`)
    elseif time.now > 55 then
        local where = `{math.floor(at.x * 10) / 10}, {math.floor(at.y * 10) / 10}`
        fail(`only {woke} crystals in 55 s, the crates moved: {moved}, the figure is at {where}`)
    end
    local to = goal(e) - e.pos
    local far = vector.magnitude(to)
    if far < 0.15 then return { x = 0, y = 0 } end
    return { x = to.x / far, y = to.y / far, dodge = math.floor(time.now * 2) % 5 == 0 }
end
