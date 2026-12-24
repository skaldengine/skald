-- Was Fahrzeugen geschieht und was sie anrichten: Schüsse, Explosionen, Unfälle, Überfahren, Wrack und Rückkehr.
-- Entschieden wird nur, wo `shooter.decides` gilt. Alle anderen zeigen, was der Server sagt.
return function(R, shooter)
    local WRECK = { 0.05, 0.045, 0.04, 0.85 }

    -- Zu welcher Mannschaft es gerade gehört: die von irgendwem darin
    function R.crew(r)
        for _, s in r.seats do
            return s
        end
        return nil
    end
    -- Verkohlt oder wieder in seinen Farben
    local function burn(r, on)
        if on == (r.colors ~= nil) then return end
        if on then
            local all = r.car.things
            table.insert(all, r.e)
            r.colors = {}
            for _, e in all do
                table.insert(r.colors, { e, e.tint })
                e.tint = WRECK
            end
            return
        end
        for _, c in r.colors do
            if c[1].alive then c[1].tint = c[2] end
        end
        r.colors = nil
    end
    -- Rauch am Motor, wenn es schlecht steht, und Feuer am Wrack
    local function look(r)
        if shooter.quiet then return end
        local want = if r.wreck > 0
            then { "campfire", "smoke_column" }
            elseif r.hp < r.d.hp * r.d.smoke then { "engine_smoke" }
            else {}
        if #want == #r.fx then return end
        for _, id in r.fx do
            fx:stop(id)
        end
        r.fx = {}
        for i, n in want do
            r.fx[i] = fx:play(n, { follow = r.e, pos = v3(table.unpack(r.d.engine)), scale = if i > 1 then 0.6 else 1 })
        end
        burn(r, r.wreck > 0)
    end
    -- Wieder heil dort, wo es am Anfang stand
    function R.home(r)
        for _, s in table.clone(r.seats) do
            R.leave(s, 0)
        end
        r.car:repair()
        r.car:place(r.home.pos, r.home.yaw)
        r.car.held, r.steer = true, 0
        r.hp, r.wreck, r.idle, r.tipped, r.by, r.last = r.d.hp, 0, 0, 0, nil, nil
    end
    function R.reset()
        R.clean()
        if not shooter.decides then return end
        for _, r in R.list do
            if r.e.alive then R.home(r) end
        end
    end

    local function wreck(r)
        local d, by, with = r.d, r.by, r.with or r.d.title
        r.hp, r.wreck = 0, math.max(d.back, 1)
        local pos, inside = r.e.pos + UP * 0.6, {}
        for _, s in r.seats do
            table.insert(inside, s)
        end
        for _, s in inside do
            R.leave(s, 0)
            if not s.e.alive then continue end
            s:hurt(1e4, { by = by, weapon = with, armour = 1, pos = s.e.pos + UP, dir = UP })
        end
        require("skald/shooter/fire").blast(pos, d.blast, by, d.title)
        emit("ride_wreck", { ride = r, by = by, weapon = with })
    end
    function R.hurt(r, n, by, weapon)
        if shooter.later then
            table.insert(shooter.later, function() R.hurt(r, n, by, weapon) end)
            return
        end
        if not r.e.alive or r.wreck > 0 or n <= 0 then return end
        if not shooter.decides then
            -- Der Treffer ist zu sehen, bevor der Server davon weiß
            if by then emit("ride_hurt", { ride = r, by = by, amount = n, weapon = weapon }) end
            return
        end
        local own = R.crew(r)
        if by and own and by ~= own and by.team ~= "" and by.team == own.team then n *= shooter.friendly end
        if n <= 0 then return end
        r.hp -= n
        if by then
            r.by, r.with, r.at = by, weapon, time.now
        elseif time.now - r.at > 10 then
            r.by, r.with = nil, nil
        end
        emit("ride_hurt", { ride = r, by = by, amount = n, weapon = weapon })
        if r.hp <= 0 and r.e.alive then wreck(r) end
    end
    -- Eine Kugel mit `n` Schaden trifft das Blech. Gibt zurück, wen sie dahinter noch erreicht
    function R.struck(r, s, h, dir, n, weapon)
        R.hurt(r, n * r.d.takes, s, weapon)
        if r.d.cover >= 1 or not R.crew(r) then return nil end
        for _, x in world:shoot({ from = h.pos, dir = dir, range = 6, by = s.e, skip = { r.e } }) do
            local t = x.zone and shooter.of(x.entity)
            if t and t.ride == r then
                x.left *= h.left * (1 - r.d.cover)
                x.dist += h.dist
                return x
            end
        end
        return nil
    end
    function R.blast(pos, b, by, weapon)
        for _, r in table.clone(R.list) do
            -- Ein Spiel darf ein Wrack wegräumen, während noch andere davon hochgehen
            if not r.e.alive then continue end
            local way = r.e.pos + UP * 0.6 - pos
            local len, half = vector.magnitude(way), r.car.size.x * 0.5
            local d = math.max(len - half, 0)
            if d >= b.radius or r.wreck > 0 then continue end
            if d > 0.1 and world:ray(pos + UP * 0.1, way, d, r.e) then continue end
            R.hurt(r, b.damage * lerp(1, b.edge or 0, d / b.radius) * r.d.blasts, by, weapon)
        end
    end
    -- Wen es umfährt. Es zählt nur das Tempo des Fahrzeugs auf ihn zu, nicht das eigene
    on("bump", function(ev)
        local r = shooter.decides and R.of(ev.by)
        local t = r and shooter.of(ev.who)
        if not t or not r.e.alive or t:dead() or time.now - (r.ran[t] or -9) < 0.6 then return end
        local v = vector.dot(r.car.vel, ev.dir)
        if v < r.d.ram.from then return end
        r.ran[t] = time.now
        t:hurt((v - r.d.ram.from) * r.d.ram.damage, {
            by = r.last, pos = ev.pos, dir = ev.dir, weapon = r.d.title, armour = 1, push = v * 0.6,
        })
    end)
    on("crash", function(ev)
        local r = shooter.decides and R.of(ev.who)
        if r then R.hurt(r, (ev.speed - 3) * r.d.crash) end
    end)

    -- Einmal je Schritt
    function R.fate(r, dt)
        if not shooter.decides then
            -- Beim ersten Bild kennt die Leitung das Ding vielleicht noch nicht
            r.shared = r.shared or (pcall(function() return r.e.net.hp end))
            if not r.shared then return end
            local f = r.e.net
            if f.wreck and r.wreck <= 0 then
                require("skald/shooter/show").blast(r.e.pos + UP * 0.6, r.d.blast)
            elseif r.wreck > 0 and not f.wreck then
                r.car:repair()
            end
            r.hp, r.wreck = f.hp, if f.wreck then 1 else 0
            look(r)
            return
        end
        local left = R.crew(r) == nil and dist(r.e.pos, r.home.pos) > 3
        r.idle = if left and r.wreck <= 0 then r.idle + dt else 0
        if r.wreck > 0 then r.wreck = math.max(r.wreck - dt, 0.01) end
        -- Auf dem Dach: nach einer Weile dreht es sich um
        r.tipped = if r.car.up.y < 0.35 and r.wreck <= 0 then r.tipped + dt else 0
        if r.tipped > 2.5 then
            r.tipped = 0
            r.car:place(r.e.pos + UP * 0.7, r.e.yaw)
        end
        if r.wreck == 0.01 or r.idle >= r.d.back then
            -- Nicht auf jemanden drauf
            local free = true
            for _, s in shooter.list do
                free = free and (s:dead() or dist(s.e.pos, r.home.pos) > 3)
            end
            if free then R.home(r) end
        end
        look(r)
        if r.shared then
            local hp, gone = math.max(math.ceil(r.hp), 0), r.wreck > 0
            if hp ~= r.told[1] or gone ~= r.told[2] then
                r.told = { hp, gone }
                r.e.net.hp, r.e.net.wreck = hp, gone
            end
        end
    end
end
