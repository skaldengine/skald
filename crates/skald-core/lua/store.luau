-- `store`: der Spielstand. Was man daraus liest, ist lebendig: `store.run.number += 1` und
-- `table.insert(store.run.cards, "cut")` wirken wie bei jeder anderen Tabelle, auch wenn ein Skript `store.run` behält.
-- Der Stand selbst liegt in der Welt, denn Spielstände, Netz und Zurückspulen brauchen ihn ohne Skript. Hier liegt zu
-- jeder gelesenen Tabelle eine Abschrift: Am Ende eines Bildes zeigt ein Vergleich, was neu ist, und nur das geht in
-- die Welt. Zuweisen kopiert, wie seit jeher: `store.run = t` macht `t` nicht zum Teil des Spielstands.
local get, put = _store.get, _store.put
local live, copies, sizes = {}, {}, {} -- Name → Tabelle, Abschrift, Zahl der Einträge
local order, listed = {}, {} -- alle Namen mit einer lebenden Tabelle, der Reihe nach
local touched, told = {}, {}
local at, credit = 1, 0
-- So viele Einträge vergleicht ein Bild auf Verdacht. Was in diesem Bild gelesen wurde, kommt immer dran
local BUDGET = 512
local PLAIN = { number = true, string = true, boolean = true }

-- Was die Engine selbst führt, bleibt eine Kopie: Ihre Bausteine weisen es zu, die Tatsachen schreibt die Welt, und
-- die Runden der Geister sind groß
local function own(k) return k == "facts" or string.byte(k) == 95 or string.sub(k, 1, 6) == "ghost/" end

local KEYS = "has keys that are neither 1, 2, 3 … without a gap nor all names"
local DEEPEST = 100
local count, busy, wrong = 0, {}, nil
-- nil, wenn ein Spielstand etwas darin nicht genauso behielte. `wrong` sagt, was
local function copy(t, depth)
    if busy[t] or getmetatable(t) then
        wrong = { at = "", what = if busy[t] then "contains itself" else "has a metatable" }
        return nil
    end
    if depth > DEEPEST then
        wrong = { at = "", what = `is nested more than {DEEPEST} tables deep`, deep = true }
        return nil
    end
    busy[t] = true
    local n, m, out = #t, 0, {}
    for k, v in t do
        local fits = if n > 0 then type(k) == "number" and k >= 1 and k <= n and k % 1 == 0 else type(k) == "string"
        local kind = type(v)
        if not fits then
            wrong = { at = "", what = KEYS }
        elseif kind == "table" then
            v = copy(v, depth + 1)
            if wrong and not wrong.deep then wrong.at = `.{k}{wrong.at}` end
        elseif not PLAIN[kind] then
            wrong = { at = `.{k}`, what = `is a {kind}` }
        end
        if wrong then break end
        out[k] = v
        m += 1
    end
    busy[t] = nil
    if n > 0 and m < n and not wrong then wrong = { at = "", what = KEYS } end
    count += m
    return if wrong then nil else out
end
local function take(t)
    count, wrong = 0, nil
    return copy(t, 1)
end
local function same(t, c)
    local n = 0
    for k, v in t do
        local w = c[k]
        if type(v) == "table" then
            if type(w) ~= "table" or not same(v, w) then return false end
        elseif v ~= w and (v == v or w == w) then
            -- Was keine Zahl ist, gleicht nicht einmal sich selbst
            return false
        end
        n += 1
    end
    for _ in c do
        n -= 1
    end
    return n == 0
end

local function drop(k) live[k], copies[k] = nil, nil end
local function hold(k, t, c)
    live[k], copies[k], sizes[k], touched[k] = t, c, count, true
    if not listed[k] then
        listed[k] = true
        table.insert(order, k)
    end
end
-- Hat sich diese Tabelle geändert? Dann in die Welt damit
local function settle(k)
    local t = live[k]
    if not t or same(t, copies[k]) then return end
    local c = take(t)
    if c then
        copies[k], sizes[k] = c, count
        put(k, t, true)
        return
    end
    -- Sie soll so sein, wie sie nach dem Laden wäre: Das nächste Lesen baut sie neu. Was gar nicht geht, bleibt weg
    local no = wrong
    drop(k)
    local kept = not no.deep and pcall(put, k, t)
    if told[k] then return end
    told[k] = true
    local s = `store.{k}{no.at} {no.what}. A saved game holds numbers, texts, true, false and tables of them.`
    print(s .. if kept then ` It comes back changed: read store.{k} again.` else ` This change of store.{k} is lost.`)
end

store = setmetatable({}, {
    __index = function(_, k)
        if type(k) ~= "string" then k = tostring(k) end
        local t = live[k]
        if t then
            touched[k] = true
            return t
        end
        t = get(k)
        if type(t) ~= "table" or own(k) then return t end
        local c = take(t)
        if c then hold(k, t, c) end
        return t
    end,
    __newindex = function(_, k, v)
        if type(k) ~= "string" then k = tostring(k) end
        if v ~= nil and live[k] == v then
            -- Gelesen, geändert und zurückgelegt: Sie bleibt dieselbe
            if same(v, copies[k]) then return end
            local c = take(v)
            if c then
                copies[k], sizes[k] = c, count
                put(k, v, true)
                return
            end
        end
        drop(k)
        put(k, v)
    end,
    __metatable = false,
})

-- Nach jedem Bild: alles, was gelesen wurde, und reihum ein Teil dessen, was ein Skript noch festhalten könnte. Bei
-- gewöhnlichen Spielständen ist das jedes Mal alles
function _store.turn()
    for k in touched do
        settle(k)
    end
    table.clear(touched)
    credit += BUDGET
    for _ = 1, #order do
        if at > #order then at = 1 end
        local k = order[at]
        if not live[k] then
            table.remove(order, at)
            listed[k] = nil
            continue
        end
        if sizes[k] > credit then return end
        credit -= sizes[k]
        settle(k)
        at += 1
    end
    credit = 0
end
-- Vor allem, was den Stand als Ganzes braucht: speichern, Szenenwechsel
function _store.settle()
    for k in live do
        settle(k)
    end
end
