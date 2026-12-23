-- Erzählen: Untertitel, Zwischenszenen aus Text (cutscenes/*.toml), Aufgaben, Letterbox.
local camera = require("skald/camera")
local subtitles = require("skald/subtitles")
local cutscene = require("skald/cutscene")
local voice = require("skald/voice")
local D = require("skald/dialogue/core")
local S = { bars = 0, line = nil, active = false, quests = {}, done = {}, skip_hold = 0 }
local want_bars = 0

-- Zeile zeigen. In go() benutzen, wartet bis sie fertig ist.
function S.say(who, text, secs, voice)
    secs = secs or math.max(2.2, #text * 0.062)
    if voice then audio:play(voice) end
    local l = subtitles.show({ who = who, text = text, secs = secs })
    S.line = l
    local t = 0
    repeat
        t += wait_real(0)
    until t >= secs or S.line ~= l or camera.skip
    if S.line == l then S.silence() end
end
function S.silence()
    if S.line then subtitles.clear(S.line) end
    S.line = nil
end
-- Zeile einer Zwischenszene: übersetzt, mit Aufnahme, wenn es eine gibt
function S.speak(name, l)
    local key = l.id or _line_key(l.who or "", l.text)
    local text = tr("cutscene." .. name .. "." .. key, nil, l.text)
    local who = if l.who and l.who ~= "" then tr("cutscene.who." .. _line_key("", l.who), nil, l.who) else l.who
    local stands = l.secs or math.max(2.2, #text * 0.062)
    local e = if l.who and l.who ~= "" then D.thing(l.who) else nil
    S.say(who, text, voice.say(e, "cutscene/" .. key, text, stands, true) or stands, l.voice)
end

function S.letterbox(on) want_bars = if on then 1 else 0 end
-- Eigener Schritt für Zwischenszenen: S.hook("eis", function(shot) … end), in der toml: event = "eis"
function S.hook(name, f) cutscene.hooks[name] = f end
-- Zwischenszene abspielen: S.play("erwachen"). Lange Drücken der Überspringen-Taste kürzt ab.
function S.play(name, o) cutscene.play(name, o) end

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
    subtitles.lift(118 * S.bars * 0.8)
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
    if S.active and S.skip_hold > 0.02 then
        ui:ring(ui.width - 70, 1010, 20, 4, S.skip_hold / 0.7, { 0.95, 0.9, 0.8, 0.9 })
    end
end

return S
