-- Erzählen: Untertitel, Zwischenszenen aus Text (cutscenes/*.toml), Aufgaben, Letterbox.
local camera = require("skald/camera")
local S = { bars = 0, line = nil, active = false, quests = {}, done = {}, skip_hold = 0 }
local want_bars = 0
local hooks = {}

-- Zeile zeigen. In go() benutzen, wartet bis sie fertig ist.
function S.say(who, text, secs, voice)
    secs = secs or math.max(2.2, #text * 0.062)
    S.line = { who = who, text = text, t = 0, secs = secs }
    if voice then audio:play(voice) end
    local l = S.line
    local t = 0
    repeat
        t += wait_real(0)
    until t >= secs or S.line ~= l or camera.skip
    if S.line == l then S.line = nil end
end

function S.letterbox(on) want_bars = if on then 1 else 0 end
-- Eigener Schritt für Zwischenszenen: S.hook("eis", function(shot) … end), in der toml: event = "eis"
function S.hook(name, f) hooks[name] = f end

local function point(p, off)
    if type(p) == "string" then
        local name, bone = string.match(p, "^([^:]+):?(.*)$")
        local e = world:find(name)
        if not e then error("cutscene: the scene has no entity '" .. name .. "'", 0) end
        local o = if off then v3(off[1], off[2], off[3]) else v3()
        return function() return (if bone ~= "" then e:bone(bone) else e.pos) + o end
    end
    return v3(p[1], p[2], p[3])
end

-- Zwischenszene abspielen: S.play("erwachen"). Lange Drücken der Überspringen-Taste kürzt ab.
function S.play(name)
    local d = data("cutscenes/" .. name)
    S.active, S.name = true, name
    camera.skip = false
    S.letterbox(d.bars ~= false)
    local mood, lens = world.mood_name, cam.lens
    for i, s in d.shot do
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
        if s.lens then cam.lens = s.lens end
        if s.event then
            if not hooks[s.event] then
                error(
                    "cutscene '"
                        .. name
                        .. "', shot "
                        .. i
                        .. ": no story.hook is registered for the event '"
                        .. s.event
                        .. "'",
                    0
                )
            end
            go(function() hooks[s.event](s) end)
        end
        for _, e in s.sound or {} do
            go(function()
                wait_real(e.t or 0)
                if not camera.skip then audio:play(e.name, { vol = e.vol, pitch = e.pitch }) end
            end)
        end
        for _, l in s.line or {} do
            go(function()
                wait_real(l.t or 0)
                if not camera.skip then S.say(l.who, l.text, l.secs, l.voice) end
            end)
        end
        if s.key then
            camera.fly(s.key, { cut = s.cut })
            if s.fade_out then fade_to(0, s.fade_out) end
            if camera.skip then break end
            continue
        end
        local look = point(s.look, s.look_off)
        camera.shot({
            from = v3(s.from[1], s.from[2], s.from[3]),
            to = if s.to then v3(s.to[1], s.to[2], s.to[3]) else nil,
            look = look,
            look_to = if s.look_to then point(s.look_to, s.look_to_off) else nil,
            fov = s.fov,
            fov_to = s.fov_to,
            time = s.time,
            cut = s.cut,
            roll = s.roll,
            aperture = s.aperture,
            focus = if s.focus then point(s.focus) else nil,
            linear = s.linear,
            clear = s.clear,
        })
        if s.fade_out then fade_to(0, s.fade_out) end
        if camera.skip then break end
    end
    -- Was die Szene an Stimmung und Objektiv geändert hat, gilt nur in ihr
    if world.mood_name ~= mood then world:mood(mood, 1) end
    cam.lens = lens
    if camera.skip then emit("skipped", { name = name }) end
    camera.skip, S.active, S.line = false, false, nil
    S.letterbox(false)
end

-- Aufgaben ------------------------------------------------------------------
function S.quest(id, text)
    S.quests[id] = { id = id, text = text, t = 0 }
    S.current = S.quests[id]
    store.quest = id
    emit("quest", S.current)
end

function S.finish(id)
    if S.quests[id] then
        S.done[id] = true
        if S.current == S.quests[id] then S.current = nil end
        emit("quest_done", { id = id })
    end
end

function S.update(real)
    S.bars = damp(S.bars, want_bars, 5, real)
    if S.line then
        S.line.t += real
    end
    if S.current then
        S.current.t += real
    end
    if S.active and input:down("skip") then
        S.skip_hold += real
        if S.skip_hold > 0.7 then
            camera.skip = true
            S.skip_hold = 0
        end
    else
        S.skip_hold = 0
    end
end

-- Einen Untertitel zeichnen, so wie der Spieler ihn eingestellt hat. x ist die Mitte, y die oberste Grundlinie
function S.line_at(x, y, who, text, a, max, k)
    local size = 25 * k * settings:get("access.subtitle_size") / 100
    local gap = size * 1.6
    max = math.min(max * math.max(1, settings:get("access.subtitle_size") / 130), ui.width - 60)
    local rows = ui:wrap(text, size * 1.02, max)
    -- Lange oder große Texte wachsen nach oben
    y -= math.max(0, #rows - 2) * gap
    local named = who and who ~= "" and settings:get("access.speaker_names")
    local back = settings:get("access.subtitle_background") / 100
    if back > 0 then
        local wide = if named then ui:measure(who, size * 0.68, 4 * k) else 0
        for _, r in rows do
            wide = math.max(wide, ui:measure(r, size, 0.6 * k))
        end
        local top = y - size * (if named then 2.9 else 1.7)
        local low = y + (#rows - 1) * gap + size * 0.75
        ui:rect(x - wide / 2 - size, top, wide + size * 2, low - top, { 0, 0, 0, back * a }, size * 0.3)
    end
    if named then
        local o = { size = size * 0.68, align = 0.5, spacing = 4 * k, color = { 0.93, 0.76, 0.46, a }, shadow = 0.9 }
        ui:text(x, y - size * 1.52, who, o)
    end
    for i, r in rows do
        local o = { size = size, align = 0.5, spacing = 0.6 * k, color = { 0.95, 0.96, 0.98, a }, shadow = 1 }
        ui:text(x, y + (i - 1) * gap, r, o)
    end
end

function S.draw()
    if S.bars > 0.003 then
        local h = 118 * S.bars
        ui:rect(0, 0, ui.width, h, { 0, 0, 0, 1 })
        ui:rect(0, 1080 - h, ui.width, h, { 0, 0, 0, 1 })
    end
    local l = S.line
    if l and settings:get("access.subtitles") then
        local a = math.min(l.t / 0.25, (l.secs - l.t) / 0.3, 1)
        local y = 1080 - 118 * S.bars - (if S.bars > 0.5 then 74 else 150)
        if a > 0 then S.line_at(ui.width / 2, y, l.who, l.text, a, 1050, 1) end
    end
    if S.active and S.skip_hold > 0.02 then
        ui:ring(ui.width - 70, 1010, 20, 4, S.skip_hold / 0.7, { 0.95, 0.9, 0.8, 0.9 })
    end
end

return S
