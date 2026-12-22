-- Die Höhle, gemeinsamer Stand. Prüfläufe lesen ihn über hoehle().
-- h = Held, s = Strecke durch den Stollen, O = Werte, opt = Wünsche an ablauf.luau, getan[i] = Ereignis i war schon
-- ort = "stollen" | "ende", t = Sekunden seit dem Laden, te = Sekunden im Schluss, gesehen = der Tempel ist erwacht
local P = { ort = "stollen", t = 0, O = data("werte/hoehle"), opt = {}, getan = {} }

-- Im Stollen gilt die Mittellinie, ab dem Fuß der Treppe der Kreis der Arena
function P.im_stollen(p) return p.z > 19.2 and math.abs(p.x) < 14 end

return P
