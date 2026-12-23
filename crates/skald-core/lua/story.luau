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
        for _, f in s.face or {} do
            local e = world:find(f.who)
            go(function()
                wait_real(f.t or 0)
                if camera.skip then return end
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

function S.draw()
    if S.bars > 0.003 then
        local h = 118 * S.bars
        ui:rect(0, 0, ui.width, h, { 0, 0, 0, 1 })
        ui:rect(0, 1080 - h, ui.width, h, { 0, 0, 0, 1 })
    end
    local l = S.line
    if l then
        local a = math.min(l.t / 0.25, (l.secs - l.t) / 0.3, 1)
        if a > 0 then
            local y = 1080 - 118 * S.bars - (if S.bars > 0.5 then 74 else 150)
            local rows = ui:wrap(l.text, 25, 1050)
            if l.who and l.who ~= "" then
                ui:text(
                    ui.width / 2,
                    y - 38,
                    l.who,
                    { size = 17, align = 0.5, spacing = 4, color = { 0.93, 0.76, 0.46, a }, shadow = 0.9 }
                )
            end
            for i, r in rows do
                ui:text(
                    ui.width / 2,
                    y + (i - 1) * 40,
                    r,
                    { size = 25, align = 0.5, spacing = 0.6, color = { 0.95, 0.96, 0.98, a }, shadow = 1 }
                )
            end
        end
    end
    if S.active and S.skip_hold > 0.02 then
        ui:ring(ui.width - 70, 1010, 20, 4, S.skip_hold / 0.7, { 0.95, 0.9, 0.8, 0.9 })
    end
end

return S
