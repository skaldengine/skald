-- Auskunft über Köpfe: Was tut er, und warum gerade das?
local mind = require("skald/ai/mind")
local R = {}

-- Für `skald ai`: warum tut er das?
function R.who(name)
    local e = if type(name) == "string" then world:find(name) else name
    local me = e and mind.by[e.id]
    if not me or not e.alive then return nil end
    local options, history = {}, {}
    for _, s in me.scores do
        table.insert(options, s)
    end
    table.sort(options, function(a, b)
        if a.depth ~= b.depth then return a.depth < b.depth end
        if a.score ~= b.score then return a.score > b.score end
        return a.name < b.name
    end)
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
        boss = me.boss and me.boss.report(me),
        order = me.company and me.data.order,
        stance = me.company and me.data.stance,
        down = me.data.down,
        foe = f and f.who.alive and { name = f.who.name, aware = f.aware, seen = f.seen, since = f.since, how = f.how },
        options = options,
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
        })
    end
    return out
end

return R
