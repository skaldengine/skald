-- Speichern: Plätze, automatische Spielstände, Rückkehrpunkte. Was in der Welt bewegt, zerbrochen oder geöffnet wurde,
-- schreibt die Engine selbst auf. on("saving", f): vorher noch etwas in store ablegen.
local S = { played = store._played or 0, holds = 0, every = 0, notice = 0 }
-- Spielzeit beim letzten Speichern. Sie gilt über Szenen hinweg, sonst speicherte jede neue Szene sofort
S.last = store._saved_at or S.played
local rules = _saves.rules()
-- Was auf eine ruhige Stelle wartet: von selbst, und der Rückkehrpunkt. Einer verdrängt den anderen nicht
local waiting = {}

local function put(slot, o)
    emit("saving", { slot = slot })
    store._played, store._saved_at = S.played, S.played
    _saves.write(slot, {
        name = o.name or S.place and S.place() or "",
        info = o.info,
        auto = o.auto,
        played = S.played,
        picture = o.picture ~= false,
    })
    S.last = S.played
    emit("saved", { slot = slot, auto = o.auto == true })
end
-- save.write("slot1", { name = "Am Feuer" })
function S.write(slot, o) put(slot, o or {}) end

-- Automatisch, reihum auf mehreren Plätzen. Wartet, bis keine Zwischenszene und kein Gespräch mehr läuft
function S.auto(name) waiting.auto = { name = name } end
-- Ab hier geht es nach einer Niederlage weiter: save.retry()
function S.checkpoint(name) waiting.point = { name = name, slot = "checkpoint" } end
function S.retry()
    if S.exists("checkpoint") then S.load("checkpoint") else world:load(world.scene) end
end
-- Während etwas läuft, das man nicht halb speichern kann: save.hold(true) … save.hold(false)
function S.hold(on) S.holds = math.max(S.holds + (if on then 1 else -1), 0) end

function S.list() return _saves.list() end
function S.exists(slot)
    for _, h in S.list() do
        if h.slot == slot then return true end
    end
    return false
end
-- Plätze, deren Datei sich nicht mehr lesen lässt. In save.list() fehlen sie
function S.damaged() return _saves.damaged() end
-- Kam der letzte Spielstand nicht auf die Platte?
function S.failed() return _saves.failed() end
-- Name des Bilds für ui:image, nil = keins
function S.picture(slot) return if _saves.picture(slot) then "save:" .. slot else nil end
function S.delete(slot) return _saves.delete(slot) end
-- Der neueste, für „Fortsetzen“
function S.latest() return S.list()[1] end

-- Ältere Fassungen Schritt für Schritt anheben: scripts/migrate.luau gibt { [2] = function(store) … end } zurück
function S.load(slot)
    local head, data = _saves.read(slot)
    if head.version > rules.version then
        error("save '" .. slot .. "' comes from a newer version of the game", 2)
    end
    if head.version == rules.version then
        _saves.load(slot)
        return
    end
    local steps = require("migrate")
    for v = head.version + 1, rules.version do
        if not steps[v] then error("scripts/migrate.luau has no step [" .. v .. "] for save '" .. slot .. "'", 2) end
        data = steps[v](data) or data
    end
    _saves.load(slot, data)
end
S.slots, S.version = rules.slots, rules.version

local wiped = nil
local function wipe(names)
    for _, n in names do
        store[n] = nil
    end
end
-- Neues Spiel: vergisst Fakten, Aufgaben, Tasche, Wissen und Gespräche, was in Szenen und Zonen geschah, dazu, was das
-- Spiel selbst nennt, und lädt die Szene. Spielstände bleiben. save.fresh("village", { "door", "met" })
function S.fresh(scene, more)
    -- Nur, was die Bausteine selbst ablegen: Was das Spiel nach diesem Aufruf in store schreibt, soll bleiben
    wiped = { "quests", "bag", "codex", "skills", "_follow", "_talks", "_talk", "_played" }
    for _, n in {
        "_saved_at", "_minds", "_parts", "_wanted", "_others", "_level", "_recipes", "_shops", "_maps", "_status",
        "_hints", "_quick",
    } do
        table.insert(wiped, n)
    end
    wipe(wiped)
    wipe({ "facts", "quest" })
    wipe(more or {})
    _saves.forget()
    S.played, waiting = 0, {}
    world:load(scene or world.scene)
end

local function next_auto()
    local best, age
    for i = 1, rules.autos do
        local name, count = "auto" .. i, 0
        for _, h in S.list() do
            if h.slot == name then count = h.count end
        end
        if not age or count < age then
            best, age = name, count
        end
    end
    return best
end
on("_leaving", function()
    if wiped then return wipe(wiped) end
    store._played, store._saved_at = S.played, S.last
end)
on_tick(function(_, real)
    -- Bis die neue Szene da ist, legen Aufgaben und Tasche der alten ihren Stand noch einmal ab
    if wiped then return wipe(wiped) end
    if time.scale > 0 then S.played += real end
    S.notice = math.max(S.notice - real, 0)
    if S.every > 0 and S.played - S.last > S.every and not waiting.auto then S.auto() end
    local a = waiting.point or waiting.auto
    if a and S.holds == 0 and world.fade > 0.5 then
        waiting[if a.slot then "point" else "auto"] = nil
        S.notice = 2.4
        put(a.slot or next_auto(), { name = a.name, auto = true })
    end
end, 90)
-- Kleines Zeichen oben rechts, während gespeichert wird
on_draw(function()
    if S.notice > 0 then
        local a = math.min(S.notice / 0.4, (2.4 - S.notice) / 0.3, 1)
        ui:icon("save", ui.width - 92, 52, 30, { 0.9, 0.85, 0.75, a * (0.6 + 0.3 * math.sin(S.notice * 5)) }, 0.6)
    end
end, 60)

return S
