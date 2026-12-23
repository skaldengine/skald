-- Was ein Boss sagen darf: [[pattern]] = Folgen aus Schlägen und Pausen, [[phase]] = Abschnitte des Kampfs, [[react]] =
-- Antworten auf das, was der Gegner tut, [tell] = Ansagen. Prüft es und macht daraus, was `skald/ai/boss` braucht.
-- Die Vorgaben stehen auch in docs/en/bosses.md.
local P = require("skald/parts")
local blocks = require("skald/ai/blocks")
local C = {}

local need, may = P.need, P.may
local PATTERN = {
    name = need("string"), moves = need("list"), near = may("number"), beyond = 0, want = 1, cooldown = 0,
    pause = may("list"), chase = 0.8,
}
local PHASE = {
    name = may("string"), below = may("number"), patterns = may("list"), clip = may("string"), base = may("string"),
    sends = may("string"), guarded = true, pace = 1, speed = 1, power = 1,
}
local REACT = {
    to = need("string"), with = need("string"), after = may("list"), chance = 1, cooldown = 6, near = may("number"),
    beyond = may("number"), secs = may("number"), count = may("number"),
}
local TELL = { least = 0.45, sound = may("string"), effect = may("string"), color = may("list") }

local function each(list, keys, what, where, from)
    local out = {}
    for k, raw in list or {} do
        local at = `{from and from[raw] or where}: {what}[{k}]`
        if type(raw) ~= "table" then error(`{at} has to be a table`, 0) end
        if raw.name then at = `{at} ({raw.name})` end
        local o = P.options({ keys = keys }, raw, at)
        for _, p in { "pause", "after" } do
            if o[p] then blocks.pair(o[p], `{at}.{p}`) end
        end
        -- Für Meldungen, und für `skald ai who`
        o.where, o.at = at, from and from[raw]
        out[k] = o
    end
    return out
end

-- Jeder Eintrag für sich. `from`: wo er in einer Datei steht
function C.items(o, where, from)
    for k, a in o.attacks or {} do
        for _, n in { "tell", "warn" } do
            if a[n] ~= nil and type(a[n]) ~= "number" then error(`{where}.attacks[{k}].{n} has to be a number`, 0) end
        end
    end
    return {
        patterns = each(o.pattern, PATTERN, "pattern", where, from),
        phases = each(o.phase, PHASE, "phase", where, from),
        reacts = each(o.react, REACT, "react", where, from),
        tell = P.options({ keys = TELL }, o.tell or {}, where .. ".tell"),
    }
end

local function names(list)
    local out = {}
    for _, x in list do
        table.insert(out, x.name or x.clip)
    end
    return table.concat(out, ", ")
end
local function named(list, name)
    for _, x in list do
        if (x.name or x.clip) == name then return x end
    end
    return nil
end

-- Namen zu Schlägen machen, Zahlen bleiben Pausen
local function moves(p, attacks)
    local first
    for k, m in p.moves do
        if type(m) == "number" then continue end
        local a = named(attacks, m)
        if not a then
            error(`{p.where}.moves[{k}]: there is no attack '{tostring(m)}'. There are: {names(attacks)}`, 0)
        end
        first = first or a
        p.moves[k] = a
    end
    if not first then error(`{p.where}.moves needs at least one attack: {names(attacks)}`, 0) end
    p.near = p.near or first.reach[2]
    if p.near <= p.beyond then error(`{p.where}: near has to be more than beyond`, 0) end
end

local function phases(b, where)
    if #b.phases == 0 then b.phases[1] = P.options({ keys = PHASE }, {}, where) end
    local before = 1
    for k, p in b.phases do
        p.name = p.name or tostring(k)
        if k == 1 then
            if p.below then error(`{p.where}: the fight begins with the first phase, it has no 'below'`, 0) end
        else
            if not p.below then error(`{p.where} needs 'below', the share of health at which it begins`, 0) end
            if p.below >= before or p.below <= 0 then
                error(`{p.where}.below has to be less than {before} and more than 0`, 0)
            end
            before = p.below
        end
        local list, usual = {}, false
        for _, n in p.patterns or {} do
            local x = named(b.patterns, n)
            if not x then error(`{p.where}.patterns: there is no '{n}'. There are: {names(b.patterns)}`, 0) end
            table.insert(list, x)
        end
        p.patterns = if p.patterns then list else b.patterns
        for _, x in p.patterns do
            usual = usual or x.want > 0
        end
        if not usual then error(`{p.where or where}: a phase needs a pattern with want above 0`, 0) end
    end
end

-- Alles zusammen: Passen die Namen zueinander? Rückgabe: { attacks, patterns, phases, reacts, tell }
function C.build(o, where, from)
    local b = C.items(o, where, from)
    b.attacks = o.attacks or {}
    for k, a in b.attacks do
        local n = a.name or a.clip
        if named(b.attacks, n) ~= a then
            error(`{where}.attacks[{k}]: two attacks are called '{n}'. Give each a name of its own`, 0)
        end
    end
    -- Ohne [[pattern]] ist jeder Schlag eine Folge für sich
    if #b.patterns == 0 then
        for k, a in b.attacks do
            local at = `{where}.attacks[{k}]`
            local n = a.name or a.clip
            local raw = { name = n, moves = { n }, beyond = math.max(0, a.reach[1] - 0.3) }
            b.patterns[k] = P.options({ keys = PATTERN }, raw, at)
            b.patterns[k].where, b.patterns[k].at = at, from and from[a]
        end
    end
    for _, p in b.patterns do
        if named(b.patterns, p.name) ~= p then error(`{p.where}: there are two patterns of this name`, 0) end
        p.moves = table.clone(p.moves)
        moves(p, b.attacks)
        p.pause = p.pause or o.rest or { 0.8, 1.8 }
    end
    phases(b, where)
    for _, r in b.reacts do
        local p = named(b.patterns, r.with)
        if not p then error(`{r.where}.with: there is no pattern '{r.with}'. There are: {names(b.patterns)}`, 0) end
        r.with, r.after = p, r.after or { 0.2, 0.5 }
    end
    return b
end

return C
