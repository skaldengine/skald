-- Was die Anzeige aus Ereignissen lernt: Treffer, Richtung des Schadens, Liste der Besiegten, kurze Meldungen.
local shooter = require("skald/shooter")
local arms = require("skald/arms")

return function(B)
    local function game()
        return require("skald/match").now
    end
    on("hurt", function(ev)
        local g = game()
        if not g or not ev.s or ev.by == ev.s then return end
        for _, p in g.locals do
            local m = B.mind(p)
            if ev.by == p.s and ev.amount + (ev.armour or 0) > 0 then
                table.insert(m.hits, { t = time.now, head = ev.zone == "head", down = ev.s:dead() })
            elseif ev.s == p.s and ev.by and ev.by.e.alive then
                table.insert(m.from, { t = time.now, pos = ev.by.e.pos, k = clamp(ev.amount / 25, 0.45, 1) })
            end
        end
    end)
    -- Auch ein Treffer auf ein Fahrzeug ist einer
    on("ride_hurt", function(ev)
        local g = game()
        for _, p in if g and ev.by then g.locals else {} do
            if ev.by == p.s then table.insert(B.mind(p).hits, { t = time.now, down = ev.ride.hp <= 0 }) end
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
    on("match:bomb", function(ev)
        local text = {
            planted = `The charge is set at {ev.site}`, defused = "The charge is defused",
            taken = "The charge is on its way",
        }
        local g = game()
        if g and text[ev.what] then B.say(g, text[ev.what], B.look.bad) end
    end)
end
