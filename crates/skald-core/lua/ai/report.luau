-- Auskunft über Köpfe: Was tut er, und warum gerade das?
local mind = require("skald/ai/mind")
local squad = require("skald/ai/squad")
local hunt = require("skald/ai/squad/hunt")
local spots = require("skald/ai/spots")
local memory = require("skald/ai/memory")
local R = {}

local function named(e) return if e.name ~= "" then e.name else e.model end
local function find(name)
    local e = if type(name) == "string" then world:find(name) else name
    local me = e and mind.by[e.id]
    return if me and e.alive then me else nil
end
local function rated(me)
    local options = {}
    for _, s in me.scores do
        -- Was beim letzten Nachdenken niemand fragte, gehört zu etwas, das er gerade nicht tut
        if s.turn == me.turn then
            table.insert(options, { name = s.name, depth = s.depth, score = s.score, why = s.why, at = s.at })
        end
    end
    table.sort(options, function(a, b)
        if a.depth ~= b.depth then return a.depth < b.depth end
        if a.score ~= b.score then return a.score > b.score end
        return a.name < b.name
    end)
    return options
end

-- An welchem Ort, oder wohin unterwegs, und was heute dran ist
local function day(me)
    if not me.plan and not me.claim then return nil end
    local t, c = me.trip, me.claim
    local kind, own
    if me.plan then
        kind, own = spots.now(me.plan, me)
    end
    return {
        due = kind, place = own, spot = c and (if c.s.name and c.s.name ~= "" then c.s.name else c.s.kind),
        there = c and (if t then t.there else me.at_spot == c.s), far = t ~= nil or nil, hidden = me.hidden,
        hour = spots.hour, date = spots.date,
    }
end
-- Was er sich gemerkt hat, das Wichtigste zuerst
local function memories(me)
    if not me.memory or #me.memory == 0 then return nil end
    local out = {}
    for _, m in me.memory do
        table.insert(out, {
            who = m.who, name = m.name, what = m.what, worth = memory.value(m), from = m.from, paid = m.paid,
            whom = m.whom, days = spots.days() - m.day,
        })
    end
    table.sort(out, function(a, b) return math.abs(a.worth) > math.abs(b.worth) end)
    return out
end

-- Für `skald ai`: warum tut er das?
function R.who(name)
    local me = find(name)
    if not me then return nil end
    local e, history = me.e, {}
    for _, h in me.log do
        table.insert(history, { ago = time.now - h.t, kind = h.kind, name = h.name, why = h.why, score = h.score })
    end
    local top, f = me.path[1], me.foe
    -- Die innerste Regel, die gerade gilt und in einer Textdatei steht
    local at
    for _, p in me.path do
        at = p.o.at or at
    end
    return {
        name = e.name,
        kind = me.kind or "",
        level = me.level,
        level_for = me:mood(),
        doing = me:doing(),
        why = top and top.why or "",
        at = at,
        file = me.file,
        going = e.going or "",
        hp = me.f and me.f.hp,
        squad = me.squad and me.squad.name,
        token = me.token,
        role = me.role,
        task = me.task,
        boss = me.boss and me.boss.report(me),
        order = me.company and me.data.order,
        stance = me.company and me.data.stance,
        down = me.data.down,
        day = day(me),
        memory = memories(me),
        foe = f and f.who.alive and { name = f.who.name, aware = f.aware, seen = f.seen, since = f.since, how = f.how },
        options = rated(me),
        history = history,
    }
end

-- Alle mit einer Zeile, für `skald ai list`
function R.all()
    local out = {}
    for _, me in mind.list do
        local w = R.who(me.e)
        if not w then continue end
        table.insert(out, {
            name = w.name,
            kind = w.kind,
            level = w.level,
            doing = w.doing,
            why = w.why,
            at = w.at,
            going = w.going,
            foe = w.foe and w.foe.name,
            token = w.token,
            role = w.role,
            far = me.trip ~= nil or nil,
        })
    end
    return out
end

-- In Sätzen --------------------------------------------------------------------
local function areas(h)
    local done, all = hunt.count(h)
    return `{done} of {all} areas are clear`
end
local function team_says(me, say)
    local s = me.squad
    if not s then return end
    if s.state == "calm" then return say(`Its squad '{s.name}' has nothing to do together.`) end
    local role, task = me.role or "none", me.task or "no reason given"
    say(`The squad '{s.name}' is in the state '{s.state}'. Its own task: {role}, {task}.`)
    local rest = {}
    for _, o in s:others(me) do
        table.insert(rest, `{named(o.e)} {o.role or o.level}`)
    end
    if #rest > 0 then say(`The others: {table.concat(rest, ", ")}.`) end
    if s.wait and time.now < s.wait then
        say(string.format("Nobody strikes until the flank is in place, for %.1f s at most.", s.wait - time.now))
    end
    if s.broken and time.now < s.broken then
        say(string.format("Too many fell. They fall back for another %.0f s.", s.broken - time.now))
    end
end

local function day_says(me, say)
    local d = day(me)
    if not d then return end
    if d.due then
        local hour = math.floor(d.hour)
        local clock = string.format("%02d:%02d on day %d", hour, math.floor((d.hour - hour) * 60), d.date)
        local at = if d.place then `, at '{d.place}'` else ""
        say(`At {clock} its plan says '{d.due}'{at}.`)
    end
    if d.spot then say(`It {if d.there then "uses" else "is on its way to"} the spot '{d.spot}'.`) end
    if d.far then
        say("It is so far from every camera that only where it would be is worked out.")
    elseif d.hidden then
        say("It is inside and cannot be seen.")
    end
end
local function memory_says(me, say)
    for k, m in memories(me) or {} do
        if k > 3 then break end
        local how = if m.from then `heard it from {m.from}` else "saw it"
        local whom = if m.whom then ` to {m.whom}` else ""
        say(string.format("It remembers %s: %s%s (%+.2f, %s).", m.name, m.what, whom, m.worth, how))
    end
end

-- Dasselbe wie `who`, aber als Antwort in ein paar Sätzen, für `skald ai why`
function R.why(name)
    local me = find(name)
    if not me then return nil end
    local out, e = {}, me.e
    local function say(t) table.insert(out, t) end
    if me:dead() then
        say("It is dead.")
        return out
    end
    say(string.format("%s has been %s for %.0f s.", named(e), me.level, me:mood()))
    local f = me.foe
    if f and f.who.alive then
        local where = string.format("%.0f m away", dist(f.pos, e.pos))
        local seen = `sees it, {where}`
        if not f.seen then seen = string.format("last knew it %s, %.1f s ago", where, f.since) end
        say(`Its enemy is {named(f.who)}: {seen}, by {f.how}.`)
    end
    local last = me.path[#me.path]
    if last then
        local why = if last.why == "" then "no reason given" else last.why
        say(string.format("It does '%s' for %.1f s: %s.", me:doing(), time.now - last.t, why))
    else
        say("It does nothing: no option wants to run.")
    end
    team_says(me, say)
    day_says(me, say)
    memory_says(me, say)
    if me.token then say(`It has the turn to strike, '{me.token}'.`) end
    if me.hunting then
        local p = me.area and me.area.pos
        local at = if p then string.format(" It looks at the one near %.0f %.0f %.0f.", p.x, p.y, p.z) else ""
        say(`It searches: {areas(me.hunting)}.{at}`)
    end
    -- Was auf derselben Ebene auch möglich gewesen wäre
    local depth, n = math.max(#me.path, 1), 0
    for _, o in rated(me) do
        if n < 3 and o.depth == depth and o.why ~= "" and not (last and last.o.name == o.name) then
            n += 1
            say(string.format("Not '%s' (%.2f): %s.", o.name, o.score, o.why))
        end
    end
    if me.slow > 1.5 then
        say(string.format("It is far from every camera and thinks %.1f times less often.", me.slow))
    end
    return out
end

-- Alle Trupps, für `skald ai squads`
function R.squads()
    local out = {}
    for _, name in squad.order do
        local s = squad.all[name]
        if #s.list == 0 then continue end
        local members, clear = {}, {}
        for _, m in s.list do
            table.insert(members, {
                name = m.e.alive and m.e.name or "", role = m.role, task = m.task, level = m.level, doing = m:doing(),
                dead = m.gone,
            })
        end
        for _, h in s.hunt do
            table.insert(clear, areas(h))
        end
        table.insert(out, {
            name = name, state = s.state, members = members, waits = s.wait ~= nil and time.now < s.wait,
            search = if #clear > 0 then clear else nil,
        })
    end
    return out
end

-- Wen die Leute wie finden, für `skald ai opinions`. name: die Figur, um die es geht
function R.opinions(name)
    local e = world:find(name)
    if not e then return nil end
    local out, teams = {}, {}
    for _, me in mind.list do
        if me.e == e or not me.e.alive or not memory.has(me) then continue end
        teams[me.team] = memory.standing(e, me.team)
        table.insert(out, { name = named(me.e), team = me.team, opinion = memory.opinion(me, e), knows = {} })
        for _, m in me.memory or {} do
            if m.who == memory.key_of(e) then table.insert(out[#out].knows, m.what) end
        end
    end
    table.sort(out, function(a, b) return a.opinion < b.opinion end)
    return { standing = teams, people = out }
end

-- Wie viel gedacht wird, für `skald ai load`: in der letzten ganzen Sekunde
function R.load()
    local l, far, away = mind.load, 0, 0
    -- Seither dachte niemand mehr
    if time.now - l.at > 2.5 then l = { thinks = 0, seeks = 0, waits = 0 } end
    for _, me in mind.list do
        if me.slow > 1 then far += 1 end
        if me.trip then away += 1 end
    end
    return {
        minds = #mind.list, slowed_down = far, only_computed = away,
        decisions = l.thinks, searches = l.seeks, searches_delayed = l.waits,
    }
end

return R
