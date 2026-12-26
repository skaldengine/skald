-- Three lamps, and only one order: a film out of the running game, tasks one after the other, a talk that asks for
-- them, and a display put together from ui:measure, ui:gradient and ui:key.
local camera, story = require("skald/camera"), require("skald/story")
local dialogue, logic = require("skald/dialogue"), require("skald/logic")
local subtitles = require("skald/subtitles")
local hero, warden, butterfly = world:find("hero"), world:find("warden"), world:find("moth")
local E = { on = 0, reward = 0, wrong = 0, trail = {}, width = 0 }
_G.tale = E

local LAMPS = {
    { e = world:find("lamp1"), text = "Light the lamp at the bend" },
    { e = world:find("lamp2"), text = "Light the lamp at the stone" },
    { e = world:find("lamp3"), text = "Light the last lamp" },
}
E.lamps = LAMPS

logic.add("lamps", function() return E.on end)
logic.add("pay", function(n) E.reward += n end)
subtitles.set({ width = 860, bottom = 110 })

local function light(l, k)
    l.burns = k > 0.5
    local since = l.e.glow
    go(function()
        tween(0.6, function(q)
            l.e.glow = lerp(since, k, q)
            l.e.power = 12 * l.e.glow
        end)
    end)
end

local function task()
    local l = LAMPS[E.on + 1]
    if l then story.quest("lamp" .. E.on + 1, l.text) else story.quest("back", "Go to the warden") end
end
on("quest", function(q) table.insert(E.trail, "begin " .. q.id) end)
on("quest_done", function(q) table.insert(E.trail, "done " .. q.id) end)
on("owl", function() table.insert(E.trail, "owl") end)

local flight = data("cutscenes/tale").path.moth
local function flutter()
    local t, i = time.now % flight[#flight][1], 1
    while flight[i + 1][1] < t do
        i += 1
    end
    local a, b = flight[i], flight[i + 1]
    local k = smooth((t - a[1]) / (b[1] - a[1]))
    local p = v3(lerp(a[2], b[2], k), lerp(a[3], b[3], k), lerp(a[4], b[4], k))
    butterfly.pos = p + UP * 0.12 * math.sin(time.now * 9)
end

function start()
    camera.yaw, camera.pitch, camera.dist = 0, 8, 3.6
    story.hook("lamps_out", function()
        table.insert(E.trail, "lamps_out")
        for _, l in LAMPS do
            light(l, 0)
        end
    end)
    warden:look(hero)
    go(function()
        world.fade = 0
        fade_to(1, 0.8)
        wait(0.6)
        E.film = true
        story.play("tale")
        E.film = false
        E.slope = cam.roll
        world.env.exposure, world.env.fog = 1.6, 0.006
        camera.take_over(0.1)
        fade_to(1, 0.6)
        task()
    end)
end

local function close()
    if dist(hero.pos, warden.pos) < 2 then
        return "Talk", function()
            local finished = E.on == 3 and E.reward == 0
            dialogue.play("tale")
            if not finished then return end
            story.finish("back")
            story.letterbox(true)
            story.say("", "By midnight somebody came up the road, and did not ask who had lit it.", 3)
            story.letterbox(false)
            E.off = true
        end
    end
    for i, l in LAMPS do
        if not l.burns and dist(hero.pos, l.e.pos) < 1.5 then
            return "Light", function()
                if i ~= E.on + 1 then
                    E.wrong += 1
                    story.say("You", "Not this one yet.", 1.6)
                    return
                end
                light(l, 1)
                story.finish("lamp" .. i)
                E.on = i
                wait(0.5)
                task()
            end
        end
    end
    return nil
end

local function stride(dt)
    local ahead = vector.normalize(flat(cam.target - cam.pos))
    local way = ahead * input.y + vector.cross(ahead, UP) * input.x
    local k = math.min(vector.magnitude(way), 1)
    if k < 0.1 or E.busy then
        hero.vel = v3()
        return
    end
    hero.vel = vector.normalize(way) * k * (if input:down("sprint") then 4.6 else 1.8)
    turn(hero, yaw_to(v3(), way), 480, dt)
end

function tick(dt)
    story.update(time.real_dt)
    flutter()
    E.hint = nil
    if story.active or dialogue.active then
        hero.vel = v3()
        return
    end
    stride(dt)
    camera.follow(hero, nil, dt)
    if E.busy or not story.current then return end
    local word, tat = close()
    E.hint = word
    if word and input:pressed("use") then
        E.busy = true
        go(function()
            tat()
            E.busy = false
        end)
    end
end

function draw()
    story.draw()
    local q = story.current
    if q and not story.active and not dialogue.active then
        local a = smooth(clamp(q.t / 0.8, 0, 1))
        E.width = ui:measure(q.text, 24) + 90
        ui:gradient(48, 60, E.width, 46, { 0, 0, 0, 0.62 * a }, { 0, 0, 0, 0 }, false)
        ui:rect(48, 60, 3, 46, { 0.95, 0.78, 0.46, a })
        ui:text(68, 91, q.text, { size = 24, color = { 1, 0.97, 0.9, a } })
    end
    if E.hint then
        ui:label(ui.width / 2, 890, ui:key("use") .. "  " .. E.hint, { size = 26, align = 0.5 })
    end
end
