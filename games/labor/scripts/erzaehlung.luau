-- Drei Lampen, und nur eine Reihenfolge: ein Film aus dem Spiel heraus, Aufgaben nacheinander, ein Gespräch, das
-- danach fragt, und eine Anzeige, die ui:measure, ui:gradient und ui:key selbst zusammensetzt.
local camera, story = require("skald/camera"), require("skald/story")
local dialogue, logic = require("skald/dialogue"), require("skald/logic")
local subtitles = require("skald/subtitles")
local held, warden, falter = world:find("hero"), world:find("warden"), world:find("moth")
local E = { an = 0, lohn = 0, falsch = 0, spur = {}, breite = 0 }
_G.erzaehlung = E -- der Bot liest mit

local LAMPEN = {
    { e = world:find("lamp1"), text = "Light the lamp at the bend" },
    { e = world:find("lamp2"), text = "Light the lamp at the stone" },
    { e = world:find("lamp3"), text = "Light the last lamp" },
}
E.lampen = LAMPEN

-- Was die Datei dialogue/erzaehlung.talk fragen und tun darf
logic.add("lamps", function() return E.an end)
logic.add("pay", function(n) E.lohn += n end)
subtitles.set({ width = 860, bottom = 110 })

local function licht(l, k)
    l.brennt = k > 0.5
    local von = l.e.glow
    go(function()
        tween(0.6, function(q)
            l.e.glow = lerp(von, k, q)
            l.e.power = 12 * l.e.glow
        end)
    end)
end

local function aufgabe()
    local l = LAMPEN[E.an + 1]
    if l then story.quest("lamp" .. E.an + 1, l.text) else story.quest("back", "Go to the warden") end
end
on("quest", function(q) table.insert(E.spur, "begin " .. q.id) end)
on("quest_done", function(q) table.insert(E.spur, "done " .. q.id) end)
on("owl", function() table.insert(E.spur, "owl") end)

-- Der Falter fliegt, wie es im Film steht
local flug = data("cutscenes/erzaehlung").path.moth
local function flattern()
    local t, i = time.now % flug[#flug][1], 1
    while flug[i + 1][1] < t do
        i += 1
    end
    local a, b = flug[i], flug[i + 1]
    local k = smooth((t - a[1]) / (b[1] - a[1]))
    local p = v3(lerp(a[2], b[2], k), lerp(a[3], b[3], k), lerp(a[4], b[4], k))
    falter.pos = p + UP * 0.12 * math.sin(time.now * 9)
end

function start()
    camera.yaw, camera.pitch, camera.dist = 0, 8, 3.6
    story.hook("lamps_out", function()
        table.insert(E.spur, "lamps_out")
        for _, l in LAMPEN do
            licht(l, 0)
        end
    end)
    warden:look(held)
    go(function()
        world.fade = 0
        fade_to(1, 0.8)
        wait(0.6)
        E.film = true
        story.play("erzaehlung")
        E.film = false
        E.neigung = cam.roll
        world.env.exposure, world.env.fog = 1.6, 0.006
        camera.take_over(0.1)
        fade_to(1, 0.6)
        aufgabe()
    end)
end

local function nahe()
    if dist(held.pos, warden.pos) < 2 then
        return "Talk", function()
            local fertig = E.an == 3 and E.lohn == 0
            dialogue.play("erzaehlung")
            if not fertig then return end
            story.finish("back")
            -- Zum Schluss Balken und ein Satz, ohne Film
            story.letterbox(true)
            story.say("", "By midnight somebody came up the road, and did not ask who had lit it.", 3)
            story.letterbox(false)
            E.aus = true
        end
    end
    for i, l in LAMPEN do
        if not l.brennt and dist(held.pos, l.e.pos) < 1.5 then
            return "Light", function()
                if i ~= E.an + 1 then
                    E.falsch += 1
                    story.say("You", "Not this one yet.", 1.6)
                    return
                end
                licht(l, 1)
                story.finish("lamp" .. i)
                E.an = i
                wait(0.5)
                aufgabe()
            end
        end
    end
    return nil
end

local function gehen(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local weg = ahead * input.y + vector.cross(ahead, UP) * input.x
    local k = math.min(vector.magnitude(weg), 1)
    if k < 0.1 or E.beschaeftigt then
        held.vel = v3()
        return
    end
    held.vel = vector.normalize(weg) * k * (if input:down("sprint") then 4.6 else 1.8)
    turn(held, yaw_to(v3(), weg), 480, dt)
end

function tick(dt)
    story.update(time.real_dt)
    flattern()
    E.hinweis = nil
    if story.active or dialogue.active then
        held.vel = v3()
        return
    end
    gehen(dt)
    camera.follow(held, nil, dt)
    if E.beschaeftigt or not story.current then return end
    local wort, tat = nahe()
    E.hinweis = wort
    if wort and input:pressed("use") then
        E.beschaeftigt = true
        go(function()
            tat()
            E.beschaeftigt = false
        end)
    end
end

function draw()
    story.draw()
    local q = story.current
    if q and not story.active and not dialogue.active then
        -- Ein Band, so breit wie sein Text, das nach rechts vergeht
        local a = smooth(clamp(q.t / 0.8, 0, 1))
        E.breite = ui:measure(q.text, 24) + 90
        ui:gradient(48, 60, E.breite, 46, { 0, 0, 0, 0.62 * a }, { 0, 0, 0, 0 }, false)
        ui:rect(48, 60, 3, 46, { 0.95, 0.78, 0.46, a })
        ui:text(68, 91, q.text, { size = 24, color = { 1, 0.97, 0.9, a } })
    end
    if E.hinweis then
        ui:label(ui.width / 2, 890, ui:key("use") .. "  " .. E.hinweis, { size = 26, align = 0.5 })
    end
end
