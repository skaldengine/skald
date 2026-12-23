-- Zwischenszenen aus cutscenes/*.toml: Einstellungen der Reihe nach, dazu Spuren auf einer Zeitachse.
-- X.play("ankunft") in go() wartet bis zum Ende. X.play("wache", { background = true }) spielt nur die Spuren.
local camera = require("skald/camera")
local logic = require("skald/logic")
local rigs = require("skald/cutscene/rigs")
local tracks = require("skald/cutscene/tracks")
local save = require("skald/save")
local X = { hooks = {}, active = false }

-- Brennweite eines Vollformats in Millimetern als senkrechter Bildwinkel
function X.lens(mm) return math.deg(2 * math.atan(12 / mm)) end

local function point(p, off)
    if type(p) == "string" then
        local name, bone = string.match(p, "^([^:]+):?(.*)$")
        local e = world:find(name)
        if not e then error("cutscene: the scene has no entity '" .. name .. "'", 0) end
        local o = if off then v3(off[1], off[2], off[3]) else v3()
        -- Wer mitten in der Szene verschwindet, bleibt für die Kamera dort, wo er war
        local last = e.pos + o
        return function()
            if e.alive then last = (if bone ~= "" then e:bone(bone) else e.pos) + o end
            return last
        end, e
    end
    return v3(p[1], p[2], p[3])
end
local function fixed(p) return if type(p) == "function" then p else function() return p end end

-- Schärfe wandert zwischen Zielen: focus_pull = [{ t = 0, at = "mara:head" }, { t = 2, at = "tor" }]
local function puller(list)
    local at = {}
    for i, k in list do
        at[i] = fixed((point(k.at)))
    end
    return function(t)
        local i = 1
        while list[i + 1] and t >= list[i + 1].t - (list[i + 1].time or 0.8) do
            i += 1
        end
        local far = function(k) return vector.magnitude(at[k]() - cam.pos) end
        if i == 1 then return far(1) end
        local secs = list[i].time or 0.8
        local k = smooth((t - (list[i].t - secs)) / secs)
        -- Schärferinge drehen nach dem Kehrwert der Entfernung
        return 1 / lerp(1 / far(i - 1), 1 / far(i), k)
    end
end
-- Eine Einstellung mit Fahrt vom Set
local function rigged(s, blend)
    local at, thing = point(s.rig.at, s.rig.off)
    local f = rigs.make(s.rig, fixed(at), thing)
    local pull = if s.focus_pull then puller(s.focus_pull) else nil
    local f0, f1 = s.fov or 40, s.fov_to or s.fov or 40
    local from = { pos = cam.pos, target = cam.target, fov = cam.fov }
    if s.cut ~= false and not blend then cam:cut() end
    cam.see_through = 0
    local t = 0
    repeat
        local k = if s.linear then t / s.time else smooth(t / s.time)
        local pos, look, fov = f(k)
        fov = fov or lerp(f0, f1, k)
        if blend and t < blend then
            local q = smooth(t / blend)
            pos, look = from.pos + (pos - from.pos) * q, from.target + (look - from.target) * q
            fov = lerp(from.fov, fov, q)
        end
        cam.pos, cam.target, cam.fov, cam.roll = pos, look, fov, s.roll or 0
        cam.aperture = s.aperture or 0
        cam.focus = if pull then pull(t) else vector.magnitude(look - pos)
        t += wait_real(0)
    until t >= s.time or camera.skip
    cam.aperture = 0
end
local function plain(s, blend)
    if s.key then
        camera.fly(s.key, { cut = if blend then false else s.cut })
        return
    end
    local look = point(s.look, s.look_off)
    local v = function(p) return if p then v3(p[1], p[2], p[3]) else nil end
    camera.shot({
        from = v(s.from),
        to = v(s.to),
        look = look,
        look_to = if s.look_to then point(s.look_to, s.look_to_off) else nil,
        fov = s.fov,
        fov_to = s.fov_to,
        time = s.time,
        cut = s.cut,
        roll = s.roll,
        aperture = s.aperture,
        focus = if s.focus then point(s.focus) else nil,
        pull = if s.focus_pull then puller(s.focus_pull) else nil,
        linear = s.linear,
        clear = s.clear,
        blend = blend,
    })
end
-- Was zu einer Einstellung gehört und nebenher läuft
local function accompany(name, i, s, story)
    if s.fade_in then
        world.fade = 0
        go(function() fade_to(1, s.fade_in) end)
    end
    for _, a in s.anim or {} do
        local e = world:find(a.who)
        if a.look then e:look(world:find(a.look)) end
        if a.clip then e:play(a.clip, { fade = a.fade or 0.3, hold = a.hold, speed = a.speed }) end
    end
    if s.mood then world:mood(s.mood, s.mood_time) end
    if s.blur then cam.lens = s.blur end
    if s.event then
        local f = X.hooks[s.event]
        if not f then
            error(`cutscene '{name}', shot {i}: no story.hook is registered for the event '{s.event}'`, 0)
        end
        go(function() f(s) end)
    end
    for _, e in s.sound or {} do
        go(function()
            wait_real(e.t or 0)
            if not camera.skip then audio:play(e.name, { vol = e.vol, pitch = e.pitch }) end
        end)
    end
    for _, f in s.face or {} do
        local e = world:find(f.who)
        go(function()
            wait_real(f.t or 0)
            if camera.skip or not e.alive then return end
            if f.express == "" then
                e:express(nil, f.fade)
            elseif f.express then
                e:express(f.express, f.strength, f.fade)
            end
            if f.set then e:face(f.set) end
            if f.say then e:say(f.say, { text = f.text }) end
        end)
    end
    for _, l in s.line or {} do
        go(function()
            wait_real(l.t or 0)
            if not camera.skip then story.speak(name, l) end
        end)
    end
end

local function run_tracks(d, name, story, of)
    local list = {}
    for _, tr in d.track or {} do
        if tr.shot == of then
            local say = function(who, text, secs, voice, id)
                story.speak(name, { who = who, text = text, secs = secs, voice = voice, id = id })
            end
            table.insert(list, tracks.start(tr, name, say))
        end
    end
    local t, last = 0, 0
    for _, r in list do
        last = math.max(last, r.ends)
    end
    local job = { list = list, last = last }
    if #list == 0 then
        job.over = true
        return job
    end
    -- Der erste Schritt gehört noch zu diesem Bild
    local step = function()
        for _, r in list do
            r.tick(t)
        end
    end
    step()
    job.thread = go(function()
        while t < last and not job.stopped do
            t += wait_real(0)
            if not job.stopped then step() end
        end
        job.over = true
    end)
    job.finish = function(skipped)
        job.stopped = true
        for _, r in list do
            r.finish(skipped)
        end
    end
    return job
end

local function background(d, name, story)
    local job = run_tracks(d, name, story, nil)
    while not job.over do
        wait_real(0)
    end
    if job.finish then job.finish(false) end
    emit("cutscene_end", { name = name })
end
-- Die Einstellungen der Reihe nach. jobs: was an Spuren läuft, whole die der ganzen Szene
local function shots(d, name, story, jobs)
    jobs.whole = run_tracks(d, name, story, nil)
    local i, count = 1, 0
    while d.shot[i] and not camera.skip do
        local s = d.shot[i]
        count += 1
        if count > 1000 then error(`cutscene '{name}' runs in circles`, 0) end
        local to = nil
        if not s.when or logic.check(s.when, `cutscenes/{name}.toml, shot {i}`) then
            if s.lens then s.fov = X.lens(s.lens) end
            if s.lens_to then s.fov_to = X.lens(s.lens_to) end
            cam.sway = s.handheld or d.handheld or 0
            accompany(name, i, s, story)
            if s.name then table.insert(jobs.named, run_tracks(d, name, story, s.name)) end
            local blend = if count == 1 then d.blend_in else nil
            if s.rig then rigged(s, blend) else plain(s, blend) end
            if s.fade_out then fade_to(0, s.fade_out) end
            to = s.go
        end
        i += 1
        if to then
            i = if to == "end" then #d.shot + 1 else 0
            for k, o in d.shot do
                if o.name == to then i = k end
            end
            if i == 0 then error(`cutscene '{name}': there is no shot named '{to}'`, 0) end
        end
    end
    -- Übersprungen, während das Bild schwarz war: Eine spätere Einstellung hätte es wieder hell gemacht
    if camera.skip and world.fade == 0 then
        for k = i, #d.shot do
            if d.shot[k].fade_in then world.fade = 1 end
        end
    end
end
function X.play(name, o)
    o = o or {}
    local story = require("skald/story")
    local d = data("cutscenes/" .. name)
    if o.background then
        go(background, d, name, story)
        return
    end
    story.active, story.name, X.active = true, name, true
    camera.skip, camera.held = false, true
    story.letterbox(d.bars ~= false)
    save.hold(true)
    local mood, lens = world.mood_name, cam.lens
    cam.sway, cam.squeeze = 0, d.squeeze or cam.squeeze
    local jobs = { named = {} }
    -- Geht etwas schief, darf das Spiel nicht mit fester Kamera und Balken stehen bleiben
    local ok, why = pcall(shots, d, name, story, jobs)
    local skipped = camera.skip
    if jobs.whole then table.insert(jobs.named, jobs.whole) end
    for _, j in jobs.named do
        if j.finish then j.finish(skipped) end
    end
    if skipped then emit("skipped", { name = name }) end
    camera.skip, camera.held, story.active, X.active = false, false, false, false
    story.silence()
    -- Was die Szene an Stimmung und Objektiv geändert hat, gilt nur in ihr
    if world.mood_name ~= mood then world:mood(mood, 1) end
    cam.sway, cam.lens, cam.roll = 0, lens, 0
    story.letterbox(false)
    save.hold(false)
    if d.blend_out then camera.take_over(d.blend_out) end
    emit("cutscene_end", { name = name })
    if not ok then error(why, 0) end
end

return X
