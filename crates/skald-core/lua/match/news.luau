-- Was die Anzeige aus Ereignissen lernt: Treffer, Richtung des Schadens, Liste der Besiegten, kurze Meldungen.
local shooter = require("skald/shooter")
local arms = require("skald/arms")

return function(B)
    local function game()
        return require("skald/match").now
    end
    -- Ein Zeichen am Fadenkreuz und sein Klang. Das neue löst das alte ab, nur ein letzter Treffer bleibt stehen
    local HIGH = { hit = 1, head = 1.3, armour = 0.85, broke = 0.7, down = 0.6 }
    local function mark(m, h)
        for i = #m.hits, 1, -1 do
            if not m.hits[i].down then table.remove(m.hits, i) end
        end
        table.insert(m.hits, h)
        local kind = if h.down
            then "down"
            elseif h.broke then "broke"
            elseif h.head then "head"
            elseif h.plate then "armour"
            else "hit"
        local own = B.look.sounds[kind]
        if own ~= "" then
            audio:play(own)
        elseif B.look.sounds.hit ~= "" then
            audio:play(B.look.sounds.hit, { pitch = HIGH[kind] })
        end
    end
    on("hurt", function(ev)
        local g = game()
        if not g or not ev.s or ev.by == ev.s then return end
        for _, p in g.locals do
            local m = B.mind(p)
            local plate = ev.armour or 0
            if ev.by == p.s and ev.amount + plate > 0 then
                mark(m, {
                    t = time.now, head = ev.zone == "head", down = ev.s:dead(), plate = plate > ev.amount,
                    broke = plate > 0 and ev.s.s.armour < 0.5, k = clamp((ev.amount + plate) / 40, 0.6, 1.6),
                })
            elseif ev.s == p.s and ev.by and p.e.alive then
                -- Wer verborgen ist, steht hier irgendwo. Die Richtung des Treffers verrät er trotzdem
                local q = ev.by.p
                local gone = q and q.unseen and time.now - q.unseen < 0.1
                local pos = if gone or not ev.by.e.alive then p.e.pos - (ev.dir or UP) * 20 else ev.by.e.pos
                table.insert(m.from, { t = time.now, pos = pos, k = clamp(ev.amount / 25, 0.45, 1) })
            end
        end
    end)
    -- Auch ein Treffer auf ein Fahrzeug ist einer
    on("ride_hurt", function(ev)
        local g = game()
        for _, p in if g and ev.by then g.locals else {} do
            if ev.by == p.s then mark(B.mind(p), { t = time.now, down = ev.ride.hp <= 0 }) end
        end
    end)
    on("match:kill", function(ev)
        local g = game()
        if not g then return end
        local w = "fell"
        if ev.weapon and ev.weapon ~= "" then
            local ok, d = pcall(arms.load, ev.weapon)
            if not ok then
                ok, d = pcall(shooter.ability.load, ev.weapon)
            end
            w = if ok then d.title else ev.weapon
        end
        table.insert(B.feed, 1, {
            t = time.now, by = ev.by and ev.by ~= ev.p and ev.by.name or nil, who = ev.p.name, what = w,
            head = ev.zone == "head", color = g:color(g:side(ev.p)), p = ev.p, from = ev.by,
            by_color = ev.by and g:color(g:side(ev.by)),
        })
        if #B.feed > 6 then table.remove(B.feed) end
        for _, me in g.locals do
            if ev.by ~= me or ev.p == me then continue end
            B.say(g, if me.streak > 2 then `{me.streak} in a row` else `You got {ev.p.name}`, nil, me)
        end
    end)
    on("match:team", function(ev)
        local g = game()
        for _, me in if g then g.locals else {} do
            if ev.p == me then B.say(g, `You play for {g:team(ev.team).title} now`, g:color(ev.team), me) end
        end
    end)
    local function team(g, name) return g:team(name) and g:team(name).title or name end
    on("match:zone", function(ev)
        local g = game()
        if not g then return end
        if ev.what == "taken" then
            B.say(g, `{team(g, ev.team)} holds {ev.zone}`, g:color(ev.team))
        else
            B.say(g, `The zone has moved to {ev.zone}`)
        end
    end)
    on("match:flag", function(ev)
        local g = game()
        if not g then return end
        local text = {
            taken = `{ev.p and ev.p.name} has the flag of {team(g, ev.team)}`,
            captured = `{ev.p and ev.p.name} brought the flag of {team(g, ev.team)} home`,
            returned = `The flag of {team(g, ev.team)} is back`,
        }
        B.say(g, text[ev.what] or ev.what, g:color(ev.team))
    end)
    on("match:ring", function(ev)
        local g = game()
        if not g then return end
        if ev.what == "closes" then B.say(g, "The circle is closing", B.look.ring.wall) end
    end)
    -- Der eigene Platz, sobald niemand der eigenen Seite mehr steht
    on("match:place", function(ev)
        local g = game()
        for _, me in if g then g.locals else {} do
            if g:side(me) == ev.team then B.say(g, `Place {ev.place} of {ev.of}`, nil, me) end
        end
    end)
    on("match:bomb", function(ev)
        local text = {
            planted = `The charge is set at {ev.site}`, defused = "The charge is defused",
            taken = "The charge is on its way",
        }
        local g = game()
        if g and text[ev.what] then B.say(g, text[ev.what], B.look.bad) end
    end)
end
