-- Die Wiese am Abend. Wer in den Gang läuft, kommt in der Höhle an und merkt nichts davon:
-- world:prepare baut sie nebenher, world:load(…, { shift, carry, data }) wechselt in der mittleren Biegung.
local camera = require("skald/camera")
local gang, gehen = require("uebergang/gang"), require("uebergang/gehen")
local held = world:find("hero")
local weg = false

function start()
    -- Hierher kommt man mit einem Schnitt zurück: world.arrival gibt es dann nicht, nur store
    camera.yaw, camera.pitch, camera.dist = held.yaw, 8, 3.4
    gehen.fackel()
    audio:loop("wind", "wind", 0.3, 1)
    world.fade = 0
    tween(1.0, function(k) world.fade = k end)
end

function tick(dt)
    gehen.tick(dt)
    gehen.verlassen()
    local z = held.pos.z
    gang.luft(1 - gang.stufe(z, -14, -3))
    audio:loop("wind", "wind", 0.3 * gang.stufe(z, -16, 0), 0.5)
    if z < 6 then world:prepare("uebergang_hoehle") end
    if z < gang.NAHT and not weg then
        weg = true
        world:load("uebergang_hoehle", {
            shift = gang.VERSATZ,
            carry = { "hero" },
            data = { from = "meadow", walked = time.now },
        })
    end
end

function draw()
    if (store.uebergang_visits or 0) > 0 and time.now < 5 then
        local a = math.min(5 - time.now, 1)
        local text = "The hill let you go again."
        ui:text(ui.width / 2, 900, text, { size = 26, align = 0.5, shadow = 0.8, color = { 1, 1, 1, a } })
    end
end
