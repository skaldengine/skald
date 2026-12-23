-- Anzeige um Fahrzeuge: wie viel es noch aushält, wie schnell es ist, wer darin sitzt. Zu Fuß daneben die Taste.
local ride = require("skald/shooter/ride")

return function(B, tools)
    local L, text, plate, with = B.look, B.text, tools.plate, B.with
    -- Was hier nichts zu sagen hat, solange jemand sitzt
    function B.hides(p, part)
        if part == "tricks" then return p.s.ride ~= nil end
        return (part == "weapon" or part == "sight") and ride.drives(p.s)
    end
    function B.ride(g, p)
        local s = p.s
        local r, x = s.ride, B.w / 2
        if not r then
            local at, i = ride.near(s)
            if not at then return end
            local what = if at.d.seat[i].drives then "Drive" else "Ride in"
            text(x, B.h * 0.62, `{ui:key("use")}  {what} {at.d.title}`, 19, L.ink, 0.5)
            return
        end
        local y, w = B.h - L.edge, 260
        local k = clamp(r.hp / r.d.hp, 0, 1)
        plate(x - w / 2 - 14, y - 58, w + 28, 66, L.plate, 4)
        text(x - w / 2, y - 50, r.d.title, 18, L.ink)
        text(x + w / 2, y - 53, `{math.floor(math.abs(r.car.speed) * 3.6 + 0.5)} km/h`, 22, L.ink, 1, { number = true })
        plate(x - w / 2, y - 22, w, 8, { 0, 0, 0, 0.5 }, 2)
        ui:box(x - w / 2, y - 22, w * k, 8, { fill = if k < r.d.smoke then L.bad else L.ink, radius = 2 })
        -- Ein Strich je Platz, der eigene heller
        local n = #r.d.seat
        for i = 1, n do
            local t = r.seats[i]
            local c = if t == s then L.ink elseif t then L.dim else with(L.dim, 0.3)
            ui:box(x - w / 2 + (i - 1) * 30, y - 6, 24, 4, { fill = c, radius = 1 })
        end
    end
end
