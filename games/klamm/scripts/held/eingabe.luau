-- Held, Eingabe: Stock und Tasten des Spielers, gemerkte Tasten werden zu Taten, sobald der Zustand sie zulässt.
local B = require("held/basis")
local mag, norm = vector.magnitude, vector.normalize
local WERTE, E = B.WERTE, B.WERTE.eingabe
local TASTEN = { "attack", "heavy", "dodge", "jump", "heal" }
local H = {}

-- Stock zu Weltrichtung. Gibt zurück, wie weit er ausgelenkt ist
function H:stock()
    local bk = flat(cam.target - cam.pos)
    bk = if mag(bk) > 0.01 then norm(bk) else v3(0, 0, -1)
    local s = v3(bk.x * input.y - bk.z * input.x, 0, bk.z * input.y + bk.x * input.x)
    local l = math.min(mag(s), 1)
    if self.gesperrt or (self.gesperrt_bis and time.now < self.gesperrt_bis) then l = 0 end
    self.wohin = if l > 0.2 then norm(s) else nil
    return l
end

-- Tasten merken
function H:tasten(dt)
    if not self.gesperrt then
        for _, k in TASTEN do
            if input:pressed(k) then
                self.merk, self.merk_t = k, E.puffer
            end
        end
        -- Am Steuerkreuz nach oben: trinken
        if input.pad and input:pressed("up") and math.abs(input.y) < 0.3 then
            self.merk, self.merk_t = "heal", E.puffer
        end
        local geist = (input:pressed("use") and not input.pad and self.im_kampf)
            or (input:down("block") and input:pressed("heavy"))
        if geist and self.fokus >= WERTE.fokus_regeln.geist then
            self.merk, self.merk_t = "geist", E.puffer
        end
        local halt = input:down("block")
        if halt and not self.haelt_alt then
            self.blockt = 0
            self.haelt_frisch = 0.22
        end
        self.haelt_alt = halt
        self.haelt_wunsch = halt
    else
        self.merk, self.haelt_wunsch, self.haelt_alt = nil, false, false
    end
    self.blockt += dt
    if self.merk and self.merk_t < 0 then self.merk = nil end
end

-- Steht ein kniender Riese vor ihm, geht die Vollstreckung vor
function H:will_vollstrecken(ziel)
    local e = self.e
    return self.merk == "attack"
        and ziel
        and ziel.offen
        and self:darf("attack")
        and dist(e.pos, ziel.e.pos) < 4.4
        and math.abs(wrap(yaw_to(ziel.e.pos, e.pos) - ziel.e.yaw)) < 75
end

-- Aus der gemerkten Taste wird eine Tat
function H:handeln()
    local k, ok = self.merk, false
    if self.zustand == "luft" then
        if k == "attack" or k == "heavy" then ok = self:sprunghieb() end
    elseif self:darf(if k == "geist" then "attack" else k) then
        if k == "attack" then
            ok = self:leichter()
        elseif k == "heavy" then
            ok = self:laden()
        elseif k == "dodge" then
            ok = self:ausweichen()
        elseif k == "jump" then
            ok = self:springen()
        elseif k == "heal" then
            ok = self:heilen()
        elseif k == "geist" then
            ok = self:geist()
        end
    end
    if ok then self.merk = nil end
end

return H
