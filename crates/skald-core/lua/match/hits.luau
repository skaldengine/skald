-- Partie über die Leitung, die Seite, die entscheidet: Schüsse, Treffer, Tod, Wiederkehr und Fähigkeiten den anderen
-- sagen, und zwar nur denen, die davon wissen dürfen. `active`: Gibt es hier eine Partie, die entschieden wird?
local net = require("skald/net")
local shooter = require("skald/shooter")
local veil = require("skald/match/veil")

return function(active)
    local function owner(p) return p and p.net or nil end
    -- Allen Menschen an einer Leitung, die wissen, wo `e` ist, außer `not_him`
    local function tell(not_him, e, name, ...)
        if not net.online then return end
        local to = {}
        for _, p in net.known_to(e) do
            if not p.bot and p ~= net.me and p ~= not_him then table.insert(to, p) end
        end
        if #to > 0 then net.send_to(to, name, e, ...) end
    end

    on("fire", function(ev)
        if not active() or not net.online or not ev.s.e.alive then return end
        veil.shot(ev.s, ev.weapon)
        tell(net.player(ev.s.e), ev.s.e, "match_fire", ev.s.arms.at, ev.n % 65536, ev.ahead, ev.spread)
    end)
    on("hurt", function(ev)
        if not active() or not net.online or not ev.s or not ev.s.e.alive then return end
        local by, him = ev.by and net.player(ev.by.e) or nil, net.player(ev.s.e)
        for _, p in if by == him then { him } else { by or false, him or false } do
            if p and not p.bot and p ~= net.me then
                net.send_to(
                    p, "match_hurt", ev.s.e, by, math.ceil(ev.s.f.hp), ev.amount, ev.armour, ev.zone or "", ev.pos,
                    vector.normalize(ev.dir), ev.weapon or ""
                )
            end
        end
    end)
    on("match:kill", function(ev)
        if not active() or not net.online or not ev.p.e.alive then return end
        local helped = {}
        for _, q in ev.assists do
            table.insert(helped, q.key)
        end
        local back = if ev.p.back == math.huge then 600 else ev.p.back
        ev.p.e.net.down = true
        veil.down(ev.p, ev.by)
        net.send(
            "match_down", ev.p.e, owner(ev.by), ev.weapon or "", ev.zone or "", ev.dist or 0, ev.dir or UP,
            table.concat(helped, ","), back
        )
    end)
    on("match:spawn", function(ev)
        if not active() then return end
        local q = ev.p
        -- Beim Eintreten gibt es die Figur drüben noch nicht, dann genügen die Felder
        if not q.net or not q.e.alive then return end
        q.e.net.down = false
        veil.back(q)
        if net.online then net.send("match_up", q.e, q.s.s.yaw % 360, q.worn or "", q.s.s.shield) end
    end)
    on("ability", function(ev)
        if not active() or not net.online then return end
        local s = shooter.of(ev.u.e)
        if not s or not s.e.alive then return end
        local a = shooter.ability.load(ev.name)
        if ev.phase == "start" then
            local k = ev.u.casting
            if not k then return end
            veil.trick(s, a)
            tell(net.player(s.e), s.e, "match_trick", ev.name, k.dir, k.pos or s.e.pos, k.target, true)
        elseif a.hold > 0 and ev.phase ~= "cast" then
            tell(net.player(s.e), s.e, "match_trick", ev.name, UP, s.e.pos, nil, false)
        end
    end)
    on("buff", function(ev)
        if not active() or not net.online or not ev.u.e.alive then return end
        if ev.by == ev.u.e.id or not shooter.of(ev.u.e) then return end
        tell(nil, ev.u.e, "match_buff", ev.name, ev.secs or 0, ev.on)
    end)
end
