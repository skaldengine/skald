-- Gespräche aus dialogue/*.talk. In go(): D.play("camp") wartet bis zum Ende, D.start("camp") läuft nebenher.
-- Untertitel, Stimme, Blicke, Gesten und Kamera kommen von selbst, Kennzeichen in der Datei greifen ein.
local subtitles = require("skald/subtitles")
local voice = require("skald/voice")
local view = require("skald/dialogue/camera")
local stage = require("skald/dialogue/stage")
local choices = require("skald/dialogue/choices")
local step = require("skald/dialogue/steps")
local save = require("skald/save")
local D = require("skald/dialogue/core")
local hold = 0

local function any(list)
    for _, a in list do
        if input:pressed(a) then return true end
    end
    return false
end

-- Beginn und Ende ---------------------------------------------------------------
local function finish(t)
    -- Abgebrochen kommt der Ablauf selbst noch einmal hier vorbei
    if t.over then return end
    t.over = true
    if D.now == t then
        hold = 0
        D.now = nil
        D.active = false
        stage.fast = false
        view.finish(t.o.back)
        save.hold(false)
    end
    for _, e in t.cast do
        if e.alive then
            e:look(nil)
            voice.feel(e, {})
        end
    end
    emit("talk_end", { talk = t.file })
end
local function run(t)
    local count = 0
    while not t.stopped do
        count += 1
        local before = time.now
        -- Geht ein Schritt schief, darf das Spiel nicht mit fester Kamera und ohne Tasten stehen bleiben
        local ok, more = pcall(step, t)
        if not ok then
            finish(t)
            error(more, 0)
        end
        if not more then break end
        if count > 10000 then
            finish(t)
            error(`dialogue/{t.file}.talk runs in circles without a line`, 0)
        end
        if time.now ~= before then count = 0 end
    end
    finish(t)
end
-- file: "camp" oder "camp/knoten". o: with (Ding, das zuhört, sonst der Spieler), camera, back (Sekunden zurück)
function D.start(file, o)
    o = o or {}
    local name, node = string.match(file, "^(.-)/([^/]+)$")
    name, node = name or file, node or "start"
    local talk = D.talk_of(name)
    if D.now then D.stop() end
    local with = o.with or D.thing(D.hero())
    local t = { file = name, talk = talk, stack = o.stack or {}, cast = {}, cuts = 0 }
    t.pc = o.pc or D.node_of(talk, node)
    t.o, t.with = o, with
    -- In einem flachen Bild gibt es keine Einstellungen, dort bleibt die Kamera des Spiels
    t.camera = o.camera ~= false and D.options.camera and not canvas.active
    if with then table.insert(t.cast, with) end
    D.now, D.active = t, true
    D.pause_banter(true)
    save.hold(true)
    -- Kamera auf den, der als Erster spricht
    local first
    for i = t.pc, #talk.ops do
        local op = talk.ops[i]
        if op.op == "line" and D.thing(op.who) and D.thing(op.who) ~= with then
            first = D.thing(op.who)
            break
        end
    end
    if t.camera and first then
        view.begin(first, with or first)
        table.insert(t.cast, first)
        t.last = first
    elseif t.camera then
        t.camera = false
    end
    emit("talk", { talk = name, node = node })
    go(run, t)
    return t
end
function D.play(file, o)
    local t = D.start(file, o)
    while not t.over do
        wait_real(0)
    end
end
-- Abbrechen, etwa weil ein Kampf beginnt
function D.stop()
    local t = D.now
    if not t then return end
    t.stopped = true
    voice.stop()
    local display = D.display or subtitles
    display.clear()
    choices.cancel()
    finish(t)
end
-- Für Bots und eigene Anzeigen: was gerade zur Wahl steht, und die Wahl selbst (Nummer oder Anfang des Texts)
function D.choices() return choices.list() end
function D.choose(what) return choices.pick(what) end
function D.next() if D.now then D.now.next = true end end

-- Nebenbei --------------------------------------------------------------------
-- D.bark("guard/greet"): kurze Zeile ohne Kamera, fällt weg, solange ein Gespräch läuft.
-- D.banter("road/talk"): Unterhaltung unterwegs, hält bei einem Gespräch an und geht danach weiter
local banter = nil
local function aside(file, o, paused)
    local name, node = string.match(file, "^(.-)/([^/]+)$")
    name, node = name or file, node or "start"
    local talk = D.talk_of(name)
    local t = { file = name, talk = talk, pc = D.node_of(talk, node), stack = {}, cast = {}, cuts = 0, quiet = true }
    t.o, t.camera, t.paused = o or {}, false, paused
    if paused ~= nil then banter = t end
    go(function()
        while not t.stopped do
            while t.paused and not t.stopped do
                wait_real(0.2)
            end
            if t.stopped then break end
            local at = t.pc
            local ok, more = pcall(step, t)
            if not ok then
                t.over = true
                if banter == t then banter = nil end
                error(more, 0)
            end
            if not more then break end
            -- Unterbrochen: die Zeile kommt noch einmal
            if t.again then
                t.pc, t.again = at, false
            end
        end
        t.over = true
        if banter == t then banter = nil end
    end)
    return t
end
function D.bark(file, o)
    if D.active or banter and not banter.paused then return nil end
    return aside(file, o)
end
function D.banter(file, o)
    if banter then
        banter.stopped = true
        if not D.active then voice.stop() end
    end
    return aside(file, o, D.active)
end
function D.pause_banter(on)
    if not banter or banter.paused == on then return end
    banter.paused = on
    if on then
        banter.again, banter.next = true, true
    end
end

-- Speichern mitten im Gespräch
on("saving", function()
    local t = D.now
    store._talk = if t
        then {
            file = t.file,
            pc = math.max(t.resume or t.choosing or t.pc - 1, 1),
            stack = t.stack,
            stamp = t.talk.stamp,
        }
        else nil
end)
local function resume()
    local s = store._talk
    store._talk = nil
    if not s or not world.restored then return end
    local talk = _story("talk", s.file)
    if not talk then return end
    -- Hat sich der Text geändert, beginnt der Knoten von vorn
    if talk.stamp ~= s.stamp then
        local node, best = "start", 0
        for n, pc in talk.nodes do
            if pc <= s.pc and pc > best then
                node, best = n, pc
            end
        end
        D.start(s.file .. "/" .. node)
        return
    end
    D.start(s.file, { pc = s.pc, stack = s.stack })
end
local first = true
on_tick(function(_, real)
    if first then
        first = false
        resume()
    end
    if D.active ~= (banter ~= nil and banter.paused) then D.pause_banter(D.active) end
    if not D.active then return end
    local o = D.options
    if input:down(o.skip) then
        hold += real
        if hold > 0.45 then stage.fast = true end
    else
        if hold > 0 and hold <= 0.45 then D.now.next = true end
        hold, stage.fast = 0, false
    end
    D.skip = math.min(hold / 0.45, 1)
    if not choices.open() and any(o.next) then D.now.next = true end
    if not choices.open() then input:seize() end
end, -60)

return D
