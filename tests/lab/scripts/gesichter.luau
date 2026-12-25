-- Belongs to scenes/gesichter.toml: a face close up. The monk tells three sentences, then he waits.
-- use = again from the start, left and right = go through the expressions, up = tears, stick or mouse = turn the camera
local monk = world:find("monk")

-- What he says and what his face does meanwhile. t = seconds after the first word
local tale = {
    {
        say = "gesichter_1",
        text = "They say the mountain sleeps. It does not sleep. It listens.",
        mood = { { t = 0, "stern", 0.55 }, { t = 2.9, "dread", 0.75 }, { t = 4.4, "dread", 1.0 } },
        rest = 1.3,
    },
    {
        say = "gesichter_2",
        text = "I was a boy when it called my brother by his name. He went up to answer.",
        mood = { { t = 0, "memory", 0.9 }, { t = 3.6, "mournful", 0.7 } },
        away = true,
        rest = 1.6,
    },
    {
        say = "gesichter_3",
        text = "Sixty winters I have kept this fire, so that someone is awake when he comes home.",
        mood = { { t = 0, "mournful", 0.45 }, { t = 3.4, "hope", 0.9 } },
        tears = true,
        rest = 2.5,
    },
}
local SHOW = { "calm", "happy", "warm", "angry", "afraid", "sad", "surprised", "disgusted", "contempt", "pain",
    "thinking", "tired", "stern", "mournful" }
local EYES, AWAY = v3(0, 1.64, -0.08), v3(-1.6, 1.55, -1.7)

local yaw, pitch, dist0 = 14, 2, 1.02 -- camera around the head
local told, shown = nil, 0
local line, line_a = "", 0
local tears, tears_goal = 0, 0

local function tell()
    store.told = 0
    tears_goal = 0
    monk:express("calm", 1, 0.8)
    wait(1.2)
    for k, s in tale do
        if s.away then monk:look(AWAY) end
        local secs = monk:say(s.say, { text = s.text })
        local start = time.now
        for i, m in s.mood do
            wait(math.max(m.t - (time.now - start), 0))
            local last = s.mood[i - 1]
            if last and last[1] ~= m[1] then monk:express(last[1], 0, 1.1) end
            if i == 1 then monk:express(nil, 0, 0.9) end
            monk:express(m[1], m[2], 0.8)
            if i == 2 then monk:look(cam.pos) end
        end
        if s.tears then tears_goal = 1 end
        wait(math.max(secs - (time.now - start), 0) + s.rest)
        store.told = k
    end
    monk:express(nil, 0, 2)
    monk:express("calm", 1, 2)
end

local function begin()
    if told then stop(told) end
    monk:hush()
    monk:express(nil, 0, 0.3)
    told = go(tell)
end

on("say", function(e)
    line = e.text
    go(function()
        local mine = e.text
        wait(e.secs + 0.5)
        if line == mine then line = "" end
    end)
end)

function start()
    cam.see_through = 0
    world.fade = 0
    tween(1.5, function(k) world.fade = k end)
    begin()
end

function tick(dt)
    if input:pressed("use") then begin() end
    local step = (if input:pressed("right") then 1 else 0) - (if input:pressed("left") then 1 else 0)
    if step ~= 0 then
        if told then stop(told) end
        told = nil
        monk:hush()
        monk:express(nil, 0, 0.3)
        shown = (shown + step - 1) % #SHOW + 1
        monk:express(SHOW[shown], 1, 0.5)
        monk:look(cam.pos)
    end
    if input:pressed("up") then tears_goal = 1 - tears_goal end
    tears = damp(tears, tears_goal, if tears_goal > tears then 0.35 else 1.5, dt)
    monk:face({ tears = tears, wet = tears * 0.5 })

    yaw = clamp(yaw - input.look_x * 0.4 - input.x * 40 * dt, -115, 115)
    pitch = clamp(pitch - input.look_y * 0.3, -25, 40)
    dist0 = clamp(dist0 - input.y * 0.6 * dt, 0.35, 2.6)
    local drift = math.sin(time.now * 0.11) * 3
    local a, p = math.rad(yaw + drift), math.rad(pitch)
    cam.target = v3(0, EYES.y - 0.015, -0.02)
    cam.pos = cam.target + v3(math.sin(a) * math.cos(p), math.sin(p), -math.cos(a) * math.cos(p)) * dist0
    cam.fov, cam.aperture = 27, 0.35
    cam.focus = dist0 - 0.085
    line_a = damp(line_a, if line ~= "" then 1 else 0, 7, dt)
end

function draw()
    if line_a > 0.02 and line ~= "" then
        local rows = ui:wrap(line, 25, 1000)
        for i, r in rows do
            local color = { 0.94, 0.90, 0.84, line_a }
            ui:text(ui.width / 2, 960 + i * 36, r, { size = 25, align = 0.5, color = color, shadow = 0.9 })
        end
    end
    if told == nil and shown > 0 then
        ui:text(ui.width / 2, 1030, SHOW[shown], { size = 24, align = 0.5, color = { 1, 1, 1, 0.8 }, shadow = 0.8 })
    end
end
