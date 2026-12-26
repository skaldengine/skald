local S = { played = store._played or 0, holds = 0, every = 0, notice = 0 }
S.last = store._saved_at or S.played
local rules = _saves.rules()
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
function S.write(slot, o) put(slot, o or {}) end

function S.auto(name) waiting.auto = { name = name } end
function S.checkpoint(name) waiting.point = { name = name, slot = "checkpoint" } end
function S.retry()
    if S.exists("checkpoint") then S.load("checkpoint") else world:load(world.scene) end
end
function S.hold(on) S.holds = math.max(S.holds + (if on then 1 else -1), 0) end

function S.list() return _saves.list() end
function S.exists(slot)
    for _, h in S.list() do
        if h.slot == slot then return true end
    end
    return false
end
function S.damaged() return _saves.damaged() end
function S.failed() return _saves.failed() end
function S.picture(slot) return if _saves.picture(slot) then "save:" .. slot else nil end
function S.delete(slot) return _saves.delete(slot) end
function S.latest() return S.list()[1] end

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
function S.fresh(scene, more)
    wiped = { "quests", "bag", "codex", "skills", "_follow", "_talks", "_talk", "_played" }
    for _, n in {
        "_saved_at", "_minds", "_parts", "_components", "_wanted", "_others", "_level", "_recipes", "_shops", "_maps",
        "_status", "_hints", "_quick",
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
on_draw(function()
    if S.notice > 0 then
        local a = math.min(S.notice / 0.4, (2.4 - S.notice) / 0.3, 1)
        ui:icon("save", ui.width - 92, 52, 30, { 0.9, 0.85, 0.75, a * (0.6 + 0.3 * math.sin(S.notice * 5)) }, 0.6)
    end
end, 60)

return S
