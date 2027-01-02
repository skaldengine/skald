set -u
cd target
echo "## all"; du -sm . ; du -sm * fast/* | sort -rn
echo "## kinds"
python3 - <<'P'
import os, collections
from pathlib import Path
c=collections.Counter(); n=collections.Counter(); seen=set()
ours={p.name.replace("-","_") for p in Path("../crates").iterdir()}
for f in Path("fast").rglob("*"):
    if not f.is_file() or f.is_symlink(): continue
    s=f.lstat()
    if s.st_ino in seen: continue
    seen.add(s.st_ino)
    top=f.parts[1]; ext=f.suffix if f.suffix in (".rlib",".rmeta",".o",".so",".a",".d",".bin") else ("exe" if os.access(f,os.X_OK) else "other")
    own="ours" if any(o in str(f).replace("-","_") for o in ours) else "foreign"
    c[top,ext,own]+=s.st_size; n[top,ext,own]+=1
for k,v in c.most_common(30): print(f"{v/1e6:9.0f} MB {n[k]:6} {k}")
P
echo "## incremental by crate"; (cd fast/incremental && du -sm * | sort -rn | head -60)
echo "## compressed"
for d in fast/incremental fast/build fast/deps shaders fast/.fingerprint; do [ -e $d ] && { s=$(date +%s); echo "$d $(tar cf - $d | zstd -T0 -3 | wc -c | awk '{print $1/1e6}') MB in $(($(date +%s)-s)) s"; }; done
ls fast; ls fast/build | head -5; ls fast/build/* | head -20
