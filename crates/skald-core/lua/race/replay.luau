-- Wiederholung: Das Programm schreibt mit, wo alle Autos waren, hier läuft das Band noch einmal, und eine Regie sucht
-- die Kameras aus. `race.start{ replay = true }` schreibt mit, `race.replay.play()` zeigt es.
local drive = require("skald/drive")
local camera = require("skald/drive/camera")
local hud = require("skald/drive/hud")
local X = { on = false, t = 0, speed = 1, paused = false, moments = {} }
local OPTIONS = {
    who = false, from = false, to = false, speed = 1, moments = false, loop = false, hud = true, on_end = false,
    views = { "tv", "heli", "tv", "wheel", "side", "tv", "back", "chase", "nose", "tv", "bumper" },
}
local cars, writing = {}, false
-- Wer zuletzt vor wem lag, und wann wieder nachgesehen wird
local lead, look = {}, 0
local o, clips, clip = nil, {}, 1
local seat = { view = "tv", now = {}, device = { look_x = 0 }, cam = cam }
local shot = { left = 0, n = 0, who = nil }

-- Ab jetzt mitschreiben. `keep`: Sekunden, die das Band behält
function X.record(list, keep)
    if X.on then X.stop() end
    world:record_cars(if type(keep) == "number" then keep else 600)
    cars, writing, X.moments = table.clone(list), true, {}
    lead, look = {}, 0
end
-- Das nächste Rennen will keine. Was ein Spiel selbst mit `world:record_cars` schreibt, geht weiter
function X.forget()
    if not writing then return end
    world:record_cars(0)
    cars, writing, X.moments, lead = {}, false, {}, {}
end
-- Augenblicke, die man noch einmal sehen will
local function moment(kind, who, with)
    local last = X.moments[#X.moments]
    if last and time.now - last.t < 2.5 and last.kind == kind then return end
    table.insert(X.moments, { t = time.now, kind = kind, who = who, with = with })
    if #X.moments > 60 then table.remove(X.moments, 1) end
end
on("crash", function(e)
    if writing and not X.on and e.speed > 8 and table.find(cars, e.who) then moment("crash", e.who, e.with) end
end)
on("race_finish", function(e)
    if writing and not X.on and e.place == 1 then moment("finish", e.who) end
end)
-- Überholt hat, wer eben noch hinter jemandem lag und beide fahren
function X.watch(dt)
    if not writing or X.on then return end
    look -= dt
    if look > 0 then return end
    look = 0.5
    for i, a in cars do
        for k = i + 1, #cars do
            local b = cars[k]
            if not (a.alive and b.alive) then continue end
            local d = a.car.total - b.car.total
            local key = i * 100 + k
            local old = lead[key]
            if math.abs(d) < 3 then continue end
            local first = d > 0
            if old ~= nil and old ~= first and math.abs(d) < 40 and math.min(a.car.speed, b.car.speed) > 12 then
                moment("overtake", if first then a else b, if first then b else a)
            end
            lead[key] = first
        end
    end
end

-- Auf wen die Regie jetzt sieht: das Auto des Augenblicks, das gewünschte, oder das mit dem nächsten Verfolger
local function subject()
    local c = clips[clip]
    if c.who and c.who.alive then return c.who end
    if o.who and o.who ~= "all" then return o.who end
    local best, near = nil, 1e9
    for _, a in cars do
        if not a.alive then continue end
        for _, b in cars do
            if b == a or not b.alive then continue end
            local d = vector.magnitude(a.pos - b.pos)
            if d < near and a.car.speed > 5 and vector.dot(b.pos - a.pos, a.car.forward) < 0 then best, near = a, d end
        end
    end
    return best or cars[1]
end
-- Nach hinten zu sehen lohnt sich nur, wenn dort jemand ist
local function chased(e)
    if not (e and e.alive) then return false end
    for _, b in cars do
        if b ~= e and b.alive then
            local d = b.pos - e.pos
            if vector.magnitude(d) < 30 and vector.dot(d, e.car.forward) < 0 then return true end
        end
    end
    return false
end
-- Nächste Einstellung
function X.next()
    if not X.on then return end
    shot.who = subject()
    for _ = 1, #o.views do
        shot.n = shot.n % #o.views + 1
        seat.view = o.views[shot.n]
        if seat.view ~= "back" or chased(shot.who) then break end
    end
    shot.left = 4.5 + (shot.n * 7 % 5) * 0.8
    camera.cut(seat)
end
local function film()
    if shot.who and shot.who.alive then camera.step(seat, shot.who.car, time.dt) end
end
local function open(n)
    local c = clips[n]
    local shown = world:replay_cars(c.from)
    -- Liegt der Anfang in einer Lücke und kam das Band von weiter hinten, hielt es davor an
    if shown < c.from - 0.001 then shown = world:replay_cars(c.from) end
    clip, X.t, c.from = n, shown, shown
    X.next()
end

function X.play(options)
    local first, last = world:recorded_cars()
    if not first then error("race.replay.play: nothing was recorded, use race.start{ replay = true }", 2) end
    if X.on then X.stop() end
    o = table.clone(OPTIONS)
    for k, v in options or {} do
        if OPTIONS[k] == nil then error(`race.replay.play has no option '{k}', see racing.md`, 2) end
        o[k] = v
    end
    if type(o.who) == "string" and o.who ~= "all" then o.who = world:find(o.who) end
    clips = {}
    if o.moments then
        for _, m in X.moments do
            local from, to = math.max(m.t - 4, first), math.min(m.t + 2.5, last)
            local c = { from = from, to = to, who = m.who, kind = m.kind, at = m.t }
            if to - from > 1 then table.insert(clips, c) end
        end
    end
    if #clips == 0 then clips = { { from = o.from or first, to = math.min(o.to or last, last) } } end
    X.on, X.speed, X.paused, shot.n = true, o.speed, false, 0
    camera.film = film
    open(1)
end
function X.stop()
    if not X.on then return end
    X.on, camera.film = false, nil
    camera.sit(seat, nil)
    world:replay_cars(nil)
    cam:cut()
end
-- So viele Sekunden weiter oder zurück
function X.skip(seconds)
    if not X.on then return end
    X.t = clamp(X.t + seconds, clips[clip].from, clips[clip].to)
    camera.cut(seat)
end
-- Bedienung mit einem Gerät: rechts und links spult, `use` hält an, `camera` wechselt die Einstellung
function X.input(device)
    if not X.on then return end
    local by = device.x
    if math.abs(by) > 0.3 then X.t += by * time.dt * 12 end
    if device:pressed("use") then X.paused = not X.paused end
    if (pcall(device.down, device, "camera")) and device:pressed("camera") then X.next() end
end
function X.step(dt)
    if not X.on then return end
    local c = clips[clip]
    -- Um einen Aufprall herum läuft das Band langsamer
    local slow = if c.kind == "crash" then lerp(0.3, 1, smooth(clamp(math.abs(X.t - c.at) - 0.3, 0, 1))) else 1
    if not X.paused then X.t += dt * X.speed * slow end
    shot.left -= dt
    if X.t >= c.to then
        if clip < #clips then
            open(clip + 1)
        elseif o.loop then
            open(1)
        else
            local f = o.on_end
            X.stop()
            if f then go(f) end
            return
        end
    elseif shot.left <= 0 and not X.paused then
        X.next()
    end
    X.t = math.max(X.t, clips[clip].from)
    -- Während einer früheren Wiederholung schrieb niemand mit: Dort springt das Band weiter
    local shown = world:replay_cars(X.t)
    local jump = math.abs(shown - X.t)
    if jump > 0.001 then X.t = shown end
    if jump > 0.1 then camera.cut(seat) end
end
function X.hud()
    if not X.on or not o.hud then return end
    local c = clips[clip]
    local k = clamp((X.t - c.from) / math.max(c.to - c.from, 0.1), 0, 1)
    local blink = X.paused or time.now % 1.2 < 0.8
    ui:ring(78, 84, 9, 9, 1, { 1, 0.2, 0.15, if blink then 1 else 0.15 })
    hud.say(100, 94, if X.paused then "PAUSE" else "REPLAY", { size = 30, color = { 1, 1, 1, 0.95 }, weight = 0.08 })
    local name = shot.who and shot.who.alive and shot.who.name
    if name then hud.say(64, 130, (name:gsub("<", "<<")), { size = 22, color = { 1, 1, 1, 0.6 } }) end
    local wide = ui.width - 128
    ui:rect(64, 1016, wide, 4, { 1, 1, 1, 0.2 }, 2)
    ui:rect(64, 1016, wide * k, 4, { 1, 1, 1, 0.9 }, 2)
end
return X
