-- Der Ablauf, Zwischenszenen: was zu den Einstellungen in cutscenes/ gehört.
local M = require("ablauf/stand")
local W, A = require("wirkung"), require("anzeige")
local story = require("skald/story")

local function clip(n, o)
    local b = M.b
    b.clip = nil
    b.act = nil
    b.flag = {}
    b.tempo = 1
    b.e:play(n, { fade = (o or {}).fade or 0, hold = true, start = (o or {}).start or 0 })
end

local function haken()
    local h, b = M.h, M.b
    story.hook("steh_auf", function()
        b.zustand = "szene"
        clip("auftritt", { fade = 0.05 })
        b:grund()
    end)
    story.hook("name_waechter", function()
        wait(0.6)
        A.name("Orun", "Wächter der Quelle", 3.6)
        W.klang("boss_name")
    end)
    story.hook("scheintod", function()
        world.fade = 0
        clip("scheintod")
        go(function() fade_to(1, 0.4) end)
    end)
    story.hook("erhebe_dich", function()
        clip("erheben")
        b.stufe = 3
        wait(1.5)
        M.d:herein()
    end)
    story.hook("drache_kommt", function()
        wait(0.5)
        if M.d.d then M.d.d:bruelle(2.6) end
    end)
    story.hook("name_stimme", function()
        wait(0.5)
        A.name("Orun", "Stimme des Drachen", 3.2)
        W.klang("boss_name")
    end)
    story.hook("letzter_atem", function()
        world.fade = 0
        clip("z_tod")
        go(function() fade_to(1, 0.4) end)
    end)
    story.hook("schwert_senken", function() h.e:play("senken", { fade = 0.3, hold = true }) end)
    story.hook("vergehen", function()
        b.brennt = false
        if M.d then M.d:fort(true) end
        local t = 0
        W.klang("orun_tod", b.e.pos, { range = 90 })
        while t < 3.2 do
            t += time.dt
            b.e.dissolve = clamp(t / 3, 0, 1)
            if b.waffe then b.waffe.dissolve = clamp(t / 3, 0, 1) end
            for _ = 1, 5 do
                fx:burst {
                    kind = "glut",
                    pos = b.e.pos + v3(rand(-0.9, 0.9), rand(0.1, 2.6), rand(-0.9, 0.9)),
                    count = 1,
                    vel = UP * 1.6,
                    spread = 0.7,
                    size = 0.018,
                    life = 2.4,
                    gravity = -0.6,
                    wind = 0.6,
                    color = { 1.6, 8, 5, 1 },
                }
            end
            wait(0)
        end
    end)
end

return haken
