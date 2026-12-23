-- Was die Anzeige aus Ereignissen lernt: Treffer, Richtung des Schadens, Liste der Besiegten, kurze Meldungen.
local shooter = require("skald/shooter")
local arms = require("skald/arms")

return function(B)
    local function game()
        local m = require("skald/match").now
        return m, m and m.me
    end
    on("hurt", function(ev)
        local g, me = game()
        if not me or not ev.s then return end
        if ev.by == me.s and ev.s ~= me.s and ev.amount + (ev.armour or 0) > 0 then
            table.insert(B.hits, { t = time.now, head = ev.zone == "head", down = ev.s:dead() })
        elseif ev.s == me.s and ev.by and ev.by ~= me.s and ev.by.e.alive then
            table.insert(B.from, { t = time.now, pos = ev.by.e.pos, k = clamp(ev.amount / 25, 0.45, 1) })
        end
    end)
    on("match:kill", function(ev)
        local g, me = game()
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
            head = ev.zone == "head", color = g:color(g:side(ev.p)), mine = me and (ev.by == me or ev.p == me),
            by_color = ev.by and g:color(g:side(ev.by)),
        })
        if #B.feed > 6 then table.remove(B.feed) end
        if me and ev.by == me and ev.p ~= me then
            local n = me.streak
            local t = if n > 2 then `{n} in a row` else `You got {ev.p.name}`
            B.note = { t = time.now, text = t }
        end
    end)
    local function team(g, name) return g:team(name) and g:team(name).title or name end
    on("match:zone", function(ev)
        local g = game()
        if not g then return end
        if ev.what == "taken" then
            B.note = { t = time.now, text = `{team(g, ev.team)} holds {ev.zone}`, color = g:color(ev.team) }
        else
            B.note = { t = time.now, text = `The zone has moved to {ev.zone}` }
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
        B.note = { t = time.now, text = text[ev.what] or ev.what, color = g:color(ev.team) }
    end)
    on("match:bomb", function(ev)
        local text = {
            planted = `The charge is set at {ev.site}`, defused = "The charge is defused",
            taken = "The charge is on its way",
        }
        if text[ev.what] then B.note = { t = time.now, text = text[ev.what], color = B.look.bad } end
    end)
end
