bots="einsturz fahrzeug_verkehr klettern koepfe_boss licht menge klang"
for rev in d13f3cfde 824bcfc34 3df121280 e157fb195 50502c522 cccd705a3 81e70c3f1 06b351bae 854d92627 a6598a12b bf5375160; do
  git -C ../old checkout -q -f $rev || continue
  rm -f ../old/tests/lab/budget.toml
  (cd ../old && cargo build --locked --profile fast --workspace --bin skald 2>&1 | tail -2)
  echo "== $rev"
  python3 scripts/ci/lab_test.py $bots --skald $CARGO_TARGET_DIR/fast/skald --root ../old --out out/$rev.json --limit 600 | grep -vE "stand-ins:|Models are"
done
