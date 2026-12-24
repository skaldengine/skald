-- Eine Zeile sprechen: Untertitel, Stimme, Blicke, Geste und Einstellung, dann warten.
local logic = require("skald/logic")
local subtitles = require("skald/subtitles")
local voice = require("skald/voice")
local view = require("skald/dialogue/camera")
local stage = require("skald/dialogue/stage")
local D = require("skald/dialogue/core")

local LOUD = { angry = true, afraid = true, sad = true, close = true, whisper = true }
local MODES = { close = true, medium = true, over = true, two = true, wide = true, listener = true, keep = true }
local function frame(t, line, e, other, secs)
    if not t.camera or not e then return end
    local want = line.tags.cam
    for _, m in line.moods do
        if not want and MODES[m] then want = m end
    end
    if want == "keep" then return end
    local last = view.current()
    local blend = nil
    if not last then
        -- Erste Einstellung: weich aus dem Spiel heraus
        want = want or "over"
        blend = if vector.magnitude(cam.pos - view.head(e)) < 7 then 1.1 else nil
    elseif not want then
        local same = last.a == e
        local tense = false
        for _, m in line.moods do
            tense = tense or LOUD[m]
        end
        if same and last.t < 6 and not (tense and last.kind ~= "close") then return end
        t.cuts += 1
        want = if tense then "close" elseif same then "medium" elseif t.cuts % 6 == 0 then "two" else "over"
        if want == "over" and t.cuts % 3 == 2 then want = "medium" end
    end
    local a, b = e, other or t.with or e
    if want == "listener" then
        want, a, b = "medium", b, a
    end
    if a == b then b = view.head(a) + dir_of(a.yaw) * 1.6 end
    view.show(want, a, b, blend, secs)
    t.cut_at = 0
end
local function act(t, line, e, other)
    if not e then return end
    -- Wer redet, sieht den anderen an und wird angesehen
    if line.tags.look then
        e:look(stage.thing(line.tags.look))
    elseif other then
        e:look(other)
    end
    for _, o in t.cast do
        if o ~= e and o.alive then o:look(e) end
    end
    local c = D.cast_of(line.who)
    local clip = line.tags.anim
    for _, m in voice.feel(e, line.moods) do
        if c and c.anim[m] then clip = clip or c.anim[m] end
    end
    if clip then
        e:play(c and c.anim[clip] or clip, { fade = 0.35 })
    elseif c and #c.gestures > 0 and rand() < 0.55 then
        -- Nicht zweimal dieselbe Geste hintereinander
        local g = c.gestures[math.random(#c.gestures)]
        if g ~= t.gesture then
            t.gesture = g
            e:play(g, { fade = 0.4 })
        end
    end
end

return function(t, line)
    local text = tr("talk." .. t.file .. "." .. line.key, logic.lookup, line.text)
    local e, name = D.thing(line.who), D.name(line.who)
    if e and not table.find(t.cast, e) then table.insert(t.cast, e) end
    -- Angesprochen ist, wer zuletzt etwas gesagt hat, sonst der Spieler
    local other = if e and t.last and t.last ~= e and t.last.alive then t.last else t.with
    if other == e or other and not other.alive then
        other = nil
        for _, o in t.cast do
            if o ~= e and o.alive then other = o end
        end
    end
    local c = D.cast_of(line.who)
    local stands = tonumber(line.tags.time) or subtitles.time(text, c and c.pace)
    local secs = voice.say(e, line.tags.voice or (t.file .. "/" .. line.key), text, stands)
    local turn = voice.turn
    secs = secs and secs + 0.25 or stands
    D.note({ who = line.who, name = name, text = text })
    emit("line", { who = line.who, name = name, text = text, key = line.key, talk = t.file })
    if line.tags.event then emit(line.tags.event, {}) end
    if line.tags.sound then audio:play(line.tags.sound) end
    act(t, line, e, other)
    frame(t, line, e, other, secs)
    t.last = e or t.last
    local display = D.display or subtitles
    local shown = display.show({
        who = name, key = line.who, text = text, secs = secs, color = c and c.color, quiet = t.quiet,
        voiced = secs ~= stands,
    })
    -- #cut: Der Nächste fällt ins Wort
    local cut = line.tags.cut
    local stop_at = if cut then secs - (tonumber(cut) or 0.35) else secs
    local wait_key = line.tags.hold or not (D.options.auto or t.quiet)
    shown.hold = wait_key
    local at, looked = 0, false
    while at < stop_at or wait_key do
        at += wait_real(0)
        if t.stopped then break end
        if stage.fast and at > 0.05 then break end
        if t.next and at > 0.15 then
            -- Wird die Zeile noch geschrieben, zeigt die Taste erst einmal den Rest
            if not (display.rush and display.rush(shown)) then break end
            t.next = false
        end
        -- Lange Rede: einmal kurz auf den Zuhörer
        if t.camera and not looked and secs > 6 and at > secs * 0.55 and other and not line.tags.cam then
            looked = true
            local s = view.current()
            if s and s.t > 2 and e then
                view.show("over", other, e, nil, 3)
                t.back = { at = at + 1.7, e = e, other = other, secs = secs - at }
            end
        elseif t.back and at > t.back.at then
            view.show("medium", t.back.e, t.back.other, nil, t.back.secs)
            t.back = nil
        end
    end
    t.back, t.next = nil, false
    -- Spricht schon jemand anderes, gehört die Stimme ihm
    if voice.turn == turn and (not t.quiet or not D.active) then voice.stop() end
    display.clear(shown)
end
