-- Drachenflug, gemeinsamer Stand: alle fliegenden Drachen, dazu Beben und Windstoß, die sie auslösen.
-- wirkung = 0…1: wie viel Laub, Gischt und Staub der Sog der Leiber hochreißt.
local M = { liste = {}, wirkung = 1 }
local beben, wind0, windet = 0, nil, 0

-- Kamera auf mindestens diesen Wert erschüttern
function M.beben(k)
    if k > beben then
        cam:shake(k - beben)
        beben = k
    end
end

-- Windstoß von mindestens dieser Stärke
function M.windstoss(k) windet = math.max(windet, k) end

-- Beben und Wind klingen ab, einmal je Schritt
function M.beruhigen(dt)
    beben = math.max(beben - time.real_dt * 1.9, 0)
    -- Der Windstoß biegt die Pflanzen und legt sich wieder
    if windet <= 0.01 and not wind0 then return end
    wind0 = wind0 or world.env.wind
    M.boe = damp(M.boe or 0, windet, if windet > (M.boe or 0) then 7 else 1.3, dt)
    windet = math.max(windet - dt * 6, 0)
    if M.boe < 0.02 and windet <= 0.01 then
        world.env.wind = wind0
        wind0 = nil
        M.boe = 0
    else
        world.env.wind = wind0 + M.boe
    end
end

return M
