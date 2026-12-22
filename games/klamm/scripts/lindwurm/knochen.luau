-- Lindwurm, Knochen: die Namen aller Glieder von Flügeln und Beinen, je Seite.
local K = {}
-- Seite und Vorzeichen: links -1, rechts 1

K.SEITEN = { { "l", -1 }, { "r", 1 } }
local EINZELN = {
    "fl_%s_0",
    "fl_%s_1",
    "fl_%s_2",
    "daumen_%s",
    "vorn_%s",
    "bein_%s_0",
    "bein_%s_1",
    "bein_%s_2",
    "zeh_%s_0",
    "zeh_%s_1",
}
-- Je Seite: f = Finger mit drei Gliedern, t = Bahnen der Flughaut mit zwei,
-- der Rest ohne Seite im Namen (fl_0, daumen …)
K.NAMEN = {}
for i, s in K.SEITEN do
    local n = { f = {}, t = {} }
    K.NAMEN[i] = n
    for k = 0, 3 do
        n.f[k + 1] = { `f{k}_{s[1]}_0`, `f{k}_{s[1]}_1`, `f{k}_{s[1]}_2` }
        n.t[k + 1] = { `tuch{k}_{s[1]}_0`, `tuch{k}_{s[1]}_1` }
    end
    for _, w in EINZELN do
        n[(string.gsub(w, "_%%s", ""))] = string.format(w, s[1])
    end
end

return K
