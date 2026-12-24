-- Aufgaben aus quests/*.toml. Bedingungen werden von selbst geprüft, der Stand steht in store.quests:
-- { [id] = { state = "active" | "done" | "failed", steps = { [schritt] = "active" | "done" }, time = sekunden } }
local logic = require("skald/logic")
local save = require("skald/save")
-- marks: Zeiger aus skald/hud, way: Wegpunkt aus skald/map. Hier, damit Karte und Kompass dieselben zeigen
local Q = { followed = store._follow, toasts = {}, marks = {}, way = nil }
local list = {} -- id → Beschreibung
for _, id in _story("quest") do
    list[id] = _story("quest", id)
end
Q.list = list
local state = store.quests or {}
-- Ein Spielstand kann Aufgaben kennen, die es nicht mehr gibt
if Q.followed and not list[Q.followed] then Q.followed = nil end

local function put() store.quests = state end
local function where(id, s) return "quests/" .. id .. ".toml" .. (if s then ", step '" .. s .. "'" else "") end
local function need(id)
    if not list[id] then
        error(`there is no quests/{id}.toml. Available: {table.concat(_story("quest"), ", ")}`, 3)
    end
    return list[id]
end
local function toast(kind, id, text) table.insert(Q.toasts, { kind = kind, id = id, text = text, t = 0 }) end

function Q.title(id) return tr("quest." .. id .. ".title", nil, need(id).title) end
function Q.text(id, s)
    local q = need(id)
    if not s then return tr("quest." .. id .. ".text", nil, q.text) end
    for _, d in q.step do
        if d.id == s then return tr("quest." .. id .. "." .. s, logic.lookup, d.text) end
    end
    error("quest '" .. id .. "' has no step '" .. s .. "'", 2)
end
-- "none", "active", "done", "failed"
function Q.state(id, s)
    need(id)
    local q = state[id]
    if not q then return "none" end
    if s then return q.steps[s] or "none" end
    return q.state
end
local function index(q, s)
    for i, d in q.step do
        if d.id == s then return i, d end
    end
    return nil
end
local function open(id, i)
    local q = list[id]
    -- Schritte, die zusammen beginnen
    repeat
        local d = q.step[i]
        if not state[id].steps[d.id] then
            state[id].steps[d.id] = "active"
            state[id].since = state[id].since or {}
            state[id].since[d.id] = save.played
            emit("quest_step", { id = id, step = d.id, text = Q.text(id, d.id), state = "active" })
        end
        i += 1
    until not q.step[i] or not q.step[i].together
end
function Q.begin(id)
    need(id)
    if state[id] then return false end
    state[id] = { state = "active", steps = {}, begun = save.played }
    open(id, 1)
    put()
    if not Q.followed or Q.state(Q.followed) ~= "active" then Q.follow(id) end
    toast("new", id, Q.title(id))
    emit("quest", { id = id, text = Q.title(id), state = "active" })
    return true
end
function Q.follow(id)
    Q.followed = id
    store._follow = id
end
local function close(id, how)
    state[id].state = how
    put()
    toast(how, id, Q.title(id))
    if how == "done" and list[id].reward then logic.run(list[id].reward, where(id)) end
    if Q.followed == id then
        Q.follow(nil)
        for other, q in state do
            if q.state == "active" and list[other] then Q.follow(other) end
        end
    end
    emit("quest", { id = id, text = Q.title(id), state = how })
end
function Q.fail(id) if Q.state(id) == "active" then close(id, "failed") end end
function Q.finish(id)
    if Q.state(id) == "none" then Q.begin(id) end
    if Q.state(id) == "active" then close(id, "done") end
end
-- Einen Schritt melden, der keine Bedingung hat
function Q.finish_step(id, s)
    if Q.state(id) ~= "active" or Q.state(id, s) == "done" then return false end
    local q = need(id)
    local i, d = index(q, s)
    if not i then error("quest '" .. id .. "' has no step '" .. s .. "'", 2) end
    state[id].steps[s] = "done"
    put()
    if d.run then logic.run(d.run, where(id, s)) end
    emit("quest_step", { id = id, step = s, text = Q.text(id, s), state = "done" })
    -- Was der Schritt auslöst, kann die Aufgabe schon beendet haben
    if Q.state(id) ~= "active" then return true end
    if d.optional then return true end
    -- Weiter, sobald alles Nötige dieser Gruppe erledigt ist
    local n = nil
    if d.next then
        n = d.next
        if n ~= "end" and not index(q, n) then n = logic.value(n, where(id, s)) end
        if n == "end" then
            close(id, "done")
            return true
        end
        local k = index(q, n)
        if not k then error(where(id, s) .. ": 'next' gives '" .. tostring(n) .. "', which is not a step", 0) end
        open(id, k)
        put()
        toast("step", id, Q.text(id, n))
        return true
    end
    local a, b = i, i
    while q.step[a].together and a > 1 do
        a -= 1
    end
    while q.step[b + 1] and q.step[b + 1].together do
        b += 1
    end
    for k = a, b do
        local o = q.step[k]
        if not o.optional and state[id].steps[o.id] ~= "done" then return true end
    end
    if q.step[b + 1] then
        open(id, b + 1)
        put()
        toast("step", id, Q.text(id, q.step[b + 1].id))
    else
        close(id, "done")
    end
    return true
end
-- Stand eines Schritts: 2, 3 bei „2 von 3“
function Q.count(id, s)
    local _, d = index(need(id), s)
    if not d or not d.count then return nil end
    local v = logic.value(d.count, where(id, s))
    return if d.of then math.min(v, d.of) else v, d.of
end
-- Offene Schritte einer Aufgabe: { id, text, count, of, optional, hint, mark }
function Q.steps(id)
    local out = {}
    local q = need(id)
    for _, d in q.step do
        if Q.state(id, d.id) == "active" then
            local n, of = Q.count(id, d.id)
            local late = save.played - ((state[id].since or {})[d.id] or 0)
            local hint = if d.hint ~= "" and late > (d.hint_after or 0)
                then tr("quest." .. id .. "." .. d.id .. ".hint", nil, d.hint)
                else nil
            table.insert(out, {
                id = d.id,
                text = Q.text(id, d.id),
                count = n,
                of = of,
                optional = d.optional,
                hint = hint,
                mark = d.mark,
            })
        end
    end
    return out
end
-- Tagebuch: aktive zuerst, die Hauptgeschichte oben
function Q.journal()
    local out = {}
    for id, q in state do
        if list[id] then
            local notes = {}
            if list[id].text ~= "" then table.insert(notes, Q.text(id)) end
            for _, d in list[id].step do
                if q.steps[d.id] == "done" and d.note ~= "" then
                    table.insert(notes, tr("quest." .. id .. "." .. d.id .. ".note", nil, d.note))
                end
            end
            if q.state == "done" and list[id].after ~= "" then
                table.insert(notes, tr("quest." .. id .. ".after", nil, list[id].after))
            end
            table.insert(out, {
                id = id,
                title = Q.title(id),
                state = q.state,
                main = list[id].main,
                order = list[id].order,
                notes = notes,
                steps = if q.state == "active" then Q.steps(id) else {},
            })
        end
    end
    local rank = { active = 0, done = 1, failed = 2 }
    table.sort(out, function(a, b)
        if a.state ~= b.state then return rank[a.state] < rank[b.state] end
        if a.main ~= b.main then return a.main end
        if a.order ~= b.order then return a.order < b.order end
        return a.id < b.id
    end)
    return out
end
-- Wohin die verfolgte Aufgabe zeigt: Liste von Orten
local function places(m, out)
    if type(m) == "string" then
        local e = world:find(m)
        if e and e.visible then table.insert(out, e.pos) end
    elseif type(m) == "table" then
        if type(m[1]) == "number" then
            table.insert(out, v3(m[1], m[2], m[3]))
        else
            for _, x in m do
                places(x, out)
            end
        end
    end
    return out
end
function Q.targets(id)
    id = id or Q.followed
    if not id or Q.state(id) ~= "active" then return {} end
    local out = {}
    for _, s in Q.steps(id) do
        for _, p in places(s.mark, {}) do
            table.insert(out, { pos = p, step = s.id, optional = s.optional })
        end
    end
    return out
end

logic.add("quest", Q.state)
logic.add("begin", Q.begin)
logic.add("step", function(id, s) return Q.state(id, s) end)
logic.add("done", function(id, s) return Q.state(id, s) == "done" end)
logic.add("fail_quest", Q.fail)

-- Bedingungen: reihum einige je Bild, bei einer geänderten Tatsache sofort alle
local ids, turn, all = _story("quest"), 0, true
table.sort(ids)
on("fact", function() all = true end)
on("item", function() all = true end)
local function look(id)
    local q, d = state[id], list[id]
    if not q then
        if d.start and logic.check(d.start, where(id)) then Q.begin(id) end
        return
    end
    if q.state ~= "active" then return end
    if d.fail and logic.check(d.fail, where(id)) then
        Q.fail(id)
        return
    end
    for _, s in d.step do
        if q.state ~= "active" then return end
        if q.steps[s.id] == "active" then
            local ready
            if s.done then
                ready = logic.check(s.done, where(id, s.id))
            elseif s.count and s.of then
                ready = logic.value(s.count, where(id, s.id)) >= s.of
            end
            if ready then Q.finish_step(id, s.id) end
        end
    end
end
on_tick(function()
    if #ids == 0 then return end
    if all then
        all = false
        for _, id in ids do
            look(id)
        end
    else
        turn = turn % #ids + 1
        look(ids[turn])
    end
end, 60)

return Q
