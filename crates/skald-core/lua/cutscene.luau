local camera = require("skald/camera")
local logic = require("skald/logic")
local moves = require("skald/camera/moves")
local save = require("skald/save")
local shots = require("skald/cutscene/shots")
local tracks = require("skald/cutscene/tracks")
local X = { hooks = {}, active = false, clock = 0 }
X.lens = shots.lens
local now = nil
local undo = nil

local function fresh(name, o)
    local story = require("skald/story")
    local run = { name = name, clock = 0, from = o.from or 0, to = o.to, jobs = {} }
    run.say = story.speak
    return run
end
local function begin(run, list, of)
    for _, tr in list or {} do
        if tr.shot == of then
            local job = tracks.start(tr, run.name, run.say, run.from - run.clock)
            job.at, job.shot = run.clock, of
            table.insert(run.jobs, job)
        end
    end
end
local function over(run) return camera.skip or run.stop or (run.to ~= nil and run.clock >= run.to) end
local function tick(run)
    for _, j in run.jobs do
        j.tick(run.clock - j.at)
    end
end
local function step(run, left)
    local behind = run.from - run.clock
    local d = if behind > 1e-4 then math.min(behind, left) else wait_real(0)
    run.clock += d
    X.clock = run.clock
    return d
end
local function last_key(run)
    local t = 0
    for _, j in run.jobs do
        t = math.max(t, j.at + j.ends)
    end
    return t
end
local function alone(run)
    local ends = last_key(run)
    while true do
        tick(run)
        if run.clock >= ends or over(run) then return end
        step(run, math.huge)
    end
end

local function own(s)
    local out = {}
    for _, kind in { "anim", "face", "sound", "line" } do
        if not s[kind] then continue end
        local list = {}
        for _, k in s[kind] do
            local i = #list + 1
            k.t = k.t or 0
            while i > 1 and list[i - 1].t > k.t do
                i -= 1
            end
            table.insert(list, i, k)
        end
        table.insert(out, { kind = kind, key = list })
    end
    return out
end
local function call(run, s, i)
    if not s.event then return end
    local f = X.hooks[s.event]
    if not f then
        error(`cutscene '{run.name}', shot {i}: no story.hook is registered for the event '{s.event}'`, 0)
    end
    go(function() f(s) end)
end
local function show(run, d, s, was)
    local blend = s.blend or (if was.first then d.blend_in else nil)
    if s.on and s.cut == false and s.key and not blend then blend = s.key[1].t end
    local start = moves.now()
    local f = shots.make(s, blend ~= nil)
    if f.glides then blend = nil end
    if s.cut ~= false and not blend and not f.glides then cam:cut() end
    local t, last, tail, sway = 0, -1, s.fade_out or 0, s.handheld or d.handheld or 0
    local ends, bright = f.secs + tail, nil
    repeat
        tick(run)
        if run.clock >= run.from - 1e-4 then
            local p = f.at(math.min(t, f.secs))
            p.sway = p.sway or sway
            if blend and t < blend then
                local a = if was.at then was.at(was.t + t) else start
                p = moves.mix(a, p, smooth(t / blend))
            end
            for _, j in run.jobs do
                if j.over then p = j.over(p) end
            end
            moves.show(p)
            cam.see_through = 0
        end
        if f.side then f.side(t, last) end
        if s.fade_in and last < s.fade_in then world.fade = smooth(t / math.max(s.fade_in, 1e-3)) end
        if tail > 0 and t > f.secs then
            bright = bright or world.fade
            world.fade = bright * (1 - smooth((t - f.secs) / tail))
        end
        last = t
        t += step(run, math.max(ends - t, 1e-3))
    until t >= ends or over(run)
    if not over(run) then
        if tail > 0 then world.fade = 0 elseif s.fade_in and s.fade_in > f.secs then world.fade = 1 end
    end
    for _, j in run.jobs do
        if j.shot and j.shot == s.name then j.over = nil end
    end
    return {
        t = f.secs,
        at = function(x)
            local p = f.at(x)
            p.sway = p.sway or sway
            return p
        end,
    }
end
local function film(run, d)
    begin(run, d.track, nil)
    if #(d.shot or {}) == 0 then return alone(run) end
    local i, count, was = 1, 0, { first = true }
    while d.shot[i] and not over(run) do
        local s, to = d.shot[i], nil
        run.shot = i
        count += 1
        if count > 1000 then error(`cutscene '{run.name}' runs in circles`, 0) end
        if not s.when or logic.check(s.when, `cutscenes/{run.name}.toml, shot {i}`) then
            if s.mood then world:mood(s.mood, s.mood_time) end
            if s.blur then cam.lens = s.blur end
            call(run, s, i)
            begin(run, own(s), nil)
            if s.name then begin(run, d.track, s.name) end
            was = show(run, d, s, was)
            to = s.go
        end
        i += 1
        if to then
            i = if to == "end" then #d.shot + 1 else 0
            for k, o in d.shot do
                if o.name == to then i = k end
            end
            if i == 0 then error(`cutscene '{run.name}': there is no shot named '{to}'`, 0) end
        end
    end
end
local function brightness(run, d)
    if world.fade > 0.01 then return 1 end
    for k = run.shot or 1, #(d.shot or {}) do
        if d.shot[k].fade_in then return 1 end
    end
    return 0
end
local function finish(run, skipped)
    for _, j in run.jobs do
        j.finish(skipped)
    end
    local all = run.jobs
    undo = function()
        for i = #all, 1, -1 do
            if all[i].undo then all[i].undo() end
        end
    end
end
local function brighten(goal)
    go(function()
        local t, last = 0, world.fade
        while t < 0.35 and math.abs(world.fade - last) < 0.002 do
            t += wait_real(0)
            if math.abs(world.fade - last) >= 0.002 then return end
            world.fade = goal * smooth(t / 0.35)
            last = world.fade
        end
    end)
end

function X.play(name, o)
    o = o or {}
    local d = data("cutscenes/" .. name)
    local run = fresh(name, o)
    if o.background then
        go(function()
            begin(run, d.track, nil)
            alone(run)
            finish(run, false)
            emit("cutscene_end", { name = name })
        end)
        return { stop = function() run.stop = true end }
    end
    local story = require("skald/story")
    local seen = #(d.shot or {}) > 0
    now = run
    story.active, story.name, X.active, X.clock = true, name, true, 0
    camera.skip, camera.held = false, seen
    story.letterbox(d.bars ~= false)
    save.hold(true)
    local mood, lens, before = world.mood_name, cam.lens, moves.now()
    cam.sway, cam.squeeze = 0, d.squeeze or cam.squeeze
    local ok, why = pcall(film, run, d)
    local skipped, dark = camera.skip, false
    if skipped and not run.stop then
        local goal, secs = brightness(run, d), d.skip_fade or 0.2
        dark = goal > 0 and secs > 0
        if dark then fade_to(0, secs) end
        world.fade = goal
    end
    local done, more = pcall(finish, run, skipped)
    if not done then ok, why = false, why or more end
    if skipped then emit("skipped", { name = name }) end
    camera.skip, camera.held, story.active, X.active = false, false, false, false
    story.silence()
    if world.mood_name ~= mood then world:mood(mood, 1) end
    cam.lens = lens
    if seen then
        if d.camera_after then camera.face(d.camera_after) end
        if d.blend_out and not dark then
            camera.take_over(d.blend_out, before.aperture)
        else
            cam.roll, cam.aperture, cam.sway, camera.fresh = 0, before.aperture, 0, true
        end
    end
    story.letterbox(false)
    save.hold(false)
    if dark then
        local goal = world.fade
        world.fade = 0
        brighten(goal)
    end
    now = nil
    emit("cutscene_end", { name = name })
    if not ok then error(why, 0) end
    return not skipped and not run.stop
end
function X.again(name, o)
    if now then
        now.stop = true
        while X.active do
            wait_real(0)
        end
    end
    local whole
    repeat
        if undo then undo() end
        undo = nil
        whole = X.play(name, o)
    until not (whole == true and o and o.loop)
end

return X
