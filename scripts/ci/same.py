import hashlib, os, sys
sys.path.insert(0, "art/lab/climbing")
import numpy as np
import form
p = np.random.RandomState(1).uniform(-12, 12, (200000, 3)).astype(form.F)
print("SAME", os.environ.get("OPENBLAS_CORETYPE", "plain"), hashlib.md5(form.strata(p).tobytes()).hexdigest(), hashlib.md5(form._chance(np.arange(-900.0, 900.0), 3.0).tobytes()).hexdigest(), flush=True)
