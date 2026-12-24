-- Gerüst der fertigen Figuren: Sinne, Leben und Trupp aus den Angaben, Dienst und Kampf als Möglichkeiten.
local mind = require("skald/ai/mind")
local squad = require("skald/ai/squad")
local parts = require("skald/ai/parts")
local combat = require("skald/combat")
local M = {}

-- `more` kommt dazu, gleiche Namen ersetzen, und was in `drop` steht, fällt weg
function M.change(options, more, drop)
    for _, x in more or {} do
        local at
        for k, y in options do
            if y.name == x.name then at = k end
        end
        if at then options[at] = x else table.insert(options, x) end
    end
    -- "close in" darf wie der Baustein auch "close_in" heißen
    local gone = {}
    for _, n in drop or {} do
        gone[(n:gsub("_", " "))] = true
    end
    for k = #options, 1, -1 do
        if gone[options[k].name] then table.remove(options, k) end
    end
end

-- o: { team, friends = {…}, squad, tactics, hp, poise, senses, search, lose, every, data, home, options, fight, drop,
-- help, clips }
function M.base(e, o, kind, senses, options)
    if o.help then table.insert(options, parts.fetch_help({ at = o.help })) end
    if o.reports then table.insert(options, parts.report()) end
    M.change(options, o.options, o.drop)
    -- Wer sonst nicht kämpft, tut es, wenn er etwas dafür bekommt
    local fights = false
    for _, x in options do
        fights = fights or x.name == "fight"
    end
    if o.fight and #o.fight > 0 and not fights then table.insert(options, M.fight({}, o)) end
    local s = table.clone(senses)
    for k, v in o.senses or {} do
        s[k] = v
    end
    local me = mind.new(e, {
        team = o.team,
        senses = s,
        options = options,
        search = o.search,
        data = o.data,
        home = o.home or o.post,
        lose = o.lose,
        every = o.every,
        law = o.law,
        reports = o.reports,
        ties = o.ties,
        remembers = o.remembers,
        far = if o.far and o.far > 0 then o.far else nil,
    })
    for _, t in o.friends or {} do
        nav:friends(me.team, t)
    end
    me.kind, me.route, me.clips, me.lines = kind, o.route, o.clips, o.lines
    me.keys = if o.keys and #o.keys > 0 then o.keys else nil
    if o.hp then
        -- Wer schon einer war, fängt neu an
        local old = combat.of(e)
        if old then table.remove(combat.list, table.find(combat.list, old)) end
        me.f = combat.fighter(e, { hp = o.hp, poise = o.poise, poise_regen = o.poise_regen, team = o.team })
    end
    if o.squad then squad.get(o.squad, o.tactics):add(me) end
    return me
end

-- Dienst nach Vorschrift: Runde oder Posten
function M.duty(o)
    if o.route then return parts.patrol(o.route, { speed = o.walk, wait = o.wait }) end
    return parts.post(o.post or o.home, o.yaw)
end

function M.longest(attacks)
    local far = 0
    for _, a in attacks do
        far = math.max(far, a.reach[2])
    end
    return far
end
-- Kampf mit der Klinge: zuschlagen, wer dran ist, die anderen warten im Kreis
function M.blades(o)
    local far = M.longest(o.attacks)
    local speed = o.speed or 4.4
    local ring = o.ring or { far + 0.6, far + 2.6 }
    local press = parts.close_in({ reach = far * 0.95, speed = speed, walk = o.stalk })
    -- Wer keine Marke hat, bleibt draußen im Kreis statt sich vorzudrängen
    local want = press.want
    press.want = function(me)
        local d = parts.foe_dist(me)
        local s, why = want(me)
        if d < ring[2] and not squad.ask(me, me.foe.who, "melee", 3 - d) then return 0, squad.why(me) end
        if d < ring[2] and s > 0 then return 0.8, "has the turn" end
        return s, why
    end
    return {
        parts.strike(o.attacks, { combo = o.combo, rest = o.rest }),
        press,
        parts.circle({ range = ring, flank = o.flank }),
        parts.retreat({ below = o.retreat or 0.25 }),
        parts.flank({ range = { ring[1], ring[2] + 2 }, reach = far, speed = speed }),
    }
end
-- Kampf aus der Entfernung, mit `o.cover` aus der Deckung
function M.bows(o)
    local b = o.bow or {}
    local list = { parts.shoot(b, o), parts.take_position(b, o), parts.keep_watch() }
    if o.cover then table.insert(list, parts.use_cover(b, o)) end
    return list
end

-- o.fight: weitere Möglichkeiten im Kampf
function M.fight(options, o)
    M.change(options, o.fight, o.drop)
    return {
        name = "fight",
        want = function(me)
            if me.level ~= "combat" or not me.foe then return 0 end
            return 0.85, string.format("%s %s", me.foe.how, me.foe.who.name)
        end,
        enter = function(me) emit("ai:fight", { me = me, who = me.e, foe = me.foe.who }) end,
        exit = function(me)
            squad.free(me)
            me.e:look(nil)
        end,
        options = options,
    }
end

return M
