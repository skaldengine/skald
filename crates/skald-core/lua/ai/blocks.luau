-- Bausteine für `minds/<name>.toml`: was unter [[do]] stehen darf, mit welchen Angaben, und die Bedingungen, die jeder
-- Baustein versteht. Gebaut wird daraus eine Möglichkeit aus `parts`.
local P = require("skald/parts")
local parts = require("skald/ai/parts")
local spots = require("skald/ai/spots")
local trade = require("skald/ai/trade")
local B = {}

local need, may = P.need, P.may
local LEVELS = { "calm", "suspicious", "searching", "combat" }

-- Für jeden: wann er gilt, wie gern er drankommt
local EVERY = {
    what = need("string"), name = may("string"), fight = may("boolean"), want = may("number"), when = may("list"),
    hurt = may("number"), near = may("number"), beyond = may("number"), hours = may("list"), needs = may("list"),
    cooldown = may("number"), lock = may("number"),
}

-- Eine Animation oder ein Ereignis für das Skript
local function play(o)
    return {
        name = "play " .. (o.clip or o.sends or ""),
        want = function() return 0.5, "plays" end,
        run = function(me)
            local secs = o.secs
            if o.sends then emit(o.sends, { me = me, who = me.e, foe = me.foe and me.foe.who }) end
            if o.clip then
                me.e:halt()
                local whole = me.e:play(o.clip, { fade = 0.25, speed = o.speed or 1, hold = secs ~= nil })
                secs = secs or whole
            end
            wait(secs or 0.5)
        end,
        exit = function(me)
            if o.clip and not me.gone then me.e:stop(0.25) end
        end,
    }
end
-- Einen Ort der Szene benutzen
local function use(o)
    return {
        name = "use " .. o.spot,
        want = function(me)
            if not spots.find(me, o.spot, o.far) then return 0, "there is no free " .. o.spot end
            return 0.4, "uses " .. o.spot
        end,
        run = function(me)
            local s = spots.find(me, o.spot, o.far)
            if not s or not spots.use(me, s, { speed = o.speed, stay = o.stay }) then wait(2) end
        end,
        exit = function(me) spots.leave(me) end,
    }
end

local BOW = { bow = need("table"), arrow = may("string"), speed = may("number"), stay = may("boolean") }
local COVER = table.clone(BOW)
COVER.duck = may("string")

-- keys: Angaben. fight: gehört in den Kampf. places, place: Angaben, die Orte sind. pairs: zwei Zahlen
B.all = {
    patrol = {
        keys = { route = need("list"), speed = may("number"), wait = may("number") },
        places = "route",
        make = function(o) return parts.patrol(o.route, o) end,
    },
    post = {
        keys = { at = may("any"), yaw = may("number") },
        place = "at",
        make = function(o) return parts.post(o.at, o.yaw) end,
    },
    roam = {
        keys = { home = may("any"), radius = may("number"), speed = may("number"), rest = may("number") },
        place = "home",
        make = parts.roam,
    },
    follow = {
        keys = {
            who = may("string"), right = may("number"), back = may("number"), speed = may("number"),
            run = may("number"), far = may("number"),
        },
        make = parts.follow,
    },
    routine = { keys = { plan = need("list") }, make = function(o) return parts.routine(o.plan) end },
    tend = {
        keys = {
            stall = may("string"), open = may("list"), greet = may("number"), lines = may("table"), yaw = may("number"),
        },
        pairs = { "open" },
        make = parts.tend,
    },
    investigate = { keys = { speed = may("number"), stay = may("boolean") }, make = parts.investigate },
    search = { keys = { speed = may("number"), walk = may("number") }, make = parts.search },
    flee = {
        keys = {
            safe = may("string"), shy = may("boolean"), speed = may("number"), scream = may("number"),
            call = may("number"),
        },
        make = parts.flee,
    },
    fetch_help = {
        keys = {
            at = may("string"), loud = may("number"), alone = may("number"), far = may("number"),
            speed = may("number"), secs = may("number"),
        },
        make = parts.fetch_help,
    },
    fall_back = { keys = { speed = may("number") }, make = parts.fall_back },
    stalk = { keys = { speed = may("number") }, make = parts.stalk },
    run_away = {
        keys = { brave = may("number"), together = may("boolean"), speed = may("number") },
        make = parts.run_away,
    },
    chat = { keys = { chance = may("number") }, make = parts.chat },
    take_shelter = { keys = { shelter = may("string"), speed = may("number") }, make = parts.take_shelter },
    keep_away = { keys = { far = may("number"), speed = may("number") }, make = parts.keep_away },
    play = {
        keys = { clip = may("string"), sends = may("string"), secs = may("number"), speed = may("number") },
        make = play,
    },
    use = {
        keys = { spot = need("string"), far = may("number"), speed = may("number"), stay = may("list") },
        pairs = { "stay" },
        make = use,
    },
    strike = {
        keys = { attacks = need("list"), combo = may("number"), rest = may("list") },
        pairs = { "rest" },
        fight = true,
        make = function(o) return parts.strike(o.attacks, o) end,
    },
    close_in = {
        keys = { reach = need("number"), speed = may("number"), walk = may("number"), walk_below = may("number") },
        fight = true,
        make = parts.close_in,
    },
    circle = {
        keys = { range = may("list"), flank = may("number"), speed = may("number") },
        pairs = { "range" },
        fight = true,
        make = parts.circle,
    },
    surround = {
        keys = { range = may("list"), speed = may("number"), walk = may("number") },
        pairs = { "range" },
        fight = true,
        make = parts.surround,
    },
    flank = {
        keys = { range = may("list"), reach = may("number"), speed = may("number") },
        pairs = { "range" },
        fight = true,
        make = parts.flank,
    },
    retreat = { keys = { below = may("number"), speed = may("number") }, fight = true, make = parts.retreat },
    shoot = { keys = BOW, fight = true, make = function(o) return parts.shoot(o.bow, o) end },
    take_position = { keys = BOW, fight = true, make = function(o) return parts.take_position(o.bow, o) end },
    use_cover = { keys = COVER, fight = true, make = function(o) return parts.use_cover(o.bow, o) end },
    keep_watch = { keys = {}, fight = true, make = parts.keep_watch },
}

function B.names()
    local l = {}
    for n in B.all do
        table.insert(l, n)
    end
    table.sort(l)
    return table.concat(l, ", ")
end

local function pair(v, where)
    if #v ~= 2 or type(v[1]) ~= "number" or type(v[2]) ~= "number" then
        error(`{where} has to be two numbers, from and to`, 0)
    end
end
B.pair = pair

-- Schläge, wie sie auch oben in der Datei stehen
function B.attacks(list, where)
    for k, a in list do
        local at = `{where}[{k}]`
        if type(a) ~= "table" or type(a.clip) ~= "string" or type(a.damage) ~= "number" then
            error(`{at} needs clip = "…", damage = … and reach = [from, to]`, 0)
        end
        if type(a.reach) ~= "table" then error(`{at} needs reach = [from, to], in metres`, 0) end
        pair(a.reach, at .. ".reach")
    end
end
function B.bow(b, where)
    if type(b.damage) ~= "number" then error(`{where} needs damage`, 0) end
    for _, k in { "range", "every" } do
        if b[k] then pair(b[k], `{where}.{k}`) end
    end
end
-- Tageslauf: [[6, "work"], [19, "sit"], [22, "sleep", "bed_3"]]
function B.plan(list, where)
    for _, p in list do
        local fits = type(p) == "table" and type(p[1]) == "number" and type(p[2]) == "string"
        if not fits or p[3] ~= nil and type(p[3]) ~= "string" then
            local how = '[[6, "work"], [19, "sit"]], with a name for a place of its own: [22, "sleep", "bed_3"]'
            error(`{where} has to be a list of hours and kinds of spots: {how}`, 0)
        end
    end
    if #list == 0 then error(`{where} is empty`, 0) end
end

-- Prüfen, ohne etwas zu bauen. Rückgabe: der Baustein und seine Angaben
function B.read(raw, where)
    if type(raw) ~= "table" or type(raw.what) ~= "string" then
        error(`{where} needs what = "…", one of {B.names()}`, 0)
    end
    local b = B.all[raw.what]
    if not b then error(`{where}: there is no block '{raw.what}'. There are: {B.names()}`, 0) end
    where = `{where} ({raw.what})`
    local keys = table.clone(EVERY)
    for k, v in b.keys do
        keys[k] = v
    end
    local o = P.options({ keys = keys }, raw, where)
    for _, k in b.pairs or {} do
        if o[k] then pair(o[k], `{where}.{k}`) end
    end
    if o.hours then pair(o.hours, where .. ".hours") end
    if o.attacks then B.attacks(o.attacks, where .. ".attacks") end
    if o.bow then B.bow(o.bow, where .. ".bow") end
    if o.plan then B.plan(o.plan, where .. ".plan") end
    for _, l in o.when or {} do
        if not table.find(LEVELS, l) then
            error(`{where}.when: there is no mood '{l}'. There are: {table.concat(LEVELS, ", ")}`, 0)
        end
    end
    if o.what == "play" and not o.clip and not o.sends then error(`{where} needs clip or sends`, 0) end
    return b, o
end

-- Gilt er gerade? Rückgabe: warum nicht
local function why_not(me, o)
    if o.when and not table.find(o.when, me.level) then return "not while " .. me.level end
    if o.hurt then
        local f, h = me.f, me.life
        local k = if f then f.hp / f.max_hp elseif h then h.hp / h.max else 1
        if k > o.hurt then return "not hurt enough" end
    end
    if o.near or o.beyond then
        if not me.foe then return "sees nobody" end
        local d = dist(me.foe.pos, me.e.pos)
        if o.near and d > o.near then return string.format("%.0f m is too far", d) end
        if o.beyond and d < o.beyond then return string.format("%.0f m is too close", d) end
    end
    if o.hours and not trade.open_now(o.hours) then return "not at this hour" end
    for _, n in o.needs or {} do
        if not P.on(n, me.e) then return n .. " is off" end
    end
    return nil
end

-- Möglichkeit bauen. place(v): macht aus einer Angabe einen Ort. Rückgabe: die Möglichkeit, und ob sie zum Kampf gehört
function B.make(raw, where, place)
    local b, o = B.read(raw, where)
    if b.place and o[b.place] then o[b.place] = place(o[b.place], `{where}.{b.place}`) end
    if b.places then
        local list = {}
        for k, v in o[b.places] do
            list[k] = place(v, `{where}.{b.places}[{k}]`)
        end
        o[b.places] = list
    end
    local opt = b.make(o)
    local want = opt.want
    opt.want = function(me)
        local no = why_not(me, o)
        if no then return 0, no end
        local s, why = want(me)
        return if s and s > 0 and o.want then o.want else s, why
    end
    opt.name = o.name or opt.name
    opt.cooldown = o.cooldown or opt.cooldown
    opt.lock = o.lock or opt.lock
    local fight = o.fight
    if fight == nil then fight = b.fight or false end
    return opt, fight
end

return B
