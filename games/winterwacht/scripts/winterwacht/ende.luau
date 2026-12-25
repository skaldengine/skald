-- Winterwacht, Ausgang: Sieg mit Zerfall des Wächters, oder der Held fällt und es beginnt von vorn.
local G = require("winterwacht/stand")
local camera, story = require("skald/camera"), require("skald/story")
local hud, waechter = require("hud"), require("waechter")
local held, boss = G.held, G.boss
local S = require("winterwacht/stimmung")

local function sieg()
    G.mode, G.lock = "szene", nil
    waechter.stop()
    G.F:reset()
    held.vel = v3()
    story.finish("boss")
    hud.boss(nil)
    store.checkpoint = nil
    play_music(nil, 0, 1.5)
    audio:loop("sturm", "sturm", 0, 6)
    go(function()
        time.scale = 0.22
        wait_real(1.6)
        tween_real(0.6, function(q) time.scale = lerp(0.22, 1, q) end)
    end)
    boss:play("tod", { fade = 0.12, hold = true })
    boss.solid = false
    audio:play("boss_schmerz", { pos = boss.pos, vol = 1, pitch = 0.7 })
    held:look(boss)
    local d = vector.normalize(flat(held.pos - boss.pos) + v3(0, 0, 0.001))
    go(function()
        wait(1.0)
        S.runen(0, 5)
        S.glow_to(boss, 0, 5)
        S.feuer_farbe(v3(1, 1, 1), 11)
        S.env_to({
            snowfall = 0.15,
            wind = 0.5,
            fog = 0.007,
            sky = 1.5,
            horizon = { 0.62, 0.34, 0.20 },
            zenith = { 0.05, 0.075, 0.16 },
            sun_color = { 1.0, 0.70, 0.45 },
            sun_strength = 2.6,
            aurora = 0.2,
            exposure = 1.25,
        }, 12)
        wait(4.4)
        audio:play("zerfall", { pos = boss.pos, vol = 1 })
        for i = 1, 24 do
            go(function()
                wait(i * 0.13)
                fx:burst({
                    kind = "cinders",
                    pos = boss.pos + UP * rand(0.3, 2.4),
                    count = 14,
                    area = v3(0.5, 0.4, 0.5),
                    vel = UP * 1.1,
                    spread = 0.7,
                    size = 0.014,
                    life = 3,
                    wind = 1,
                    color = { 0.8, 2.4, 5, 1 },
                })
            end)
        end
        tween(4.2, function(q) boss.dissolve = q end)
        boss.visible = false
    end)
    go(function()
        wait_real(1.8)
        play_music("musik_ende", 0.8, 2)
        story.hook("abgang", function()
            held:base("stand")
            held:stop(0.8)
        end)
        local side, m = v3(-d.z, 0, d.x), boss.pos
        story.letterbox(true)
        camera.shot({
            from = m + d * 5.2 + side * 2.4 + UP * 1.0,
            to = m + d * 4.4 + side * 3.0 + UP * 1.5,
            look = m + UP * 1.3,
            look_to = m + UP * 1.0,
            fov = 40,
            fov_to = 34,
            time = 6.5,
            cut = true,
            aperture = 0.3,
            clear = true,
        })
        story.play("sieg")
        store.gewonnen = true
        G.mode, G.end_t = "ende", 0
    end)
end

on("death", function(ev)
    if G.mode ~= "kampf" then return end
    if ev.f ~= G.F then
        sieg()
        return
    end
    G.mode = "tot"
    held.vel = v3()
    held:play("tod", { fade = 0.1, hold = true })
    waechter.stop()
    play_music(nil, 0, 2)
    go(function()
        time.scale = 0.35
        wait_real(1.2)
        time.scale = 1
        wait_real(1.0)
        G.dead_t = 0
        wait_real(2.6)
        fade_to(0, 1.0)
        world:load("winterwacht")
    end)
end)
